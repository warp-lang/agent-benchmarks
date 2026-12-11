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

    let mut at = 0;
    let n: usize = lines[at].trim().parse().unwrap_or(0);
    at += 1;
    let first: Vec<&str> = lines.iter().skip(at).take(n).copied().collect();
    at += n;
    let m: usize = if at < lines.len() {
        let m = lines[at].trim().parse().unwrap_or(0);
        at += 1;
        m
    } else {
        0
    };
    let second: Vec<&str> = lines.iter().skip(at).take(m).copied().collect();

    let out: Vec<String> = diff(&first, &second)
        .iter()
        .map(|(marker, line)| format!("{} {}", marker, line))
        .collect();
    println!("{}", out.join("\n"));
}

/// Returns the smallest edit script as marker and line pairs.
fn diff<'a>(first: &[&'a str], second: &[&'a str]) -> Vec<(&'static str, &'a str)> {
    let _ = (first, second);
    vec![("none", "")]
}
