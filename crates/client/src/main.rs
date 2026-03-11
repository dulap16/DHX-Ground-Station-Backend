use telegrams::test::Test;
use std::time::Duration;
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpStream, tcp::{OwnedReadHalf, OwnedWriteHalf}}};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let (mut read, mut write) = establish_connection("127.0.0.1:8080").await?;

    write_message(&mut write, b"hello").await;

    // -------------------------- SENDING THREAD -----------------------------

    let mut counter = 0i32;

    tokio::spawn(async move {
        loop {
            let test = Test {index: counter, message: String::from("heartbeat") };
            let telegram = serde_json::to_string(&test).unwrap();
            write_message(&mut write, telegram.as_bytes()).await;

            counter = counter + 1;
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    });

    // -------------------------- LISTENING THREAD -----------------------------

    tokio::spawn(async move {
        loop {
            let _ = expect_response(&mut read).await;
        }
    });

    tokio::signal::ctrl_c().await.ok();
    Ok(())
}

async fn establish_connection(address: &str) -> std::io::Result<(OwnedReadHalf, OwnedWriteHalf)> {
    let handle = TcpStream::connect(address).await?;
    Ok(handle.into_split())
}

async fn write_message(writer: &mut OwnedWriteHalf, message: &[u8]) {
    let _ = writer.write_all(message).await;
}

async fn expect_response(reader: &mut OwnedReadHalf) {
    let mut buf = [0; 1024];
    match reader.read(&mut buf).await {
            Ok(0) => {
                // println!("disconnected");
            }
            Ok(n) => {
                print_response(&buf, n);
            }
            Err(e) => {
                eprintln!("Error {:?}", e);
            }
        }
}

fn print_response(buffer: &[u8], n: usize) {
    match std::str::from_utf8(&buffer[0..n]) {
        Ok(text) => {
            println!("Got string {text}");
        }
        Err(_) => {
            println!("Got raw bytes {:?}", &buffer[0..n]);
        }
    }
}