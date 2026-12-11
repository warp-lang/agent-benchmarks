import { readFileSync } from "node:fs";

const MAX_DEPTH = 64;

class Malformed {
  index: number;
  constructor(index: number) {
    this.index = index;
  }
}

function position(chars: string[], index: number): [number, number] {
  let line = 1;
  let start = 0;
  for (let i = 0; i < index; i++) {
    if (chars[i] === "\n") {
      line++;
      start = i + 1;
    }
  }
  return [line, index - start + 1];
}

function codePoints(text: string): string[] {
  return Array.from(text);
}

function compareCodePoints(a: string, b: string): number {
  const left = codePoints(a);
  const right = codePoints(b);
  const shared = Math.min(left.length, right.length);
  for (let i = 0; i < shared; i++) {
    const difference = (left[i].codePointAt(0) ?? 0) - (right[i].codePointAt(0) ?? 0);
    if (difference !== 0) {
      return difference;
    }
  }
  return left.length - right.length;
}

class Parser {
  pos = 0;
  chars: string[];

  constructor(chars: string[]) {
    this.chars = chars;
  }

  peek(): string | null {
    return this.pos < this.chars.length ? this.chars[this.pos] : null;
  }

  fail(): never {
    throw new Malformed(this.pos);
  }

  failAt(index: number): never {
    throw new Malformed(index);
  }

  skip(): void {
    while (this.pos < this.chars.length) {
      const ch = this.chars[this.pos];
      if (ch !== " " && ch !== "\t" && ch !== "\n" && ch !== "\r") {
        return;
      }
      this.pos++;
    }
  }

  document(): string {
    this.skip();
    const value = this.value(0);
    this.skip();
    if (this.pos !== this.chars.length) {
      this.fail();
    }
    return value;
  }

  value(depth: number): string {
    const ch = this.peek();
    if (ch === "{") {
      return this.object(depth + 1);
    }
    if (ch === "[") {
      return this.array(depth + 1);
    }
    if (ch === '"') {
      return quote(this.string());
    }
    if (ch === "t") {
      this.literal("true");
      return "true";
    }
    if (ch === "f") {
      this.literal("false");
      return "false";
    }
    if (ch === "n") {
      this.literal("null");
      return "null";
    }
    if (ch === "-" || (ch !== null && ch >= "0" && ch <= "9")) {
      return this.number();
    }
    return this.fail();
  }

  literal(word: string): void {
    for (const expected of word) {
      if (this.peek() !== expected) {
        this.fail();
      }
      this.pos++;
    }
  }

  digits(): boolean {
    const first = this.pos;
    while (this.peek() !== null && (this.peek() as string) >= "0" && (this.peek() as string) <= "9") {
      this.pos++;
    }
    return this.pos > first;
  }

  number(): string {
    const start = this.pos;
    if (this.peek() === "-") {
      this.pos++;
    }
    const ch = this.peek();
    if (ch === "0") {
      this.pos++;
    } else if (ch !== null && ch >= "1" && ch <= "9") {
      this.pos++;
      while (this.peek() !== null && (this.peek() as string) >= "0" && (this.peek() as string) <= "9") {
        this.pos++;
      }
    } else {
      this.fail();
    }
    if (this.peek() === ".") {
      this.pos++;
      if (!this.digits()) {
        this.fail();
      }
    }
    if (this.peek() === "e" || this.peek() === "E") {
      this.pos++;
      if (this.peek() === "+" || this.peek() === "-") {
        this.pos++;
      }
      if (!this.digits()) {
        this.fail();
      }
    }
    return this.chars.slice(start, this.pos).join("");
  }

  string(): string {
    this.pos++;
    const out: string[] = [];
    while (true) {
      const ch = this.peek();
      if (ch === null) {
        this.fail();
      }
      if (ch === '"') {
        this.pos++;
        return out.join("");
      }
      if (ch === "\\") {
        const escape = this.pos;
        this.pos++;
        const next = this.peek();
        if (next === null) {
          this.fail();
        }
        switch (next) {
          case '"':
          case "\\":
          case "/":
            out.push(next);
            this.pos++;
            break;
          case "b":
            out.push("\b");
            this.pos++;
            break;
          case "f":
            out.push("\f");
            this.pos++;
            break;
          case "n":
            out.push("\n");
            this.pos++;
            break;
          case "r":
            out.push("\r");
            this.pos++;
            break;
          case "t":
            out.push("\t");
            this.pos++;
            break;
          case "u":
            out.push(this.unicodeEscape(escape));
            break;
          default:
            this.fail();
        }
        continue;
      }
      if ((ch as string).codePointAt(0)! < 0x20) {
        this.fail();
      }
      out.push(ch as string);
      this.pos++;
    }
  }

  hexUnit(): number {
    this.pos++;
    let value = 0;
    for (let i = 0; i < 4; i++) {
      const ch = this.peek();
      if (ch === null || !/[0-9a-fA-F]/.test(ch)) {
        this.fail();
      }
      value = value * 16 + parseInt(ch as string, 16);
      this.pos++;
    }
    return value;
  }

  unicodeEscape(escape: number): string {
    const value = this.hexUnit();
    if (value >= 0xd800 && value <= 0xdbff) {
      if (this.peek() === "\\" && this.chars[this.pos + 1] === "u") {
        this.pos++;
        const low = this.hexUnit();
        if (low >= 0xdc00 && low <= 0xdfff) {
          const combined = 0x10000 + ((value - 0xd800) << 10) + (low - 0xdc00);
          return String.fromCodePoint(combined);
        }
      }
      this.failAt(escape);
    }
    if (value >= 0xdc00 && value <= 0xdfff) {
      this.failAt(escape);
    }
    return String.fromCodePoint(value);
  }

  object(depth: number): string {
    if (depth > MAX_DEPTH) {
      this.fail();
    }
    this.pos++;
    const members: [string, string][] = [];
    const seen = new Set<string>();
    this.skip();
    if (this.peek() === "}") {
      this.pos++;
      return "{}";
    }
    while (true) {
      this.skip();
      if (this.peek() !== '"') {
        this.fail();
      }
      const keyStart = this.pos;
      const key = this.string();
      if (seen.has(key)) {
        this.failAt(keyStart);
      }
      seen.add(key);
      this.skip();
      if (this.peek() !== ":") {
        this.fail();
      }
      this.pos++;
      this.skip();
      members.push([key, this.value(depth)]);
      this.skip();
      const ch = this.peek();
      if (ch === ",") {
        this.pos++;
        continue;
      }
      if (ch === "}") {
        this.pos++;
        break;
      }
      this.fail();
    }
    members.sort((a, b) => compareCodePoints(a[0], b[0]));
    return "{" + members.map(([key, value]) => quote(key) + ":" + value).join(",") + "}";
  }

  array(depth: number): string {
    if (depth > MAX_DEPTH) {
      this.fail();
    }
    this.pos++;
    const items: string[] = [];
    this.skip();
    if (this.peek() === "]") {
      this.pos++;
      return "[]";
    }
    while (true) {
      this.skip();
      items.push(this.value(depth));
      this.skip();
      const ch = this.peek();
      if (ch === ",") {
        this.pos++;
        continue;
      }
      if (ch === "]") {
        this.pos++;
        break;
      }
      this.fail();
    }
    return "[" + items.join(",") + "]";
  }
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

const text = readFileSync(0, "utf8");
const parser = new Parser(codePoints(text));
let output: string;
try {
  output = parser.document();
} catch (error) {
  if (!(error instanceof Malformed)) {
    throw error;
  }
  const [line, column] = position(parser.chars, error.index);
  output = `error ${line} ${column}`;
}
process.stdout.write(output + "\n");
