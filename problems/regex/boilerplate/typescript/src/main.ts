import { readFileSync } from "node:fs";

/**
 * Returns "match" or "no match".
 */
function matches(pattern: string, subject: string): string {
  void pattern;
  void subject;
  return "none";
}

const input = readFileSync(0, "utf8");
const cut = input.indexOf("\n");
if (cut < 0) {
  console.log(matches(input, ""));
} else {
  const rest = input.slice(cut + 1);
  console.log(matches(input.slice(0, cut), rest.endsWith("\n") ? rest.slice(0, -1) : rest));
}
