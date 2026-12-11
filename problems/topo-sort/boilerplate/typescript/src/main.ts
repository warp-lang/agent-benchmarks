import { readFileSync } from "node:fs";

type Edge = [string, string];

/**
 * Returns "order" and the nodes in order, or "cycle" and the cycle's nodes.
 */
function topological(names: string[], edges: Edge[]): { kind: string; nodes: string[] } {
  void names;
  void edges;
  return { kind: "none", nodes: [] };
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
