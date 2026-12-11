import { readFileSync } from "node:fs";

type Edge = [string, string];

class MinHeap {
  private items: number[] = [];

  get size(): number {
    return this.items.length;
  }

  push(value: number): void {
    const items = this.items;
    items.push(value);
    let i = items.length - 1;
    while (i > 0) {
      const parent = (i - 1) >> 1;
      if (items[parent] <= items[i]) break;
      [items[parent], items[i]] = [items[i], items[parent]];
      i = parent;
    }
  }

  pop(): number {
    const items = this.items;
    const top = items[0];
    const last = items.pop() as number;
    if (items.length > 0) {
      items[0] = last;
      let i = 0;
      for (;;) {
        const left = 2 * i + 1;
        const right = left + 1;
        let smallest = i;
        if (left < items.length && items[left] < items[smallest]) smallest = left;
        if (right < items.length && items[right] < items[smallest]) smallest = right;
        if (smallest === i) break;
        [items[smallest], items[i]] = [items[i], items[smallest]];
        i = smallest;
      }
    }
    return top;
  }
}

const UNVISITED = 0;
const ON_PATH = 1;
const FINISHED = 2;

/**
 * Returns "order" and the nodes in order, or "cycle" and the cycle's nodes.
 */
function topological(names: string[], edges: Edge[]): { kind: string; nodes: string[] } {
  const sorted = [...names].sort();
  const index = new Map<string, number>();
  sorted.forEach((name, i) => index.set(name, i));

  const adj: number[][] = sorted.map(() => []);
  const indegree: number[] = sorted.map(() => 0);
  const seen = new Set<string>();
  for (const [from, to] of edges) {
    const u = index.get(from) as number;
    const v = index.get(to) as number;
    const key = `${u},${v}`;
    if (seen.has(key)) continue;
    seen.add(key);
    adj[u].push(v);
    indegree[v] += 1;
  }
  for (const targets of adj) targets.sort((a, b) => a - b);

  const ready = new MinHeap();
  indegree.forEach((degree, node) => {
    if (degree === 0) ready.push(node);
  });
  const order: string[] = [];
  while (ready.size > 0) {
    const node = ready.pop();
    order.push(sorted[node]);
    for (const target of adj[node]) {
      indegree[target] -= 1;
      if (indegree[target] === 0) ready.push(target);
    }
  }
  if (order.length === sorted.length) return { kind: "order", nodes: order };

  const state: number[] = sorted.map(() => UNVISITED);
  const position: number[] = sorted.map(() => 0);
  const path: number[] = [];
  for (let root = 0; root < sorted.length; root += 1) {
    if (state[root] !== UNVISITED) continue;
    state[root] = ON_PATH;
    position[root] = 0;
    path.push(root);
    const stack: [number, number][] = [[root, 0]];
    while (stack.length > 0) {
      const frame = stack[stack.length - 1];
      const node = frame[0];
      if (frame[1] < adj[node].length) {
        const target = adj[node][frame[1]];
        frame[1] += 1;
        if (state[target] === ON_PATH) {
          const cycle = path.slice(position[target]).map((on) => sorted[on]);
          return { kind: "cycle", nodes: cycle };
        }
        if (state[target] === UNVISITED) {
          state[target] = ON_PATH;
          position[target] = path.length;
          path.push(target);
          stack.push([target, 0]);
        }
        continue;
      }
      state[node] = FINISHED;
      path.pop();
      stack.pop();
    }
  }
  return { kind: "order", nodes: order };
}

const input = readFileSync(0, "utf8");
if (input.trim().length === 0) process.exit(0);
const lines = input.split("\n");

let at = 0;
const n = Number((lines[at] ?? "").trim()) || 0;
at += 1;

const names: string[] = [];
while (at < lines.length && names.length < n) {
  const name = (lines[at] ?? "").trim();
  at += 1;
  if (name !== "") names.push(name);
}

const m = at < lines.length ? Number((lines[at] ?? "").trim()) || 0 : 0;
at += 1;

const edges: Edge[] = [];
while (at < lines.length && edges.length < m) {
  const fields = (lines[at] ?? "").trim().split(/\s+/);
  at += 1;
  if (fields.length < 2 || fields[0] === "") continue;
  edges.push([fields[0], fields[1]]);
}

const { kind, nodes } = topological(names, edges);
const out = [kind];
if (kind === "cycle") out.push(nodes.join(" "));
else out.push(...nodes);
console.log(out.join("\n"));
