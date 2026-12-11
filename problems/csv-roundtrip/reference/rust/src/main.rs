use std::io::{self, Read};

const BOM: char = '\u{feff}';

struct Malformed;

fn main() {
    let mut data = Vec::new();
    io::stdin().read_to_end(&mut data).expect("read stdin");
    let text: Vec<char> = String::from_utf8(data.clone())
        .expect("valid UTF-8")
        .chars()
        .collect();
    let (present, rows) = match parse(&text) {
        Ok(parsed) => parsed,
        Err(Malformed) => return,
    };
    let canonical = serialize(&rows);
    let document = if present {
        format!("{}{}", BOM, canonical)
    } else {
        canonical.clone()
    };
    let records: Vec<String> = rows
        .iter()
        .map(|fields| {
            let quoted: Vec<String> = fields.iter().map(|field| quote(field)).collect();
            format!("[{}]", quoted.join(","))
        })
        .collect();
    let mut out = String::from("{\"bom\":");
    out.push_str(if present { "true" } else { "false" });
    out.push_str(",\"rows\":[");
    out.push_str(&records.join(","));
    out.push_str("],\"serialized\":");
    out.push_str(&quote(&canonical));
    out.push_str(",\"roundtrip\":");
    out.push_str(if document.as_bytes() == &data[..] {
        "true"
    } else {
        "false"
    });
    out.push('}');
    println!("{}", out);
}

fn parse(chars: &[char]) -> Result<(bool, Vec<Vec<String>>), Malformed> {
    let present = chars.first() == Some(&BOM);
    let text = if present { &chars[1..] } else { chars };
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut pos = 0;
    let size = text.len();
    if size == 0 {
        return Ok((present, rows));
    }
    let mut fields: Vec<String> = Vec::new();
    loop {
        if pos < size && text[pos] == '"' {
            pos += 1;
            let mut collected = String::new();
            loop {
                if pos >= size {
                    return Err(Malformed);
                }
                let ch = text[pos];
                if ch == '"' {
                    if pos + 1 < size && text[pos + 1] == '"' {
                        collected.push('"');
                        pos += 2;
                        continue;
                    }
                    pos += 1;
                    break;
                }
                collected.push(ch);
                pos += 1;
            }
            if pos < size && text[pos] != ',' && text[pos] != '\r' && text[pos] != '\n' {
                return Err(Malformed);
            }
            fields.push(collected);
        } else {
            let start = pos;
            while pos < size {
                let ch = text[pos];
                if ch == ',' || ch == '"' || ch == '\r' || ch == '\n' {
                    break;
                }
                pos += 1;
            }
            if pos < size && text[pos] == '"' {
                return Err(Malformed);
            }
            fields.push(text[start..pos].iter().collect());
        }
        if pos >= size {
            rows.push(fields);
            break;
        }
        let ch = text[pos];
        if ch == ',' {
            pos += 1;
            continue;
        }
        if ch == '\r' {
            if pos + 1 >= size || text[pos + 1] != '\n' {
                return Err(Malformed);
            }
            pos += 2;
        } else if ch == '\n' {
            pos += 1;
        } else {
            return Err(Malformed);
        }
        rows.push(std::mem::take(&mut fields));
        if pos >= size {
            break;
        }
    }
    Ok((present, rows))
}

fn serialize(rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    for fields in rows {
        for (i, field) in fields.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            if field
                .chars()
                .any(|ch| ch == '"' || ch == ',' || ch == '\r' || ch == '\n')
            {
                out.push('"');
                out.push_str(&field.replace('"', "\"\""));
                out.push('"');
            } else {
                out.push_str(field);
            }
        }
        out.push_str("\r\n");
    }
    out
}

fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}
