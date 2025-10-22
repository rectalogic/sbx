// Based on https://github.com/hyperium/hyper/blob/master/examples/http_proxy.rs

use std::net::SocketAddr;
use std::pin::Pin;

use bytes::Bytes;
use http_body_util::{BodyExt, Empty, Full, combinators::BoxBody};
use hyper::service::Service;
use hyper::upgrade::Upgraded;
use hyper::{Method, Request, Response};

use tokio::net::{TcpListener, TcpStream};

use hyper_util::rt::tokio::TokioIo;

use crate::cli::DefaultAction;

type ClientBuilder = hyper::client::conn::http1::Builder;
type ServerBuilder = hyper::server::conn::http1::Builder;

#[derive(Clone)]
pub struct HttpProxy {
    port: u16,
    default_action: DefaultAction,
    allow: Option<Vec<glob::Pattern>>,
    deny: Option<Vec<glob::Pattern>>,
}

impl HttpProxy {
    pub fn new(
        port: u16,
        default_action: DefaultAction,
        allow: Option<Vec<glob::Pattern>>,
        deny: Option<Vec<glob::Pattern>>,
    ) -> Self {
        Self {
            port,
            default_action,
            allow,
            deny,
        }
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub async fn serve(self) -> anyhow::Result<()> {
        let addr = SocketAddr::from(([127, 0, 0, 1], self.port));
        let listener = TcpListener::bind(addr).await?;

        loop {
            let (stream, _) = listener.accept().await?;
            let io = TokioIo::new(stream);
            let service = self.clone();

            tokio::task::spawn(async move {
                if let Err(err) = ServerBuilder::new()
                    .preserve_header_case(true)
                    .title_case_headers(true)
                    .serve_connection(io, service)
                    .with_upgrades()
                    .await
                {
                    eprintln!("Failed to serve connection: {:?}", err);
                }
            });
        }
    }

    async fn proxy_service(
        &self,
        req: Request<hyper::body::Incoming>,
    ) -> Result<Response<BoxBody<Bytes, hyper::Error>>, hyper::Error> {
        let Some(host) = req.uri().host() else {
            eprintln!("uri has no host: {:?}", req.uri());
            return Ok(error_response(
                "uri has no host",
                http::StatusCode::BAD_REQUEST,
            ));
        };

        println!("req: {host}");

        match self.default_action {
            DefaultAction::Allow => {
                if let Some(allow) = &self.allow
                    && !allow.iter().any(|h| h.matches(host))
                {
                    eprintln!("deny: {host}"); //XXX oslog
                    return Ok(error_response("access denied", http::StatusCode::FORBIDDEN));
                } else if let Some(deny) = &self.deny
                    && deny.iter().any(|h| h.matches(host))
                {
                    eprintln!("deny: {host}"); //XXX oslog
                    return Ok(error_response("access denied", http::StatusCode::FORBIDDEN));
                } else {
                    eprintln!("allow: {host}"); //XXX oslog if log_allow
                }
            }
            DefaultAction::Deny => {
                if let Some(allow) = &self.allow
                    && allow.iter().any(|h| h.matches(host))
                {
                    eprintln!("allow: {host}"); //XXX oslog if log_allow
                } else {
                    eprintln!("deny: {host}"); //XXX oslog
                    return Ok(error_response("access denied", http::StatusCode::FORBIDDEN));
                }
            }
        }

        if Method::CONNECT == req.method() {
            // Received an HTTP request like:
            // ```
            // CONNECT www.domain.com:443 HTTP/1.1
            // Host: www.domain.com:443
            // Proxy-Connection: Keep-Alive
            // ```
            //
            // When HTTP method is CONNECT we should return an empty body
            // then we can eventually upgrade the connection and talk a new protocol.
            //
            // Note: only after client received an empty body with STATUS_OK can the
            // connection be upgraded, so we can't return a response inside
            // `on_upgrade` future.
            if let Some(addr) = host_addr(req.uri()) {
                tokio::task::spawn(async move {
                    match hyper::upgrade::on(req).await {
                        Ok(upgraded) => {
                            if let Err(e) = tunnel(upgraded, addr).await {
                                eprintln!("server io error: {}", e);
                            };
                        }
                        Err(e) => eprintln!("upgrade error: {}", e),
                    }
                });

                Ok(Response::new(empty()))
            } else {
                eprintln!("CONNECT host is not socket addr: {:?}", req.uri());
                Ok(error_response(
                    "CONNECT must be to a socket address",
                    http::StatusCode::BAD_REQUEST,
                ))
            }
        } else {
            let port = req.uri().port_u16().unwrap_or(80);

            let stream = TcpStream::connect((host, port)).await.unwrap();
            let io = TokioIo::new(stream);

            let (mut sender, conn) = ClientBuilder::new()
                .preserve_header_case(true)
                .title_case_headers(true)
                .handshake(io)
                .await?;
            tokio::task::spawn(async move {
                if let Err(err) = conn.await {
                    eprintln!("Connection failed: {:?}", err);
                }
            });

            let resp = sender.send_request(req).await?;
            Ok(resp.map(|b| b.boxed()))
        }
    }
}

impl Service<Request<hyper::body::Incoming>> for HttpProxy {
    type Response = Response<BoxBody<Bytes, hyper::Error>>;
    type Error = hyper::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn call(&self, req: Request<hyper::body::Incoming>) -> Self::Future {
        let service = self.clone();
        Box::pin(async move { service.proxy_service(req).await })
    }
}

fn host_addr(uri: &http::Uri) -> Option<String> {
    uri.authority().map(|auth| auth.to_string())
}

fn empty() -> BoxBody<Bytes, hyper::Error> {
    Empty::<Bytes>::new()
        .map_err(|never| match never {})
        .boxed()
}

fn full<T: Into<Bytes>>(chunk: T) -> BoxBody<Bytes, hyper::Error> {
    Full::new(chunk.into())
        .map_err(|never| match never {})
        .boxed()
}

fn error_response<T: Into<Bytes>>(
    message: T,
    status_code: http::StatusCode,
) -> Response<BoxBody<Bytes, hyper::Error>> {
    let mut resp = Response::new(full(message));
    *resp.status_mut() = status_code;
    resp
}

// Create a TCP connection to host:port, build a tunnel between the connection and
// the upgraded connection
async fn tunnel(upgraded: Upgraded, addr: String) -> std::io::Result<()> {
    // Connect to remote server
    let mut server = TcpStream::connect(addr).await?;
    let mut upgraded = TokioIo::new(upgraded);

    // Proxying data
    let (_from_client, _from_server) =
        tokio::io::copy_bidirectional(&mut upgraded, &mut server).await?;

    Ok(())
}
