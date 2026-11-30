#[derive(Debug)]
pub enum ProcessorType {
    Console,
    Size,
    File(String),
    DataBase(String),
}

impl Default for ProcessorType {
    fn default() -> Self {
        ProcessorType::Console
    }
}


impl TryFrom<&str> for ProcessorType {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value == "console" {
            return Ok(ProcessorType::Console);
        }

        if value == "size" {
            return Ok(ProcessorType::Size);
        }

        let (processor_type, processor_address) = value
            .split_once(":")
            .ok_or_else(|| format!("Invalid processor format: {value}"))?;

        match processor_type {
            "file" => Ok(Self::File(processor_address.to_string())),
            "database" => Ok(Self::File(processor_address.to_string())),
            _ => Err(format!("Unknown processor type: {value}")),
        }
    }
}