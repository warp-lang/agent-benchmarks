import { readFileSync } from "node:fs";

type Interval = [number, number];

/**
 * Returns the merged union in increasing order of start, and the overlap count.
 */
function merge(intervals: Interval[]): { merged: Interval[]; overlaps: number } {
  const sorted = intervals
    .filter(([start, end]) => start < end)
    .sort((a, b) => a[0] - b[0] || a[1] - b[1]);

  const merged: Interval[] = [];
  for (const [start, end] of sorted) {
    const last = merged[merged.length - 1];
    if (last !== undefined && start <= last[1]) {
      if (end > last[1]) last[1] = end;
      continue;
    }
    merged.push([start, end]);
  }

  let overlaps = 0;
  for (let i = 0; i < intervals.length; i += 1) {
    for (let j = i + 1; j < intervals.length; j += 1) {
      const left = Math.max(intervals[i][0], intervals[j][0]);
      const right = Math.min(intervals[i][1], intervals[j][1]);
      if (left < right) overlaps += 1;
    }
  }
  return { merged, overlaps };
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
