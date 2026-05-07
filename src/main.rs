use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    upkg::run().await
}
