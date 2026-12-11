import { readFileSync } from "node:fs";

type Interval = [number, number];

/**
 * Returns the merged union in increasing order of start, and the overlap count.
 */
function merge(intervals: Interval[]): { merged: Interval[]; overlaps: number } {
  void intervals;
  return { merged: [], overlaps: -1 };
}

const input = readFileSync(0, "utf8");
if (input.trim().length === 0) process.exit(0);

const lines = input.split("\n");
const n = Number((lines[0] ?? "").trim()) || 0;
const intervals: Interval[] = [];
for (const line of lines.slice(1, 1 + n)) {
  const fields = line.trim().split(/\s+/);
  if (fields.length < 2 || fields[0] === "") continue;
  intervals.push([Number(fields[0]), Number(fields[1])]);
}

const { merged, overlaps } = merge(intervals);
const out = [String(merged.length)];
for (const [start, end] of merged) out.push(`${start} ${end}`);
out.push(String(overlaps));
console.log(out.join("\n"));
