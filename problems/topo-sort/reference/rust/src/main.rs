use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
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
    let mut sorted: Vec<&str> = names.iter().map(|name| name.as_str()).collect();
    sorted.sort_unstable();

    let index: HashMap<&str, usize> = sorted
        .iter()
        .enumerate()
        .map(|(i, name)| (*name, i))
        .collect();

    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); sorted.len()];
    let mut indegree = vec![0usize; sorted.len()];
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    for (from, to) in edges {
        let pair = (index[from.as_str()], index[to.as_str()]);
        if !seen.insert(pair) {
            continue;
        }
        adj[pair.0].push(pair.1);
        indegree[pair.1] += 1;
    }
    for targets in adj.iter_mut() {
        targets.sort_unstable();
    }

    let mut ready: BinaryHeap<Reverse<usize>> = BinaryHeap::new();
    for (node, &degree) in indegree.iter().enumerate() {
        if degree == 0 {
            ready.push(Reverse(node));
        }
    }
    let mut order: Vec<String> = Vec::with_capacity(sorted.len());
    while let Some(Reverse(node)) = ready.pop() {
        order.push(sorted[node].to_string());
        for &target in &adj[node] {
            indegree[target] -= 1;
            if indegree[target] == 0 {
                ready.push(Reverse(target));
            }
        }
    }
    if order.len() == sorted.len() {
        return ("order".to_string(), order);
    }

    const UNVISITED: u8 = 0;
    const ON_PATH: u8 = 1;
    const FINISHED: u8 = 2;

    let mut state = vec![UNVISITED; sorted.len()];
    let mut position = vec![0usize; sorted.len()];
    let mut path: Vec<usize> = Vec::new();
    for root in 0..sorted.len() {
        if state[root] != UNVISITED {
            continue;
        }
        state[root] = ON_PATH;
        position[root] = path.len();
        path.push(root);
        let mut stack: Vec<(usize, usize)> = vec![(root, 0)];
        while let Some(&(node, next)) = stack.last() {
            if next < adj[node].len() {
                let target = adj[node][next];
                stack.last_mut().unwrap().1 += 1;
                match state[target] {
                    ON_PATH => {
                        let cycle = path[position[target]..]
                            .iter()
                            .map(|&on| sorted[on].to_string())
                            .collect();
                        return ("cycle".to_string(), cycle);
                    }
                    UNVISITED => {
                        state[target] = ON_PATH;
                        position[target] = path.len();
                        path.push(target);
                        stack.push((target, 0));
                    }
                    _ => {}
                }
                continue;
            }
            state[node] = FINISHED;
            path.pop();
            stack.pop();
        }
    }
    ("order".to_string(), order)
}
