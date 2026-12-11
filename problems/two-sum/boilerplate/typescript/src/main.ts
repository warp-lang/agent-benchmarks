import { readFileSync } from "node:fs";

/** Returns the indices of the two values that add up to target. */
function twoSum(values: number[], target: number): [number, number] {
  throw new Error("twoSum is not implemented");
}

const lines = readFileSync(0, "utf8").split("\n");
const n = Number((lines[0] ?? "").trim());
const values = (lines[1] ?? "").trim().split(/\s+/).slice(0, n).map(Number);
const target = Number((lines[2] ?? "").trim());

const [i, j] = twoSum(values, target);
console.log(`${i} ${j}`);
