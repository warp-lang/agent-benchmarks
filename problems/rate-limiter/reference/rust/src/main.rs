use std::io::{self, Read};

/// Returns the decision for each request, in order.
///
/// The bucket's credit is carried as a whole number of 1/den token units,
/// which keeps every step exact: `full` is the bucket's capacity in those
/// units, and a request costs `den` of them.
fn decide(capacity: i64, num: i64, den: i64, timestamps: &[i64]) -> Vec<&'static str> {
    let full = capacity * den;
    let mut credit = full;
    let mut now: i64 = 0;
    let mut decisions = Vec::with_capacity(timestamps.len());
    for &stamp in timestamps {
        if stamp > now {
            credit = full.min(credit + (stamp - now) * num);
            now = stamp;
        }
        if credit >= den {
            credit -= den;
            decisions.push("allowed");
        } else {
            decisions.push("denied");
        }
    }
    decisions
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
