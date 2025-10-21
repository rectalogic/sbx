use sbx::proxy::HttpProxy;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    HttpProxy::new(8000).serve().await
}
