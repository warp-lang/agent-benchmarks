use std::io::{self, Read};

fn main() {
    let mut text = String::new();
    io::stdin().read_to_string(&mut text).expect("read stdin");
    match text.find('\n') {
        None => println!("{}", matches(&text, "")),
        Some(cut) => {
            let rest = &text[cut + 1..];
            let subject = rest.strip_suffix('\n').unwrap_or(rest);
            println!("{}", matches(&text[..cut], subject));
        }
    }
}

/// Returns "match" or "no match".
fn matches(pattern: &str, subject: &str) -> String {
    let _ = (pattern, subject);
    "none".to_string()
}
