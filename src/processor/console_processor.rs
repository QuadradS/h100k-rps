use async_trait::async_trait;

use super::RequestProcessor;
pub struct ConsoleProcessor;

#[async_trait]
impl RequestProcessor for ConsoleProcessor {
     async fn process(&self, request: &[u8]) -> tokio::io::Result<()> {
        println!("Received: {}", String::from_utf8_lossy(request));
        Ok(())
    }
}

