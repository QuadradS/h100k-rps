use crate::protocol::header::Header;

pub struct Message {
    pub header: Header,
    pub pauload: Vec<u8>,
}