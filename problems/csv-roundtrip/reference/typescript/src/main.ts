import { readFileSync } from "node:fs";

const BOM = "\ufeff";

class Malformed {}

function parse(chars: string[]): { present: boolean; rows: string[][] } {
  const present = chars[0] === BOM;
  const text = present ? chars.slice(1) : chars;
  const rows: string[][] = [];
  let pos = 0;
  const size = text.length;
  if (size === 0) {
    return { present, rows };
  }
  let fields: string[] = [];
  while (true) {
    if (pos < size && text[pos] === '"') {
      pos++;
      const collected: string[] = [];
      while (true) {
        if (pos >= size) {
          throw new Malformed();
        }
        const ch = text[pos];
        if (ch === '"') {
          if (pos + 1 < size && text[pos + 1] === '"') {
            collected.push('"');
            pos += 2;
            continue;
          }
          pos++;
          break;
        }
        collected.push(ch);
        pos++;
      }
      if (pos < size && text[pos] !== "," && text[pos] !== "\r" && text[pos] !== "\n") {
        throw new Malformed();
      }
      fields.push(collected.join(""));
    } else {
      const start = pos;
      while (pos < size && text[pos] !== "," && text[pos] !== '"' && text[pos] !== "\r" && text[pos] !== "\n") {
        pos++;
      }
      if (pos < size && text[pos] === '"') {
        throw new Malformed();
      }
      fields.push(text.slice(start, pos).join(""));
    }
    if (pos >= size) {
      rows.push(fields);
      break;
    }
    const ch = text[pos];
    if (ch === ",") {
      pos++;
      continue;
    }
    if (ch === "\r") {
      if (pos + 1 >= size || text[pos + 1] !== "\n") {
        throw new Malformed();
      }
      pos += 2;
    } else if (ch === "\n") {
      pos++;
    } else {
      throw new Malformed();
    }
    rows.push(fields);
    fields = [];
    if (pos >= size) {
      break;
    }
  }
  return { present, rows };
}

function serialize(rows: string[][]): string {
  const records: string[] = [];
  for (const fields of rows) {
    const cells: string[] = [];
    for (const field of fields) {
      if (field.includes('"') || field.includes(",") || field.includes("\r") || field.includes("\n")) {
        cells.push('"' + field.replace(/"/g, '""') + '"');
      } else {
        cells.push(field);
      }
    }
    records.push(cells.join(",") + "\r\n");
  }
  return records.join("");
}

function quote(text: string): string {
  const out = ['"'];
  for (const ch of text) {
    const code = ch.codePointAt(0)!;
    if (ch === '"') {
      out.push('\\"');
    } else if (ch === "\\") {
      out.push("\\\\");
    } else if (ch === "\b") {
      out.push("\\b");
    } else if (ch === "\f") {
      out.push("\\f");
    } else if (ch === "\n") {
      out.push("\\n");
    } else if (ch === "\r") {
      out.push("\\r");
    } else if (ch === "\t") {
      out.push("\\t");
    } else if (code < 0x20) {
      out.push("\\u" + code.toString(16).padStart(4, "0"));
    } else {
      out.push(ch);
    }
  }
  out.push('"');
  return out.join("");
}

const data = readFileSync(0);
const chars = Array.from(data.toString("utf8"));
const { present, rows } = parse(chars);
const canonical = serialize(rows);
const document = (present ? BOM : "") + canonical;
const output =
  '{"bom":' +
  (present ? "true" : "false") +
  ',"rows":[' +
  rows.map((fields) => "[" + fields.map(quote).join(",") + "]").join(",") +
  '],"serialized":' +
  quote(canonical) +
  ',"roundtrip":' +
  (Buffer.from(document, "utf8").equals(data) ? "true" : "false") +
  "}";
process.stdout.write(output + "\n");
