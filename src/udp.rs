use tokio::net::UdpSocket; //async UDP socket
use crate::span::Span;
use crate::store::SpanStore;

pub async fn listen(store: SpanStore, port: u16){
    let addr = format!("0.0.0.0:{}", port);
    let socket = UdpSocket::bind(&addr).await.unwrap();
    println!("UDP listening on {}", addr);

    let mut buf = [0u8; 65535];

    loop{
        let (len, src) = socket.recv_from(&mut buf).await.unwrap();
        let data = &buf[..len];

        match serde_json::from_slice::<Span>(data) {
            Ok(span) => {
                println!("[UDP] Received span from {}: {:?}", src, span);
                store.insert(span);
            }
            Err(e) => eprintln!("Failed to decode span: {}", e),
        }
    }
}