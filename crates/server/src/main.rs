use std::net::SocketAddr;
use telegrams::Telegram;
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}};

#[tokio::main]
async fn main() {
    const ADDR: &str = "127.0.0.1:8080";
    let listener = TcpListener::bind(ADDR).await.unwrap();

    println!("Listening on {ADDR}");

    loop {
        let (mut tcp_stream, address) = listener.accept().await.unwrap();
        println!("Client connected: {address}");

        tokio::spawn(async move {
            loop {
                if !process(&mut tcp_stream, address).await {
                    break;
                }
            }
        });
    }
}

/// Returns false if the connection should be closed.
async fn process(stream: &mut TcpStream, address: SocketAddr) -> bool {
    let mut buf = [0; 4096];

    match stream.read(&mut buf).await {
        Ok(0) => {
            println!("Client disconnected: {}", address.ip());
            false
        }
        Ok(n) => {
            let response = handle_message(&buf[..n], address);
            if let Err(e) = stream.write_all(response.as_bytes()).await {
                eprintln!("Failed to write to {address}: {e}");
                return false;
            }
            true
        }
        Err(e) => {
            eprintln!("Read error from {address}: {e}");
            false
        }
    }
}

fn handle_message(raw: &[u8], address: SocketAddr) -> String {
    let text = match std::str::from_utf8(raw) {
        Ok(t) => t,
        Err(_) => {
            println!("[{address}] Received non-UTF8 bytes ({} bytes)", raw.len());
            return "error: invalid UTF-8\n".to_string();
        }
    };

    match serde_json::from_str::<Telegram>(text) {
        Ok(telegram) => {
            handle_telegram(&telegram, address);
            format!("ok: {telegram}\n")
        }
        Err(e) => {
            println!("[{address}] Unrecognized message: {text} ({e})");
            format!("error: unrecognized telegram: {e}\n")
        }
    }
}

fn handle_telegram(telegram: &Telegram, address: SocketAddr) {
    match telegram {
        Telegram::BarcodeSensor(sensor) => {
            println!(
                "[{address}] Barcode sensor #{}: position={:.2}, velocity={}",
                sensor.sensor_id, sensor.position, sensor.velocity
            );
        }
        Telegram::OffsetSensor(sensor) => {
            println!(
                "[{address}] Offset sensor #{}: offset={:.2}",
                sensor.id, sensor.offset
            );
        }
        Telegram::Command(cmd) => {
            println!("[{address}] Command received: {cmd:?}");
        }
    }
}