use std::io::{self, Read};

/// Returns the decision for each request, in order.
fn decide(capacity: i64, num: i64, den: i64, timestamps: &[i64]) -> Vec<&'static str> {
    let _ = (capacity, num, den, timestamps);
    vec!["-"]
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("read stdin");
    let fields: Vec<&str> = input.split_whitespace().collect();
    if fields.len() < 4 {
        return;
    }
    let number = |index: usize| -> i64 { fields.get(index).and_then(|f| f.parse().ok()).unwrap_or(0) };
    let capacity = number(0);
    let num = number(1);
    let den = number(2);
    let count = number(3).max(0) as usize;
    let timestamps: Vec<i64> = (0..count).map(|i| number(4 + i)).collect();
    let mut output = String::new();
    for decision in decide(capacity, num, den, &timestamps) {
        output.push_str(decision);
        output.push('\n');
    }
    print!("{}", output);
}
