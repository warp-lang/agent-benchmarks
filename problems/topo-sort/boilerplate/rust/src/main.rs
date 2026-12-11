use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("read stdin");

    let lines: Vec<&str> = input.lines().collect();
    if lines.is_empty() {
        return;
    }

    let mut at = 0;
    let n: usize = lines[at].trim().parse().unwrap_or(0);
    at += 1;

    let mut names: Vec<String> = Vec::with_capacity(n);
    while at < lines.len() && names.len() < n {
        let name = lines[at].trim();
        at += 1;
        if !name.is_empty() {
            names.push(name.to_string());
        }
    }

    let m: usize = if at < lines.len() {
        let m = lines[at].trim().parse().unwrap_or(0);
        at += 1;
        m
    } else {
        0
    };

    let mut edges: Vec<(String, String)> = Vec::with_capacity(m);
    while at < lines.len() && edges.len() < m {
        let fields: Vec<&str> = lines[at].split_whitespace().collect();
        at += 1;
        if fields.len() < 2 {
            continue;
        }
        edges.push((fields[0].to_string(), fields[1].to_string()));
    }

    let (kind, nodes) = topological(&names, &edges);
    println!("{}", kind);
    if kind == "cycle" {
        println!("{}", nodes.join(" "));
        return;
    }
    for name in &nodes {
        println!("{}", name);
    }
}

/// Returns "order" and the nodes in order, or "cycle" and the cycle's nodes.
fn topological(names: &[String], edges: &[(String, String)]) -> (String, Vec<String>) {
    let _ = (names, edges);
    ("none".to_string(), Vec::new())
}
