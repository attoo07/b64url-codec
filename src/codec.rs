use std::fmt;

const STD_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodecError {
    InvalidChar(char),
    InvalidLength,
    InvalidPadding,
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CodecError::InvalidChar(ch) => write!(f, "invalid base64 character {ch:?}"),
            CodecError::InvalidLength => write!(f, "invalid base64 length"),
            CodecError::InvalidPadding => write!(f, "invalid base64 padding"),
        }
    }
}

impl std::error::Error for CodecError {}

fn alphabet(url_safe: bool) -> &'static [u8; 64] {
    if url_safe { URL_ALPHABET } else { STD_ALPHABET }
}

pub fn encode(input: &[u8], url_safe: bool, pad: bool) -> String {
    let alpha = alphabet(url_safe);
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(alpha[((n >> 18) & 63) as usize] as char);
        out.push(alpha[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(alpha[((n >> 6) & 63) as usize] as char);
        } else if pad {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(alpha[(n & 63) as usize] as char);
        } else if pad {
            out.push('=');
        }
    }
    out
}

fn decode_value(byte: u8, url_safe: bool) -> Option<u8> {
    let alpha = alphabet(url_safe);
    alpha.iter().position(|&c| c == byte).map(|i| i as u8)
}

pub fn decode(input: &str, url_safe: bool) -> Result<Vec<u8>, CodecError> {
    let cleaned: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if cleaned.is_empty() {
        return Ok(Vec::new());
    }

    let mut data_len = cleaned.len();
    let mut padding = 0usize;
    while data_len > 0 && cleaned[data_len - 1] == b'=' {
        data_len -= 1;
        padding += 1;
    }
    if padding > 2 {
        return Err(CodecError::InvalidPadding);
    }
    if data_len % 4 == 1 {
        return Err(CodecError::InvalidLength);
    }
    if padding > 0 && cleaned.len() % 4 != 0 {
        return Err(CodecError::InvalidPadding);
    }
    if padding == 1 && data_len % 4 != 3 {
        return Err(CodecError::InvalidPadding);
    }
    if padding == 2 && data_len % 4 != 2 {
        return Err(CodecError::InvalidPadding);
    }

    let mut out = Vec::with_capacity((data_len / 4 + 1) * 3);
    for chunk in cleaned[..data_len].chunks(4) {
        if chunk.len() == 1 {
            return Err(CodecError::InvalidLength);
        }
        let mut n: u32 = 0;
        for (i, &byte) in chunk.iter().enumerate() {
            let value = decode_value(byte, url_safe)
                .ok_or(CodecError::InvalidChar(byte as char))?;
            n |= (value as u32) << (18 - i * 6);
        }
        out.push((n >> 16) as u8);
        if chunk.len() > 2 {
            out.push((n >> 8) as u8);
        }
        if chunk.len() > 3 {
            out.push(n as u8);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_standard_padding() {
        assert_eq!(encode(b"hello", false, true), "aGVsbG8=");
    }

    #[test]
    fn encodes_url_safe_without_padding() {
        assert_eq!(encode(&[0xfb, 0xff], true, false), "-_8");
    }

    #[test]
    fn decodes_standard_and_url_safe() {
        assert_eq!(decode("aGVsbG8=", false).unwrap(), b"hello".to_vec());
        assert_eq!(decode("-_8", true).unwrap(), vec![0xfb, 0xff]);
    }

    #[test]
    fn rejects_bad_padding() {
        assert!(matches!(decode("abc===", false), Err(CodecError::InvalidPadding)));
    }

    #[test]
    fn rejects_invalid_char() {
        assert!(matches!(decode("a$bc", false), Err(CodecError::InvalidChar('$'))));
    }
}
