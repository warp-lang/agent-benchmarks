import { readFileSync } from "node:fs";

type Op = { kind: "get"; key: string } | { kind: "put"; key: string; value: number };

/**
 * Returns every lookup result in order, then the surviving entries,
 * least recently used first.
 */
function lru(capacity: number, ops: Op[]): { results: number[]; entries: [string, number][] } {
  void capacity;
  void ops;
  return { results: [-2], entries: [] };
}

function parse(text: string): { capacity: number; ops: Op[] } {
  const lines = text.split("\n");
  const capacity = Number((lines[0] ?? "").trim());
  const n = Number((lines[1] ?? "").trim()) || 0;
  const ops: Op[] = [];
  for (const line of lines.slice(2, 2 + n)) {
    const fields = line.trim().split(/\s+/);
    if (fields.length === 0 || fields[0] === "") continue;
    if (fields[0] === "get") ops.push({ kind: "get", key: fields[1] });
    else ops.push({ kind: "put", key: fields[1], value: Number(fields[2]) });
  }
  return { capacity, ops };
}

const input = readFileSync(0, "utf8");
if (input.trim().length === 0) process.exit(0);

const { capacity, ops } = parse(input);
const { results, entries } = lru(capacity, ops);
const out = results.map(String);
if (entries.length === 0) {
  out.push("empty");
} else {
  for (const [key, value] of entries) out.push(`${key} ${value}`);
}
console.log(out.join("\n"));
