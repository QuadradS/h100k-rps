use async_trait::async_trait;

use super::RequestProcessor;

pub struct SizeProcessor;

#[async_trait]
impl RequestProcessor for SizeProcessor {
    async fn process(&self, request: &[u8]) -> tokio::io::Result<()> {
        println!("Received: {} bytes", request.len());
        Ok(())
    }
}
