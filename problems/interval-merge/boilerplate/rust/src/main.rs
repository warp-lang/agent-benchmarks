use std::io::{self, Read};

struct Interval {
    start: i64,
    end: i64,
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("read stdin");

    let lines: Vec<&str> = input.lines().collect();
    if lines.is_empty() {
        return;
    }
    let n: usize = lines[0].trim().parse().unwrap_or(0);

    let mut intervals = Vec::with_capacity(n);
    for line in lines[1..].iter().take(n) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 2 {
            continue;
        }
        let start: i64 = fields[0].parse().unwrap_or(0);
        let end: i64 = fields[1].parse().unwrap_or(0);
        intervals.push(Interval { start, end });
    }

    let (merged, overlaps) = merge(&intervals);
    println!("{}", merged.len());
    for item in &merged {
        println!("{} {}", item.start, item.end);
    }
    println!("{}", overlaps);
}

/// Returns the merged union in increasing order of start, and the overlap count.
fn merge(intervals: &[Interval]) -> (Vec<Interval>, i64) {
    let _ = intervals;
    (Vec::new(), -1)
}
