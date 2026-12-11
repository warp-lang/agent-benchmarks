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
    let mut sorted: Vec<&Interval> = intervals
        .iter()
        .filter(|item| item.start < item.end)
        .collect();
    sorted.sort_by_key(|item| (item.start, item.end));

    let mut merged: Vec<Interval> = Vec::new();
    for item in sorted {
        match merged.last_mut() {
            Some(last) if item.start <= last.end => {
                if item.end > last.end {
                    last.end = item.end;
                }
            }
            _ => merged.push(Interval {
                start: item.start,
                end: item.end,
            }),
        }
    }

    let mut overlaps: i64 = 0;
    for i in 0..intervals.len() {
        for j in (i + 1)..intervals.len() {
            let start = intervals[i].start.max(intervals[j].start);
            let end = intervals[i].end.min(intervals[j].end);
            if start < end {
                overlaps += 1;
            }
        }
    }
    (merged, overlaps)
}
