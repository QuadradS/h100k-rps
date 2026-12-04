use crate::protocol::errors::ProtocolError;

use super::message_type::MessageType;

pub struct Header {
    pub version: u8,
    pub message_type: MessageType,
    pub request_id: u64,
    pub payload_size: u32,
}

impl Header {
    pub const SIZE: usize = 14;

    pub fn encode(&self) -> [u8; Self::SIZE] {
        let mut bytes = [0; Self::SIZE];

        bytes[0] = self.version;
        bytes[1] = self.message_type as u8;
        bytes[2..10].copy_from_slice(&self.request_id.to_be_bytes());
        bytes[10..14].copy_from_slice(&self.payload_size.to_be_bytes());

        bytes
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, ProtocolError> {
        if bytes.len() != Self::SIZE {
            return Err(ProtocolError::InvalidHeaderSize(bytes.len()));
        }

        let request_id_bytes = bytes[2..10]
            .try_into()
            .map_err(|_| ProtocolError::InvalidHeaderSize(bytes.len()))?;

        let payload_size_bytes = bytes[10..14]
            .try_into()
            .map_err(|_| ProtocolError::InvalidHeaderSize(bytes.len()))?;

        Ok(Self {
            version: bytes[0],
            message_type: MessageType::try_from(bytes[1])?,
            request_id: u64::from_be_bytes(request_id_bytes),
            payload_size: u32::from_be_bytes(payload_size_bytes),
        })
    }
}
