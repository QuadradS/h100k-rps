use async_trait::async_trait;
use tokio::{io::AsyncWriteExt, sync::Mutex};

use crate::processor::RequestProcessor;

pub struct FileProcessor {
    pub file: tokio::sync::Mutex<tokio::fs::File>,
}

#[async_trait]
impl RequestProcessor for FileProcessor {
    async fn process(&self, request: &[u8]) -> std::io::Result<()> {
        let mut file = self.file.lock().await;

        file.write_all(request).await?;

        Ok(())
    }
}

impl FileProcessor {
    pub async fn new(path: &str) -> std::io::Result<Self> {
        let file = tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .await?;

        Ok(Self {
            file: Mutex::new(file),
        })
    }
}
