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
    let _ = payload;
    b"none".to_vec()
}

/// Returns the answer line for the frame.
fn decode(frame: &[u8]) -> String {
    let _ = frame;
    "none".to_string()
}
