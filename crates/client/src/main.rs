use telegrams::Telegram;
use telegrams::propulsion::barcode_sensor::BarcodeSensor;
use telegrams::levitation::offset_sensor::OffsetSensor;
use telegrams::control::CommandTelegram;
use telegrams::control::emergency_brake::EmergencyBrake;
use std::time::Duration;
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpStream, tcp::{OwnedReadHalf, OwnedWriteHalf}}};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let (mut read, mut write) = establish_connection("127.0.0.1:8080").await?;

    // -------------------------- SENDING THREAD -----------------------------

    tokio::spawn(async move {
        let telegrams = [
            Telegram::BarcodeSensor(BarcodeSensor {
                sensor_id: 1,
                position: 42.5,
                velocity: 3,
            }),
            Telegram::OffsetSensor(OffsetSensor {
                id: 2,
                offset: 0.15,
            }),
            Telegram::Command(CommandTelegram::EmergencyBrake(EmergencyBrake {
                reason: "overheating".into(),
            })),
        ];

        for (i, telegram) in telegrams.iter().enumerate().cycle() {
            let json = serde_json::to_string(telegram).unwrap();
            println!("Sending [{i}]: {json}");
            write_message(&mut write, json.as_bytes()).await;
            tokio::time::sleep(Duration::from_secs(1)).await;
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