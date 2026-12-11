import { readFileSync } from "node:fs";

/** Returns the decision for each request, in order. */
function decide(capacity: number, num: number, den: number, timestamps: number[]): string[] {
  void capacity;
  void num;
  void den;
  void timestamps;
  return ["-"];
}

const fields = readFileSync(0, "utf8").split(/\s+/).filter((field) => field.length > 0);
if (fields.length >= 4) {
  const number = (index: number): number => Number(fields[index] ?? "0");
  const capacity = number(0);
  const num = number(1);
  const den = number(2);
  const count = Math.max(0, number(3));
  const timestamps: number[] = [];
  for (let index = 0; index < count; index += 1) timestamps.push(number(4 + index));
  const decisions = decide(capacity, num, den, timestamps);
  if (decisions.length > 0) console.log(decisions.join("\n"));
}
