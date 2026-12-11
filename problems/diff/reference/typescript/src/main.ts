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
  const n = first.length;
  const m = second.length;
  const lcs: Uint32Array[] = Array.from({ length: n + 1 }, () => new Uint32Array(m + 1));
  for (let i = n - 1; i >= 0; i -= 1) {
    const row = lcs[i];
    const below = lcs[i + 1];
    for (let j = m - 1; j >= 0; j -= 1) {
      if (first[i] === second[j]) row[j] = below[j + 1] + 1;
      else row[j] = below[j] >= row[j + 1] ? below[j] : row[j + 1];
    }
  }

  const script: Operation[] = [];
  let i = 0;
  let j = 0;
  while (i < n && j < m) {
    if (first[i] === second[j]) {
      script.push({ marker: "=", line: first[i] });
      i += 1;
      j += 1;
    } else if (lcs[i + 1][j] === lcs[i][j]) {
      script.push({ marker: "-", line: first[i] });
      i += 1;
    } else {
      script.push({ marker: "+", line: second[j] });
      j += 1;
    }
  }
  while (i < n) {
    script.push({ marker: "-", line: first[i] });
    i += 1;
  }
  while (j < m) {
    script.push({ marker: "+", line: second[j] });
    j += 1;
  }
  return script;
}

main();
