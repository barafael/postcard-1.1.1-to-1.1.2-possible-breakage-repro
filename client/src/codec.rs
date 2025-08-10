use anyhow::{Context, anyhow};
use bytes::Buf;
use protocol::{ClientToSensor, SensorToClient};
use tokio_util::codec::{Decoder, Encoder};

#[derive(Debug, Clone, Copy)]
pub struct Codec;

impl Decoder for Codec {
    type Item = SensorToClient;
    type Error = anyhow::Error;

    fn decode(&mut self, src: &mut bytes::BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        let src_len = src.len();
        match postcard::take_from_bytes_cobs::<SensorToClient>(src) {
            Ok((msg, rest)) => {
                let msg_len = src_len - rest.len();
                src.advance(msg_len);
                Ok(Some(msg))
            }
            Err(e) => match e {
                postcard::Error::DeserializeUnexpectedEnd => Ok(None),
                e => Err(anyhow!(e)),
            },
        }
    }
}

impl Encoder<ClientToSensor> for Codec {
    type Error = anyhow::Error;

    fn encode(
        &mut self,
        item: ClientToSensor,
        dst: &mut bytes::BytesMut,
    ) -> Result<(), Self::Error> {
        let v = postcard::to_vec_cobs::<_, 64>(&item).context("Failed to serialize")?;
        dst.extend_from_slice(&v);
        Ok(())
    }
}
