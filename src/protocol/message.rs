use crate::protocol::{errors::ProtocolError, header::Header};

pub struct Message {
    header: Header,
    payload: Vec<u8>,
}

impl Message {
    pub fn new(header: Header, payload: Vec<u8>) -> Result<Self, ProtocolError> {
        if payload.len() != header.payload_size as usize {
            return Err(ProtocolError::PayloadSizeMismatch);
        }

        Ok(Self { header, payload })
    }
}
