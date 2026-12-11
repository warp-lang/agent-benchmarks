use std::collections::{BTreeMap, HashMap};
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
    let mut values: HashMap<String, i64> = HashMap::new();
    let mut stamps: HashMap<String, u64> = HashMap::new();
    let mut by_stamp: BTreeMap<u64, String> = BTreeMap::new();
    let mut clock: u64 = 0;
    let mut results = Vec::new();

    for op in ops {
        match op {
            Op::Get(key) => match values.get(key) {
                Some(&value) => {
                    clock += 1;
                    if let Some(old) = stamps.insert(key.clone(), clock) {
                        by_stamp.remove(&old);
                    }
                    by_stamp.insert(clock, key.clone());
                    results.push(value);
                }
                None => results.push(-1),
            },
            Op::Put(key, value) => {
                if capacity == 0 {
                    continue;
                }
                clock += 1;
                if let Some(old) = stamps.insert(key.clone(), clock) {
                    by_stamp.remove(&old);
                    values.insert(key.clone(), *value);
                } else {
                    values.insert(key.clone(), *value);
                    if values.len() > capacity {
                        if let Some((evicted_stamp, evicted_key)) = by_stamp.pop_first() {
                            stamps.remove(&evicted_key);
                            values.remove(&evicted_key);
                            let _ = evicted_stamp;
                        }
                    }
                }
                by_stamp.insert(clock, key.clone());
            }
        }
    }

    let entries = by_stamp
        .into_values()
        .map(|key| Entry {
            value: values[&key],
            key,
        })
        .collect();
    (results, entries)
}
