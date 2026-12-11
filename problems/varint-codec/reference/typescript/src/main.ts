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
  const out: number[] = [];
  let value = payload.length;
  for (;;) {
    const group = value & 0x7f;
    value = Math.floor(value / 128);
    if (value !== 0) {
      out.push(group | 0x80);
    } else {
      out.push(group);
      break;
    }
  }
  for (const byte of payload) out.push(byte);
  const check = checksum(payload);
  out.push((check >>> 24) & 0xff, (check >>> 16) & 0xff, (check >>> 8) & 0xff, check & 0xff);
  return Uint8Array.from(out);
}

function checksum(payload: Uint8Array): number {
  let value = 2166136261;
  for (const byte of payload) value = Math.imul(value ^ byte, 16777619) >>> 0;
  return value;
}

/** Returns the answer line for the frame. */
function decode(frame: Uint8Array): string {
  const total = frame.length;
  let value = 0;
  let at = 0;
  for (;;) {
    if (at === total) return `error truncated-varint ${total}`;
    const current = frame[at];
    if (at === 4) {
      const low = current & 0x7f;
      if ((current & 0x80) !== 0 || low > 0x0f || low === 0) return "error overlong-varint 4";
      value += low * 2 ** 28;
      at += 1;
      break;
    }
    value += (current & 0x7f) * 2 ** (7 * at);
    at += 1;
    if ((current & 0x80) === 0) {
      if (current === 0 && at > 1) return `error overlong-varint ${at - 1}`;
      break;
    }
  }

  const length = value;
  if (length > total - at) return `error truncated-payload ${total}`;
  const payload = frame.subarray(at, at + length);
  at += length;
  if (total - at < 4) return `error truncated-checksum ${total}`;
  const check = checksum(payload);
  const expected = [
    (check >>> 24) & 0xff,
    (check >>> 16) & 0xff,
    (check >>> 8) & 0xff,
    check & 0xff,
  ];
  for (let k = 0; k < 4; k += 1) {
    if (frame[at + k] !== expected[k]) return `error checksum-mismatch ${at + k}`;
  }
  at += 4;
  if (at !== total) return `error trailing-bytes ${at}`;
  if (length === 0) return "ok 0";
  return `ok ${length} ${toHex(payload)}`;
}

main();
