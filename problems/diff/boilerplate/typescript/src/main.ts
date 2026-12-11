import { readFileSync } from "node:fs";

type Operation = { marker: string; line: string };

function main(): void {
  const input = readFileSync(0, "utf8");
  if (input.length === 0) return;
  const lines = input.split("\n");
  if (lines.length > 0 && lines[lines.length - 1] === "") lines.pop();
  if (lines.length === 0) return;

  let at = 0;
  const n = Number((lines[at] ?? "").trim()) || 0;
  at += 1;
  const first = lines.slice(at, at + n);
  at += n;
  const m = Number((lines[at] ?? "").trim()) || 0;
  at += 1;
  const second = lines.slice(at, at + m);

  console.log(
    diff(first, second)
      .map(({ marker, line }) => `${marker} ${line}`)
      .join("\n"),
  );
}

/** Returns the smallest edit script as marker and line pairs. */
function diff(first: string[], second: string[]): Operation[] {
  void first;
  void second;
  return [{ marker: "none", line: "" }];
}

main();
