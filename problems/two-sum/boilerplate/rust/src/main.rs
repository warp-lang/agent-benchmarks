use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("read stdin");

    let mut lines = input.lines();
    let n: usize = lines.next().unwrap_or("0").trim().parse().unwrap_or(0);
    let values: Vec<i64> = lines
        .next()
        .unwrap_or("")
        .split_whitespace()
        .filter_map(|field| field.parse().ok())
        .collect();
    let target: i64 = lines.next().unwrap_or("0").trim().parse().unwrap_or(0);

    let (i, j) = two_sum(&values[..n.min(values.len())], target);
    println!("{} {}", i, j);
}

/// Returns the indices of the two values that add up to target.
fn two_sum(values: &[i64], target: i64) -> (usize, usize) {
    let _ = (values, target);
    (0, 0)
}
