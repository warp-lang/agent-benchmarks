"""Topological order: print an order of the nodes, or a cycle that prevents one."""

import heapq
import sys

UNVISITED, ON_PATH, FINISHED = 0, 1, 2


def topological(names, edges):
    """Return "order" and the nodes in order, or "cycle" and the cycle's nodes."""
    sorted_names = sorted(names)
    index = {name: i for i, name in enumerate(sorted_names)}

    adj = [[] for _ in sorted_names]
    indegree = [0] * len(sorted_names)
    seen = set()
    for from_name, to_name in edges:
        pair = (index[from_name], index[to_name])
        if pair in seen:
            continue
        seen.add(pair)
        adj[pair[0]].append(pair[1])
        indegree[pair[1]] += 1
    for targets in adj:
        targets.sort()

    ready = [node for node, degree in enumerate(indegree) if degree == 0]
    heapq.heapify(ready)
    order = []
    while ready:
        node = heapq.heappop(ready)
        order.append(sorted_names[node])
        for target in adj[node]:
            indegree[target] -= 1
            if indegree[target] == 0:
                heapq.heappush(ready, target)
    if len(order) == len(sorted_names):
        return "order", order

    state = [UNVISITED] * len(sorted_names)
    position = [0] * len(sorted_names)
    path = []
    for root in range(len(sorted_names)):
        if state[root] != UNVISITED:
            continue
        state[root] = ON_PATH
        position[root] = 0
        path.append(root)
        stack = [[root, 0]]
        while stack:
            frame = stack[-1]
            node, next_edge = frame
            if next_edge < len(adj[node]):
                target = adj[node][next_edge]
                frame[1] += 1
                if state[target] == ON_PATH:
                    cycle = [sorted_names[on] for on in path[position[target]:]]
                    return "cycle", cycle
                if state[target] == UNVISITED:
                    state[target] = ON_PATH
                    position[target] = len(path)
                    path.append(target)
                    stack.append([target, 0])
                continue
            state[node] = FINISHED
            path.pop()
            stack.pop()
    return "order", order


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
