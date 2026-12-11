import { readFileSync } from "node:fs";

function fromHex(text: string): Uint8Array {
  const data = new Uint8Array(text.length >> 1);
  for (let k = 0; k < data.length; k += 1) {
    data[k] = parseInt(text.slice(2 * k, 2 * k + 2), 16);
  }
  return data;
}

function toHex(data: Uint8Array): string {
  let out = "";
  for (const byte of data) out += byte.toString(16).padStart(2, "0");
  return out;
}

function main(): void {
  const input = readFileSync(0, "utf8");
  if (input.length === 0) return;
  const lines = input.split("\n");
  if (lines.length > 0 && lines[lines.length - 1] === "") lines.pop();
  if (lines.length === 0) return;

  const mode = lines[0].trim();
  const text = lines.length > 1 ? lines[1].trim() : "";
  const data = fromHex(text);
  if (mode === "encode") console.log(toHex(encode(data)));
  else console.log(decode(data));
}

/** Returns the frame: the varint length, the payload, and four checksum bytes. */
function encode(payload: Uint8Array): Uint8Array {
  void payload;
  return new TextEncoder().encode("none");
}

/** Returns the answer line for the frame. */
function decode(frame: Uint8Array): string {
  void frame;
  return "none";
}

main();
