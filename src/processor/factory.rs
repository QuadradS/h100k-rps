use super::{
    RequestProcessor,
    processor_type::ProcessorType,
    console_processor::ConsoleProcessor,
    size_processor::SizeProcessor,
    file_processor::FileProcessor,
};

pub struct ProcessorFactory {}

impl ProcessorFactory {
    pub async fn create(
        processor_type: &ProcessorType,
    ) -> tokio::io::Result<Box<dyn RequestProcessor>> {
        match processor_type {
            ProcessorType::Console => {
                Ok(Box::new(ConsoleProcessor))
            }
            ProcessorType::Size => {
                Ok(Box::new(SizeProcessor))
            }
            ProcessorType::File(path) => {
                Ok(Box::new(FileProcessor::new(&path).await?))
            }
            ProcessorType::DataBase(_) => todo!(),
        }
    }
}
