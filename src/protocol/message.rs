use crate::{
    processor::RequestProcessor,
    protocol::{errors::ProtocolError, header::Header, message_type::MessageType},
};
use std::io::{Error, ErrorKind};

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
            return Ok(None);
        }

        let message_size = Header::SIZE + payload_size;
        let payload = buffer[Header::SIZE..message_size].to_vec();
        let message = Self::new(header, payload)?;

        drop(buffer.drain(..message_size));

        Ok(Some(message))
    }

    pub fn encode(message: &Message) -> Vec<u8> {
        let mut bytes: Vec<u8> = Vec::with_capacity(Header::SIZE + message.payload.len());

        bytes.extend_from_slice(&Header::encode(&message.header));
        bytes.extend_from_slice(&message.payload);

        bytes
    }

    pub fn header(&self) -> &Header {
        &self.header
    }

    pub fn payload(&self) -> &Vec<u8> {
        &self.payload
    }

    pub async fn handle_message(
        message: &Message,
        processor: &dyn RequestProcessor,
    ) -> Result<Message, Error> {
        let header = message.header();

        let response_type = match header.message_type {
            MessageType::Ping => MessageType::Pong,
            MessageType::Request => {
                processor.process(message.payload()).await?;

                MessageType::Ack
            }
            _ => return Err(ErrorKind::InvalidInput.into()),
        };

        let response = Message::new(
            Header {
                version: header.version,
                message_type: response_type,
                request_id: header.request_id,
                payload_size: 0,
            },
            Vec::new(),
        )
        .map_err(|e: ProtocolError| std::io::Error::other(e))?;

        Ok(response)
    }
}
