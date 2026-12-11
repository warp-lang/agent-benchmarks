use std::io::{self, Read};

pub enum Outcome {
    Value(i64),
    Error(usize),
}

/// Returns the value, or the 1-based offset where the expression has none.
pub fn evaluate(expression: &str) -> Outcome {
    let _ = expression;
    Outcome::Error(0)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("read stdin");
    match evaluate(&input) {
        Outcome::Value(value) => println!("{}", value),
        Outcome::Error(offset) => println!("error {}", offset),
    }
}
