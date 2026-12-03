use crate::protocol::errors::ProtocolError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MessageType {
    Request = 1,
    Ack = 2,
    ErrorResponse = 3,
    Ping = 4,
    Pong = 5,
}

impl TryFrom<u8> for MessageType {
    type Error = ProtocolError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Request),
            2 => Ok(Self::Ack),
            3 => Ok(Self::ErrorResponse),
            4 => Ok(Self::Ping),
            5 => Ok(Self::Pong),
            _ => Err(Self::Error::InvalidMessageType(value)),
        }
    }
}
