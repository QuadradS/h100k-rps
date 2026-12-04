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

    pub fn decode(buffer: &mut Vec<u8>) -> Result<Option<Message>, ProtocolError> {
        if buffer.len() < Header::SIZE {
            return Ok(None);
        }

        let header = Header::decode(&buffer[0..Header::SIZE])?;
        let payload_size = header.payload_size as usize;

        if buffer.len() - Header::SIZE < payload_size {
            return Ok(None)
        }

        let message_size = Header::SIZE + payload_size;
        let payload = buffer[Header::SIZE..message_size].to_vec();
        let message = Self::new(header, payload)?;

        drop(buffer.drain(..message_size));

        Ok(Some(message))
    }
}
