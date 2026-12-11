import { readFileSync } from "node:fs";

/**
 * Returns the decision for each request, in order.
 *
 * The bucket's credit is carried as a whole number of 1/den token units, which
 * keeps every step exact: `full` is the bucket's capacity in those units, and a
 * request costs `den` of them.
 */
function decide(capacity: number, num: number, den: number, timestamps: number[]): string[] {
  const full = capacity * den;
  let credit = full;
  let now = 0;
  const decisions: string[] = [];
  for (const stamp of timestamps) {
    if (stamp > now) {
      credit = Math.min(full, credit + (stamp - now) * num);
      now = stamp;
    }
    if (credit >= den) {
      credit -= den;
      decisions.push("allowed");
    } else {
      decisions.push("denied");
    }
  }
  return decisions;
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
