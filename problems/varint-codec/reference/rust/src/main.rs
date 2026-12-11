use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("read stdin");

    let mut lines: Vec<&str> = input.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    if lines.is_empty() {
        return;
    }
    let mode = lines[0].trim();
    let text = lines.get(1).map(|line| line.trim()).unwrap_or("");
    let data = hex_decode(text);
    if mode == "encode" {
        println!("{}", hex_encode(&encode(&data)));
    } else {
        println!("{}", decode(&data));
    }
}

fn hex_decode(text: &str) -> Vec<u8> {
    fn digit(byte: u8) -> u8 {
        match byte {
            b'0'..=b'9' => byte - b'0',
            b'a'..=b'f' => byte - b'a' + 10,
            b'A'..=b'F' => byte - b'A' + 10,
            _ => 0,
        }
    }
    let bytes = text.as_bytes();
    (0..bytes.len() / 2)
        .map(|k| digit(bytes[2 * k]) << 4 | digit(bytes[2 * k + 1]))
        .collect()
}

fn hex_encode(data: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(data.len() * 2);
    for &byte in data {
        out.push(DIGITS[(byte >> 4) as usize] as char);
        out.push(DIGITS[(byte & 0x0F) as usize] as char);
    }
    out
}

/// Returns the frame: the varint length, the payload, and four checksum bytes.
fn encode(payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 9);
    let mut value = payload.len() as u32;
    loop {
        let group = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            out.push(group | 0x80);
        } else {
            out.push(group);
            break;
        }
    }
    out.extend_from_slice(payload);
    out.extend_from_slice(&checksum(payload).to_be_bytes());
    out
}

fn checksum(payload: &[u8]) -> u32 {
    let mut value = 2166136261u32;
    for &byte in payload {
        value = (value ^ byte as u32).wrapping_mul(16777619);
    }
    value
}

/// Returns the answer line for the frame.
fn decode(frame: &[u8]) -> String {
    let total = frame.len();
    let mut value: u32 = 0;
    let mut at = 0usize;
    loop {
        if at == total {
            return format!("error truncated-varint {}", total);
        }
        let current = frame[at];
        if at == 4 {
            let low = current & 0x7F;
            if current & 0x80 != 0 || low > 0x0F || low == 0 {
                return "error overlong-varint 4".to_string();
            }
            value |= (low as u32) << 28;
            at += 1;
            break;
        }
        value |= ((current & 0x7F) as u32) << (7 * at);
        at += 1;
        if current & 0x80 == 0 {
            if current == 0 && at > 1 {
                return format!("error overlong-varint {}", at - 1);
            }
            break;
        }
    }

    let length = value as usize;
    if length > total - at {
        return format!("error truncated-payload {}", total);
    }
    let payload = &frame[at..at + length];
    at += length;
    if total - at < 4 {
        return format!("error truncated-checksum {}", total);
    }
    let expected = checksum(payload).to_be_bytes();
    for k in 0..4 {
        if frame[at + k] != expected[k] {
            return format!("error checksum-mismatch {}", at + k);
        }
    }
    at += 4;
    if at != total {
        return format!("error trailing-bytes {}", at);
    }
    if length == 0 {
        return "ok 0".to_string();
    }
    format!("ok {} {}", length, hex_encode(payload))
}
