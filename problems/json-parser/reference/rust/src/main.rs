use std::collections::HashSet;
use std::io::{self, Read};

const MAX_DEPTH: usize = 64;

struct Malformed(usize);

struct Parser {
    text: Vec<char>,
    pos: usize,
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("read stdin");
    let mut parser = Parser {
        text: input.chars().collect(),
        pos: 0,
    };
    match parser.document() {
        Ok(output) => println!("{}", output),
        Err(Malformed(index)) => {
            let (line, column) = position(&parser.text, index);
            println!("error {} {}", line, column);
        }
    }
}

fn position(text: &[char], index: usize) -> (usize, usize) {
    let mut line = 1;
    let mut start = 0;
    for (i, ch) in text[..index].iter().enumerate() {
        if *ch == '\n' {
            line += 1;
            start = i + 1;
        }
    }
    (line, index - start + 1)
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.text.get(self.pos).copied()
    }

    fn fail(&self) -> Malformed {
        Malformed(self.pos)
    }

    fn fail_at(&self, index: usize) -> Malformed {
        Malformed(index)
    }

    fn skip(&mut self) {
        while let Some(ch) = self.peek() {
            if ch != ' ' && ch != '\t' && ch != '\n' && ch != '\r' {
                break;
            }
            self.pos += 1;
        }
    }

    fn document(&mut self) -> Result<String, Malformed> {
        self.skip();
        let value = self.value(0)?;
        self.skip();
        if self.pos != self.text.len() {
            return Err(self.fail());
        }
        Ok(value)
    }

    fn value(&mut self, depth: usize) -> Result<String, Malformed> {
        match self.peek() {
            Some('{') => self.object(depth + 1),
            Some('[') => self.array(depth + 1),
            Some('"') => Ok(quote(&self.string()?)),
            Some('t') => {
                self.literal("true")?;
                Ok("true".to_string())
            }
            Some('f') => {
                self.literal("false")?;
                Ok("false".to_string())
            }
            Some('n') => {
                self.literal("null")?;
                Ok("null".to_string())
            }
            Some(ch) if ch == '-' || ch.is_ascii_digit() => self.number(),
            _ => Err(self.fail()),
        }
    }

    fn literal(&mut self, word: &str) -> Result<(), Malformed> {
        for expected in word.chars() {
            if self.peek() != Some(expected) {
                return Err(self.fail());
            }
            self.pos += 1;
        }
        Ok(())
    }

    fn digits(&mut self) -> bool {
        let first = self.pos;
        while let Some(ch) = self.peek() {
            if !ch.is_ascii_digit() {
                break;
            }
            self.pos += 1;
        }
        self.pos > first
    }

    fn number(&mut self) -> Result<String, Malformed> {
        let start = self.pos;
        if self.peek() == Some('-') {
            self.pos += 1;
        }
        match self.peek() {
            Some('0') => self.pos += 1,
            Some(ch) if ch.is_ascii_digit() => {
                self.pos += 1;
                while let Some(ch) = self.peek() {
                    if !ch.is_ascii_digit() {
                        break;
                    }
                    self.pos += 1;
                }
            }
            _ => return Err(self.fail()),
        }
        if self.peek() == Some('.') {
            self.pos += 1;
            if !self.digits() {
                return Err(self.fail());
            }
        }
        if matches!(self.peek(), Some('e') | Some('E')) {
            self.pos += 1;
            if matches!(self.peek(), Some('+') | Some('-')) {
                self.pos += 1;
            }
            if !self.digits() {
                return Err(self.fail());
            }
        }
        Ok(self.text[start..self.pos].iter().collect())
    }

    fn string(&mut self) -> Result<String, Malformed> {
        self.pos += 1;
        let mut out = String::new();
        loop {
            let ch = match self.peek() {
                Some(ch) => ch,
                None => return Err(self.fail()),
            };
            if ch == '"' {
                self.pos += 1;
                return Ok(out);
            }
            if ch == '\\' {
                let escape = self.pos;
                self.pos += 1;
                let ch = match self.peek() {
                    Some(ch) => ch,
                    None => return Err(self.fail()),
                };
                match ch {
                    '"' | '\\' | '/' => {
                        out.push(ch);
                        self.pos += 1;
                    }
                    'b' => {
                        out.push('\u{0008}');
                        self.pos += 1;
                    }
                    'f' => {
                        out.push('\u{000c}');
                        self.pos += 1;
                    }
                    'n' => {
                        out.push('\n');
                        self.pos += 1;
                    }
                    'r' => {
                        out.push('\r');
                        self.pos += 1;
                    }
                    't' => {
                        out.push('\t');
                        self.pos += 1;
                    }
                    'u' => out.push(self.unicode_escape(escape)?),
                    _ => return Err(self.fail()),
                }
                continue;
            }
            if (ch as u32) < 0x20 {
                return Err(self.fail());
            }
            out.push(ch);
            self.pos += 1;
        }
    }

    fn hex_unit(&mut self) -> Result<u32, Malformed> {
        self.pos += 1;
        let mut value = 0;
        for _ in 0..4 {
            let ch = match self.peek() {
                Some(ch) => ch,
                None => return Err(self.fail()),
            };
            let digit = match ch.to_digit(16) {
                Some(digit) => digit,
                None => return Err(self.fail()),
            };
            value = value * 16 + digit;
            self.pos += 1;
        }
        Ok(value)
    }

    fn unicode_escape(&mut self, escape: usize) -> Result<char, Malformed> {
        let value = self.hex_unit()?;
        if (0xD800..=0xDBFF).contains(&value) {
            if self.peek() == Some('\\') && self.text.get(self.pos + 1) == Some(&'u') {
                self.pos += 1;
                let low = self.hex_unit()?;
                if (0xDC00..=0xDFFF).contains(&low) {
                    let combined = 0x10000 + ((value - 0xD800) << 10) + (low - 0xDC00);
                    return Ok(char::from_u32(combined).expect("surrogate pair"));
                }
            }
            return Err(self.fail_at(escape));
        }
        if (0xDC00..=0xDFFF).contains(&value) {
            return Err(self.fail_at(escape));
        }
        Ok(char::from_u32(value).expect("code point"))
    }

    fn object(&mut self, depth: usize) -> Result<String, Malformed> {
        if depth > MAX_DEPTH {
            return Err(self.fail());
        }
        self.pos += 1;
        let mut members: Vec<(String, String)> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        self.skip();
        if self.peek() == Some('}') {
            self.pos += 1;
            return Ok("{}".to_string());
        }
        loop {
            self.skip();
            if self.peek() != Some('"') {
                return Err(self.fail());
            }
            let key_start = self.pos;
            let key = self.string()?;
            if seen.contains(&key) {
                return Err(self.fail_at(key_start));
            }
            seen.insert(key.clone());
            self.skip();
            if self.peek() != Some(':') {
                return Err(self.fail());
            }
            self.pos += 1;
            self.skip();
            let value = self.value(depth)?;
            members.push((key, value));
            self.skip();
            match self.peek() {
                Some(',') => {
                    self.pos += 1;
                    continue;
                }
                Some('}') => {
                    self.pos += 1;
                    break;
                }
                _ => return Err(self.fail()),
            }
        }
        members.sort_by(|a, b| a.0.cmp(&b.0));
        let mut out = String::from("{");
        for (i, (key, value)) in members.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&quote(key));
            out.push(':');
            out.push_str(value);
        }
        out.push('}');
        Ok(out)
    }

    fn array(&mut self, depth: usize) -> Result<String, Malformed> {
        if depth > MAX_DEPTH {
            return Err(self.fail());
        }
        self.pos += 1;
        let mut items: Vec<String> = Vec::new();
        self.skip();
        if self.peek() == Some(']') {
            self.pos += 1;
            return Ok("[]".to_string());
        }
        loop {
            self.skip();
            items.push(self.value(depth)?);
            self.skip();
            match self.peek() {
                Some(',') => {
                    self.pos += 1;
                    continue;
                }
                Some(']') => {
                    self.pos += 1;
                    break;
                }
                _ => return Err(self.fail()),
            }
        }
        let mut out = String::from("[");
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(item);
        }
        out.push(']');
        Ok(out)
    }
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
