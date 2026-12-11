import { readFileSync } from "node:fs";

type Op = { kind: "get"; key: string } | { kind: "put"; key: string; value: number };

/**
 * Returns every lookup result in order, then the surviving entries,
 * least recently used first.
 */
function lru(capacity: number, ops: Op[]): { results: number[]; entries: [string, number][] } {
  const cache = new Map<string, number>();
  const results: number[] = [];
  for (const op of ops) {
    if (op.kind === "get") {
      const value = cache.get(op.key);
      if (value === undefined) {
        results.push(-1);
        continue;
      }
      cache.delete(op.key);
      cache.set(op.key, value);
      results.push(value);
      continue;
    }
    if (capacity === 0) continue;
    cache.delete(op.key);
    cache.set(op.key, op.value);
    if (cache.size > capacity) {
      const oldest = cache.keys().next();
      if (!oldest.done) cache.delete(oldest.value);
    }
  }
  return { results, entries: [...cache.entries()] };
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
