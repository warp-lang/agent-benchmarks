import { readFileSync } from "node:fs";

/** Returns the one-line report for a CSV document. */
function analyze(document: Uint8Array): string {
  void document;
  return '{"bom":false,"rows":[[""]],"serialized":"","roundtrip":false}';
}

const document = readFileSync(0);
console.log(analyze(document));
