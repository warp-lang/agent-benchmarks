import { readFileSync } from "node:fs";

type Kind = "number" | "end" | "**" | "(" | ")" | "+" | "-" | "*" | "/" | "%";

type Operator = "+" | "-" | "*" | "/" | "%" | "**";

type Outcome = { kind: "value"; value: bigint } | { kind: "error"; offset: number };

type Node =
  | { kind: "number"; value: bigint }
  | { kind: "neg"; operand: Node }
  | { kind: "binary"; operator: Operator; offset: number; left: Node; right: Node };

class Failure extends Error {
  offset: number;

  constructor(offset: number) {
    super("no value");
    this.offset = offset;
  }
}

/**
 * Scans the input on demand and builds the expression. The input's shape is
 * judged before its arithmetic, so nothing is computed here: `1 2 $` reports
 * the `2`, and `10%0 %(*1)` reports the `*`.
 */
class Parser {
  text: string;
  position: number;
  kind: Kind;
  value: bigint;
  offset: number;

  constructor(text: string) {
    this.text = text;
    this.position = 0;
    this.kind = "end";
    this.value = 0n;
    this.offset = text.length + 1;
    this.advance();
  }

  /** Reads the next token, skipping whitespace before it. */
  advance(): void {
    const text = this.text;
    while (this.position < text.length && " \t\r\n".includes(text[this.position])) this.position += 1;
    if (this.position === text.length) {
      this.kind = "end";
      this.value = 0n;
      this.offset = text.length + 1;
      return;
    }
    const character = text[this.position];
    if (character >= "0" && character <= "9") {
      const start = this.position;
      while (this.position < text.length && text[this.position] >= "0" && text[this.position] <= "9") {
        this.position += 1;
      }
      this.kind = "number";
      this.value = BigInt(text.slice(start, this.position));
      this.offset = start + 1;
      return;
    }
    if (character === "*" && text.startsWith("**", this.position)) {
      this.kind = "**";
      this.offset = this.position + 1;
      this.position += 2;
      return;
    }
    if ("()+-*/%".includes(character)) {
      this.kind = character as Kind;
      this.offset = this.position + 1;
      this.position += 1;
      return;
    }
    throw new Failure(this.position + 1);
  }

  kindIs(kind: Kind): boolean {
    return this.kind === kind;
  }

  expression(): Node {
    let node = this.term();
    while (this.kind === "+" || this.kind === "-") {
      const offset = this.offset;
      const operator = this.kind as Operator;
      this.advance();
      node = { kind: "binary", operator, offset, left: node, right: this.term() };
    }
    return node;
  }

  term(): Node {
    let node = this.unary();
    for (;;) {
      const kind = this.kind;
      if (kind !== "*" && kind !== "/" && kind !== "%") break;
      const offset = this.offset;
      this.advance();
      node = { kind: "binary", operator: kind as Operator, offset, left: node, right: this.unary() };
    }
    return node;
  }

  unary(): Node {
    if (this.kind === "-") {
      this.advance();
      return { kind: "neg", operand: this.unary() };
    }
    return this.power();
  }

  power(): Node {
    const base = this.primary();
    if (this.kind !== "**") return base;
    const offset = this.offset;
    this.advance();
    return { kind: "binary", operator: "**", offset, left: base, right: this.unary() };
  }

  primary(): Node {
    if (this.kind === "number") {
      const value = this.value;
      this.advance();
      return { kind: "number", value };
    }
    if (this.kind === "(") {
      this.advance();
      const inner = this.expression();
      if (!this.kindIs(")")) throw new Failure(this.offset);
      this.advance();
      return inner;
    }
    throw new Failure(this.offset);
  }
}

/** Integer division that truncates towards zero. */
function truncate(numerator: bigint, denominator: bigint): bigint {
  const top = numerator < 0n ? -numerator : numerator;
  const bottom = denominator < 0n ? -denominator : denominator;
  const quotient = top / bottom;
  return numerator < 0n !== denominator < 0n ? -quotient : quotient;
}

/** The node's value, left operand before right operand. */
function evaluateNode(node: Node): bigint {
  if (node.kind === "number") return node.value;
  if (node.kind === "neg") return -evaluateNode(node.operand);
  const left = evaluateNode(node.left);
  const right = evaluateNode(node.right);
  if (node.operator === "**") {
    if (right < 0n) throw new Failure(node.offset);
    return left ** right;
  }
  if (node.operator === "/" || node.operator === "%") {
    if (right === 0n) throw new Failure(node.offset);
    const quotient = truncate(left, right);
    return node.operator === "/" ? quotient : left - quotient * right;
  }
  if (node.operator === "+") return left + right;
  if (node.operator === "-") return left - right;
  return left * right;
}

/** The value, or the 1-based offset where the expression has none. */
function evaluate(expression: string): Outcome {
  try {
    const parser = new Parser(expression);
    const node = parser.expression();
    if (parser.kind !== "end") throw new Failure(parser.offset);
    return { kind: "value", value: evaluateNode(node) };
  } catch (error) {
    if (error instanceof Failure) return { kind: "error", offset: error.offset };
    throw error;
  }
}

const outcome = evaluate(readFileSync(0, "utf8"));
if (outcome.kind === "error") console.log(`error ${outcome.offset}`);
else console.log(outcome.value.toString());
