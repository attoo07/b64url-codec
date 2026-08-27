use std::io::{self, BufRead, Read, Write};

use crate::codec;

pub fn encode_stream<R: BufRead, W: Write>(
    mut reader: R,
    mut writer: W,
    url_safe: bool,
    pad: bool,
) -> io::Result<()> {
    let mut input = Vec::new();
    reader.read_to_end(&mut input)?;
    let encoded = codec::encode(&input, url_safe, pad);
    writer.write_all(encoded.as_bytes())?;
    writer.write_all(b"\n")?;
    writer.flush()
}

pub fn decode_stream<R: BufRead, W: Write>(
    mut reader: R,
    mut writer: W,
    url_safe: bool,
) -> io::Result<()> {
    let mut text = String::new();
    reader.read_to_string(&mut text)?;
    let bytes = codec::decode(&text, url_safe)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    writer.write_all(&bytes)?;
    writer.flush()
}
