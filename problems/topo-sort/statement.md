# Topological order

Read a directed graph and print a topological order of its nodes, or a cycle that prevents one.

## Input

Standard input:

1. `n`, the number of nodes.
2. `n` lines, one node name each.
3. `m`, the number of edges.
4. `m` lines, one edge each: `u`, a single space, and `v`, for an edge from `u` to `v`.

A node name is a non-empty run of lowercase ASCII letters and digits, and no two nodes share one. An edge names two nodes of the graph. The same edge may appear more than once, and a repeated edge is still one edge.

## Rules

- An order lists every node once, and for every edge from `u` to `v`, `u` comes before `v`.
- The order to print is the one that places the nodes one at a time: each node placed is the smallest-named node whose incoming edges all come from nodes already placed, and the first is the smallest-named node with no incoming edge. A graph with a cycle has no such order.
- A cycle lists nodes where each node has an edge to the next and the last has an edge to the first, and every node appears in it once.
- The cycle printed is the first one this walk finds. Take the nodes in increasing order of name and walk from each one that no walk has finished with. Walking from a node puts it on the path, then takes the targets of its edges in increasing order of name: a target that is on the path closes a cycle, which is that target followed by the nodes after it on the path, and the walk ends there; a target not yet finished with is walked from in turn; a target already finished with is passed over. A node whose targets have all been taken is finished with and leaves the path.

## Output

- If the graph has no cycle: one line `order`, then one line per node in the order.
- If the graph has a cycle: one line `cycle`, then one line holding the cycle's node names in order, separated by single spaces and nothing else.

## Limits

- `0 <= n <= 2000`
- `0 <= m <= 20000`
- Every case exits with status 0. A case whose output does not match is a failure.

## The code

`topological` in the starter is the function to implement. It receives the node names and the edges, and returns `"order"` and the nodes in order, or `"cycle"` and the cycle's nodes. `main` already reads the input and prints the result.
