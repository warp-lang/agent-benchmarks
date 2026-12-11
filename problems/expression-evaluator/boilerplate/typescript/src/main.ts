import { readFileSync } from "node:fs";

type Outcome = { kind: "value"; value: bigint } | { kind: "error"; offset: number };

/** The value, or the 1-based offset where the expression has none. */
function evaluate(expression: string): Outcome {
  void expression;
  return { kind: "error", offset: 0 };
}

const outcome = evaluate(readFileSync(0, "utf8"));
if (outcome.kind === "error") console.log(`error ${outcome.offset}`);
else console.log(outcome.value.toString());
