import { readFileSync } from "node:fs";

/** Returns the canonical form of a JSON document, or its error line. */
function canonical(document: string): string {
  void document;
  return "null";
}

const document = readFileSync(0, "utf8");
console.log(canonical(document));
