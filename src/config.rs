use std::{env, format};
use crate::processor::processor_type::{ProcessorType};

const DEFAULT_READ_BUFFER_SIZE: usize = 8 * 1024;
const DEFAULT_QUEUE_MEMORY_LIMIT: usize = 8 * 1024 * 1024;

#[derive(Debug)]
pub struct Config {
    pub buffer_size: usize,
    pub queue_memory_limit: usize,
    pub processor_type: ProcessorType,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            buffer_size: DEFAULT_READ_BUFFER_SIZE,
            queue_memory_limit: DEFAULT_QUEUE_MEMORY_LIMIT,
            processor_type: ProcessorType::default(),
        }
    }
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        Ok(Self {
            buffer_size: read_size("BUFFER_SIZE_MB", 1024, DEFAULT_READ_BUFFER_SIZE)?,
            queue_memory_limit: read_size("QUEUE_SIZE_MB", 1024, DEFAULT_QUEUE_MEMORY_LIMIT)?,
            processor_type: read_processor("PROCESSOR_TYPE")?,
        })
    }
}

fn read_processor(key: &str) -> Result<ProcessorType, String> {
    match env::var(key) {
        Ok(v) => ProcessorType::try_from(v.as_str()),
        Err(env::VarError::NotPresent) => Ok(ProcessorType::Console),
        Err(err) => Err(format!("Failed to read {key}: {err}")),
    }
}

fn read_size(key: &str, multiplier: usize, default: usize) -> Result<usize, String> {
    match env::var(key) {
        Ok(value) => {
            let size = value
                .parse::<usize>()
                .map_err(|_| format!("Invalid {key}: {value}"))?;

            if size == 0 {
                return Err(format!("{key} must be greater than 0"));
            }

            size.checked_mul(multiplier)
                .ok_or_else(|| format!("{key} is too large"))
        }
        Err(env::VarError::NotPresent) => Ok(default),
        Err(err) => Err(format!("Failed to read {key}: {err}")),
    }
}
