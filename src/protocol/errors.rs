use std::{
    error::Error,
    fmt::{Display, Formatter},
};

#[derive(Debug)]
pub enum ProtocolError {
    InvalidMessageType(u8),
    UnsupportedVersion(u8),
    InvalidHeaderSize(usize),
    PayloadTooLarge(u32),
    PayloadSizeMismatch,
}

impl Display for ProtocolError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), std::fmt::Error> {
        match self {
            Self::InvalidMessageType(v) => write!(f, "invalid message type: {}", v),
            Self::UnsupportedVersion(v) => write!(f, "unsupported version: {}", v),
            Self::InvalidHeaderSize(v) => write!(f, "invalid header size: {}", v),
            Self::PayloadTooLarge(v) => write!(f, "payload too large: {}", v),
            Self::PayloadSizeMismatch => write!(f, "payload size mismatch"),
        }
    }
}

impl Error for ProtocolError {}
