import { readFileSync } from "node:fs";

const ALPHABET = 128;
const LINE_FEED = 10;

const CHAR = 0;
const SPLIT = 1;
const JUMP = 2;
const BEGIN = 3;
const END = 4;
const MATCH = 5;

type Instruction = { op: number; x: number; y: number; table: boolean[] | null };
type Fragment = { start: number; outs: [number, number][] };

class Program {
  instructions: Instruction[] = [];

  emit(op: number, x: number, y: number, table: boolean[] | null = null): number {
    this.instructions.push({ op, x, y, table });
    return this.instructions.length - 1;
  }

  link(pc: number, slot: number, target: number): void {
    if (slot === 0) this.instructions[pc].x = target;
    else this.instructions[pc].y = target;
  }
}

function full(): boolean[] {
  return new Array<boolean>(ALPHABET).fill(true);
}

function single(code: number): boolean[] {
  const table = new Array<boolean>(ALPHABET).fill(false);
  table[code] = true;
  return table;
}

class Parser {
  private pattern: string;
  private at = 0;
  private program: Program;

  constructor(pattern: string, program: Program) {
    this.pattern = pattern;
    this.program = program;
  }

  private peek(offset = 0): string {
    const index = this.at + offset;
    return index < this.pattern.length ? this.pattern[index] : "";
  }

  private take(): string {
    const char = this.pattern[this.at];
    this.at += 1;
    return char;
  }

  alternative(): Fragment {
    let first = this.concatenation();
    while (this.peek() === "|") {
      this.take();
      const second = this.concatenation();
      const pc = this.program.emit(SPLIT, first.start, second.start);
      first = { start: pc, outs: [...first.outs, ...second.outs] };
    }
    return first;
  }

  private concatenation(): Fragment {
    let result: Fragment | null = null;
    for (;;) {
      const char = this.peek();
      if (char === "" || char === "|" || char === ")") break;
      const atom = this.repetition();
      if (result === null) {
        result = atom;
        continue;
      }
      for (const [pc, slot] of result.outs) this.program.link(pc, slot, atom.start);
      result = { start: result.start, outs: atom.outs };
    }
    if (result === null) {
      const pc = this.program.emit(JUMP, -1, -1);
      return { start: pc, outs: [[pc, 0]] };
    }
    return result;
  }

  private repetition(): Fragment {
    let result = this.atom();
    for (;;) {
      const char = this.peek();
      if (char !== "*" && char !== "+" && char !== "?") break;
      this.take();
      if (char === "*") result = this.star(result);
      else if (char === "+") result = this.plus(result);
      else result = this.optional(result);
    }
    return result;
  }

  private atom(): Fragment {
    const char = this.peek();
    if (char === "(") {
      this.take();
      const inner = this.alternative();
      this.take();
      return inner;
    }
    if (char === ".") {
      this.take();
      const table = full();
      table[LINE_FEED] = false;
      const pc = this.program.emit(CHAR, -1, -1, table);
      return { start: pc, outs: [[pc, 0]] };
    }
    if (char === "[") return this.characterClass();
    if (char === "^") {
      this.take();
      const pc = this.program.emit(BEGIN, -1, -1);
      return { start: pc, outs: [[pc, 0]] };
    }
    if (char === "$") {
      this.take();
      const pc = this.program.emit(END, -1, -1);
      return { start: pc, outs: [[pc, 0]] };
    }
    if (char === "\\") {
      this.take();
      return this.literal(this.take());
    }
    return this.literal(this.take());
  }

  private literal(char: string): Fragment {
    const pc = this.program.emit(CHAR, -1, -1, single(char.charCodeAt(0)));
    return { start: pc, outs: [[pc, 0]] };
  }

  private characterClass(): Fragment {
    this.take();
    const negated = this.peek() === "^";
    if (negated) this.take();
    const table = new Array<boolean>(ALPHABET).fill(false);
    while (this.peek() !== "]") {
      const low = this.classCharacter();
      if (this.peek() === "-" && this.peek(1) !== "" && this.peek(1) !== "]") {
        this.take();
        const high = this.classCharacter();
        for (let code = low; code <= high; code += 1) table[code] = true;
        continue;
      }
      table[low] = true;
    }
    this.take();
    if (negated) {
      for (let code = 0; code < ALPHABET; code += 1) table[code] = !table[code];
    }
    const pc = this.program.emit(CHAR, -1, -1, table);
    return { start: pc, outs: [[pc, 0]] };
  }

  private classCharacter(): number {
    if (this.peek() === "\\") this.take();
    return this.take().charCodeAt(0);
  }

  private star(inner: Fragment): Fragment {
    const pc = this.program.emit(SPLIT, inner.start, -1);
    for (const [out, slot] of inner.outs) this.program.link(out, slot, pc);
    return { start: pc, outs: [[pc, 1]] };
  }

  private plus(inner: Fragment): Fragment {
    const pc = this.program.emit(SPLIT, inner.start, -1);
    for (const [out, slot] of inner.outs) this.program.link(out, slot, pc);
    return { start: inner.start, outs: [[pc, 1]] };
  }

  private optional(inner: Fragment): Fragment {
    const pc = this.program.emit(SPLIT, inner.start, -1);
    return { start: pc, outs: [...inner.outs, [pc, 1]] };
  }
}

function compile(pattern: string): { program: Program; entry: number; accept: number } {
  const program = new Program();
  const entry = program.emit(SPLIT, 1, -1);
  program.emit(CHAR, 0, -1, full());
  const root = new Parser(pattern, program).alternative();
  program.link(entry, 1, root.start);
  const accept = program.emit(MATCH, -1, -1);
  for (const [pc, slot] of root.outs) program.link(pc, slot, accept);
  return { program, entry, accept };
}

function closure(program: Program, seeds: number[], position: number, length: number): number[] {
  const seen = new Array<boolean>(program.instructions.length).fill(false);
  const stack = [...seeds];
  const alive: number[] = [];
  while (stack.length > 0) {
    const pc = stack.pop() as number;
    if (seen[pc]) continue;
    seen[pc] = true;
    const instruction = program.instructions[pc];
    switch (instruction.op) {
      case SPLIT:
        stack.push(instruction.x, instruction.y);
        break;
      case JUMP:
        stack.push(instruction.x);
        break;
      case BEGIN:
        if (position === 0) stack.push(instruction.x);
        break;
      case END:
        if (position === length) stack.push(instruction.x);
        break;
      default:
        alive.push(pc);
    }
  }
  return alive;
}

/**
 * Returns "match" or "no match".
 */
function matches(pattern: string, subject: string): string {
  const { program, entry, accept } = compile(pattern);
  const length = subject.length;
  let alive = closure(program, [entry], 0, length);
  for (let position = 0; ; position += 1) {
    if (alive.includes(accept)) return "match";
    if (position === length) break;
    const code = subject.charCodeAt(position);
    const seeds: number[] = [];
    for (const pc of alive) {
      const instruction = program.instructions[pc];
      if (instruction.op === CHAR && (instruction.table as boolean[])[code]) seeds.push(instruction.x);
    }
    alive = closure(program, seeds, position + 1, length);
  }
  return "no match";
}

const input = readFileSync(0, "utf8");
const cut = input.indexOf("\n");
if (cut < 0) {
  console.log(matches(input, ""));
} else {
  const rest = input.slice(cut + 1);
  console.log(matches(input.slice(0, cut), rest.endsWith("\n") ? rest.slice(0, -1) : rest));
}
