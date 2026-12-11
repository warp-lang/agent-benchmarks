"""Topological order: print an order of the nodes, or a cycle that prevents one."""

import sys


def topological(names, edges):
    """Return "order" and the nodes in order, or "cycle" and the cycle's nodes."""
    _ = names, edges
    return "none", []


def main():
    lines = sys.stdin.read().splitlines()
    if not lines:
        return
    at = 0
    n = int(lines[at].strip())
    at += 1

    names = []
    while at < len(lines) and len(names) < n:
        name = lines[at].strip()
        at += 1
        if name:
            names.append(name)

    m = 0
    if at < len(lines):
        m = int(lines[at].strip())
        at += 1

    edges = []
    while at < len(lines) and len(edges) < m:
        fields = lines[at].split()
        at += 1
        if len(fields) < 2:
            continue
        edges.append((fields[0], fields[1]))

    kind, nodes = topological(names, edges)
    out = [kind]
    if kind == "cycle":
        out.append(" ".join(nodes))
    else:
        out.extend(nodes)
    print("\n".join(out))


if __name__ == "__main__":
    main()
