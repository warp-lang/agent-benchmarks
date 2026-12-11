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
    let (n, m) = (first.len(), second.len());
    let mut lcs = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i][j] = if first[i] == second[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }

    let mut script: Vec<(&'static str, &'a str)> = Vec::with_capacity(n + m);
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if first[i] == second[j] {
            script.push(("=", first[i]));
            i += 1;
            j += 1;
        } else if lcs[i + 1][j] == lcs[i][j] {
            script.push(("-", first[i]));
            i += 1;
        } else {
            script.push(("+", second[j]));
            j += 1;
        }
    }
    while i < n {
        script.push(("-", first[i]));
        i += 1;
    }
    while j < m {
        script.push(("+", second[j]));
        j += 1;
    }
    script
}
