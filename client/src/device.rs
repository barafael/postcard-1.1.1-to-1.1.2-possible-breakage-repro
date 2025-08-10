use cfg_if::cfg_if;
use futures::{
    StreamExt,
    stream::{SplitSink, SplitStream},
};
use itertools::Itertools;
use protocol::ClientToSensor;
use tokio_serial::{
    SerialPortBuilderExt, SerialPortInfo, SerialPortType, SerialStream, UsbPortInfo,
};
use tokio_util::codec::Framed;
use tracing::info;

use crate::codec::Codec;

type MySink = SplitSink<Framed<SerialStream, Codec>, ClientToSensor>;
type MyStream = SplitStream<Framed<SerialStream, Codec>>;

const SERIAL_BAUDRATE: u32 = 115_200;

pub fn list_devices() -> anyhow::Result<Vec<SerialPortInfo>> {
    use itertools::Either::{Left as Prio, Right as Other};
    let (prio, _others): (Vec<_>, Vec<_>) = tokio_serial::available_ports()?
        .into_iter()
        .partition_map(|info| match &info.port_type {
            SerialPortType::UsbPort(UsbPortInfo { manufacturer, .. })
                if *manufacturer == Some("Embassy".to_string()) =>
            {
                Prio(info)
            }
            _ => Other(info),
        });
    Ok(prio)
}

pub fn open(port_name: &str) -> anyhow::Result<(MySink, MyStream)> {
    cfg_if!(
        if #[cfg(unix)] {
            use anyhow::Context;
            let mut stream = tokio_serial::new(port_name, SERIAL_BAUDRATE).open_native_async()?;

            stream
                .set_exclusive(false)
                .context("Unable to set serial port exclusive to false")?;
            let stream = stream;
        } else {
            let stream = tokio_serial::new(port_name, SERIAL_BAUDRATE).open_native_async()?;
        }
    );

    info!(%port_name, "serial device opened");

    let codec: Codec = Codec;

    let framed = Framed::new(stream, codec);
    let (sink, stream) = framed.split();

    Ok((sink, stream))
}
