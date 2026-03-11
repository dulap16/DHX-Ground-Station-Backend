use std::net::SocketAddr;
use telegrams::test::Test;
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}};

#[tokio::main]
async fn main() {
    const PORT : &str = "127.0.0.1:8080";
    let listener = TcpListener::bind(PORT).await.unwrap();

    println!("Listening on {:?}", PORT);

    loop {
        let result = listener.accept().await;
        let (mut tcp_stream, address) = result.unwrap();

        println!("{:?}", address);

        tokio::spawn( async move {
            loop {
                process(&mut tcp_stream, address).await;
            }
        });
    }
}

async fn process(stream : &mut TcpStream, address: SocketAddr){
    // let (read, mut write) = stream.into_split();

    let mut buf = [0; 1024];

    match stream.read(&mut buf).await {
        Ok(0) => {
            println!("Client disconnected: {:?}", address.ip());
            return ;
        }
        Ok(n) => {
            let response = "Error: unimplemented\n";
            let mut received: &str = "Non-string message received";

            if let Ok(text) = std::str::from_utf8(&buf[0..n]) {
                if let Ok(object) = serde_json::from_str::<Test>(text) {
                    println!("Received object: {}", object);
                } else {
                    println!("Received text: {text}");
                }

                received = text;
            } else {
                println!("Received raw bytes: {:?}", &buf[0..n]);
                received = response;
            }
            
            if let Err(e) = stream.write_all(received.as_bytes()).await {
                eprintln!("Failed to write to socket: {}", e);
            }
        }
        Err(e) => {
            eprintln!("Error when reading buffer: {e}");
        }
    }

}