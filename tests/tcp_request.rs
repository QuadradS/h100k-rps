use std::{
    io::{self, Read, Write},
    net::TcpStream,
    time::Duration,
};

#[test]
#[ignore = "reqired server on port: 127.0.0.1:8080"]
fn request_receives_ack_with_same_id() -> io::Result<()> {
    let mut socket = TcpStream::connect("127.0.0.1:8080")?;
    socket.set_read_timeout(Some(Duration::from_secs(5)))?;

    for _ in 0..50000 {
        let request_id = 42_u64;
        let payload = b"hello1";

        let mut request = Vec::new();
        request.extend_from_slice(&[1, 1]); // версия 1, тип Request
        request.extend_from_slice(&request_id.to_be_bytes());
        request.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        request.extend_from_slice(payload);
        socket.write_all(&request)?;

        let mut response = [0u8; 14];
        socket.read_exact(&mut response)?;

        assert_eq!(response[0], 1, "версия протокола");
        assert_eq!(response[1], 2, "ожидался Ack");
        assert_eq!(&response[2..10], &request_id.to_be_bytes(), "request_id");
        assert_eq!(&response[10..14], &0u32.to_be_bytes(), "размер тела Ack");
    }

    Ok(())
}
