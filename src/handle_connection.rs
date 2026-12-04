use crate::{
    monitoring::Metrics,
    processor::RequestProcessor,
    protocol::{header::Header, message::Message, message_type::MessageType},
};
use std::io::{Error, ErrorKind};
use std::sync::atomic::Ordering::Relaxed;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub async fn handle_connection(
    socket: &mut tokio::net::TcpStream,
    read_buffer_size: usize,
    processor: &dyn RequestProcessor,
    metrics: &Metrics,
) -> std::io::Result<()> {
    let mut buffer = vec![0u8; read_buffer_size];
    let mut pending = Vec::new();

    loop {
        let n = socket.read(&mut buffer).await?;
        if n == 0 {
            return Ok(());
        }

        metrics.received_bytes.fetch_add(n as u64, Relaxed);
        pending.extend_from_slice(&buffer[..n]);

        while let Some(message) = Message::decode(&mut pending)
            .map_err(|error| return Error::new(ErrorKind::InvalidData, error))?
        {
            let response = Message::handle_message(&message, processor).await?;
            socket.write_all(&Message::encode(&response)).await?;
        }
    }
}
