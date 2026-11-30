use async_trait::async_trait;

pub mod console_processor;
pub mod processor_type;
pub mod size_processor;
pub mod file_processor;
pub mod factory;

pub trait Process: Send + Sync {
    async fn process(&self, request: &[u8]) -> tokio::io::Result<()>;
}

#[async_trait]
pub trait RequestProcessor: Send + Sync {
    async fn process(&self, request: &[u8]) -> tokio::io::Result<()>;
}
