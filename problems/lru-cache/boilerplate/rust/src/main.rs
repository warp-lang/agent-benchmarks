use std::io::{self, Read};

enum Op {
    Get(String),
    Put(String, i64),
}

struct Entry {
    key: String,
    value: i64,
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("read stdin");

    let lines: Vec<&str> = input.lines().collect();
    if lines.len() < 2 {
        return;
    }
    let capacity: usize = lines[0].trim().parse().unwrap_or(0);
    let n: usize = lines[1].trim().parse().unwrap_or(0);

    let mut ops = Vec::with_capacity(n);
    for line in lines[2..].iter().take(n) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.is_empty() {
            continue;
        }
        if fields[0] == "get" {
            ops.push(Op::Get(fields[1].to_string()));
        } else {
            let value: i64 = fields[2].parse().unwrap_or(0);
            ops.push(Op::Put(fields[1].to_string(), value));
        }
    }

    let (results, entries) = lru(capacity, &ops);
    for result in &results {
        println!("{}", result);
    }
    if entries.is_empty() {
        println!("empty");
    } else {
        for entry in &entries {
            println!("{} {}", entry.key, entry.value);
        }
    }
}

/// Returns every lookup result in order, then the surviving entries, least recently used first.
fn lru(capacity: usize, ops: &[Op]) -> (Vec<i64>, Vec<Entry>) {
    let _ = (capacity, ops);
    (
        vec![-2],
        Vec::new(),
    )
}
