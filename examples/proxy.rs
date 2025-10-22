use sbx::{cli::DefaultAction, proxy::HttpProxy};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    HttpProxy::new(8080, DefaultAction::Allow, None, None)
        .serve()
        .await
}
