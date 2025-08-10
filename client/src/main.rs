use std::time::Duration;

use anyhow::Context;
use device::list_devices;
use futures::{SinkExt, StreamExt};
use protocol::ClientToSensor;

mod codec;
mod device;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let devices = list_devices()?;
    let chosen_port = devices
        .first()
        .context("No devices found")?
        .port_name
        .clone();
    let (mut sink, mut stream) = device::open(&chosen_port).context("Failed to open")?;
    loop {
        println!("sending ping...");
        sink.send(ClientToSensor::Ping).await?;
        let reply = stream.next().await;
        match reply {
            Some(Ok(reply)) => {
                println!("got: {:?}", reply);
            }
            Some(Err(e)) => {
                eprintln!("Receive error: {e:?}");
                continue;
            }
            None => {
                eprintln!("Device disconnected, exiting");
                break;
            }
        };

        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    Ok(())
}
