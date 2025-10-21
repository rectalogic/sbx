use sbx::proxy::start_http_proxy;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    start_http_proxy(8000).await
}
