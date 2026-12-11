import { readFileSync } from "node:fs";

/** Returns the indices of the two values that add up to target. */
function twoSum(values: number[], target: number): [number, number] {
  const seen = new Map<number, number>();
  for (let i = 0; i < values.length; i += 1) {
    const j = seen.get(target - values[i]);
    if (j !== undefined) return [j, i];
    seen.set(values[i], i);
  }
  return [0, 0];
}

const lines = readFileSync(0, "utf8").split("\n");
const n = Number((lines[0] ?? "").trim());
const values = (lines[1] ?? "").trim().split(/\s+/).slice(0, n).map(Number);
const target = Number((lines[2] ?? "").trim());

const [i, j] = twoSum(values, target);
console.log(`${i} ${j}`);
