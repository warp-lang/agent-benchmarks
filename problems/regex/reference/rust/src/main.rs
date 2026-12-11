use std::io::{self, Read};

const ALPHABET: usize = 128;
const LINE_FEED: usize = b'\n' as usize;
const NONE: usize = usize::MAX;

enum Op {
    Char(Box<[bool; ALPHABET]>),
    Split,
    Jump,
    Begin,
    End,
    Match,
}

struct Instruction {
    op: Op,
    x: usize,
    y: usize,
}

struct Program {
    instructions: Vec<Instruction>,
}

impl Program {
    fn emit(&mut self, op: Op, x: usize, y: usize) -> usize {
        self.instructions.push(Instruction { op, x, y });
        self.instructions.len() - 1
    }

    fn link(&mut self, pc: usize, slot: usize, target: usize) {
        if slot == 0 {
            self.instructions[pc].x = target;
        } else {
            self.instructions[pc].y = target;
        }
    }
}

struct Fragment {
    start: usize,
    outs: Vec<(usize, usize)>,
}

fn full() -> [bool; ALPHABET] {
    [true; ALPHABET]
}

fn single(char: u8) -> [bool; ALPHABET] {
    let mut table = [false; ALPHABET];
    table[char as usize] = true;
    table
}

struct Parser<'a> {
    pattern: &'a [u8],
    at: usize,
    program: &'a mut Program,
}

impl<'a> Parser<'a> {
    fn peek(&self, offset: usize) -> u8 {
        *self.pattern.get(self.at + offset).unwrap_or(&0)
    }

    fn take(&mut self) -> u8 {
        let char = self.pattern[self.at];
        self.at += 1;
        char
    }

    fn alternative(&mut self) -> Fragment {
        let mut first = self.concatenation();
        while self.peek(0) == b'|' {
            self.take();
            let second = self.concatenation();
            let pc = self.program.emit(Op::Split, first.start, second.start);
            first.outs.extend(second.outs);
            first.start = pc;
        }
        first
    }

    fn concatenation(&mut self) -> Fragment {
        let mut result: Option<Fragment> = None;
        loop {
            let char = self.peek(0);
            if char == 0 || char == b'|' || char == b')' {
                break;
            }
            let atom = self.repetition();
            result = Some(match result {
                None => atom,
                Some(previous) => {
                    for (pc, slot) in previous.outs {
                        self.program.link(pc, slot, atom.start);
                    }
                    Fragment { start: previous.start, outs: atom.outs }
                }
            });
        }
        match result {
            Some(fragment) => fragment,
            None => {
                let pc = self.program.emit(Op::Jump, NONE, NONE);
                Fragment { start: pc, outs: vec![(pc, 0)] }
            }
        }
    }

    fn repetition(&mut self) -> Fragment {
        let mut result = self.atom();
        loop {
            let char = self.peek(0);
            if char != b'*' && char != b'+' && char != b'?' {
                break;
            }
            self.take();
            result = match char {
                b'*' => self.star(result),
                b'+' => self.plus(result),
                _ => self.optional(result),
            };
        }
        result
    }

    fn atom(&mut self) -> Fragment {
        match self.peek(0) {
            b'(' => {
                self.take();
                let inner = self.alternative();
                self.take();
                inner
            }
            b'.' => {
                self.take();
                let mut table = full();
                table[LINE_FEED] = false;
                let pc = self.program.emit(Op::Char(Box::new(table)), NONE, NONE);
                Fragment { start: pc, outs: vec![(pc, 0)] }
            }
            b'[' => self.character_class(),
            b'^' => {
                self.take();
                let pc = self.program.emit(Op::Begin, NONE, NONE);
                Fragment { start: pc, outs: vec![(pc, 0)] }
            }
            b'$' => {
                self.take();
                let pc = self.program.emit(Op::End, NONE, NONE);
                Fragment { start: pc, outs: vec![(pc, 0)] }
            }
            b'\\' => {
                self.take();
                let escaped = self.take();
                self.literal(escaped)
            }
            _ => {
                let char = self.take();
                self.literal(char)
            }
        }
    }

    fn literal(&mut self, char: u8) -> Fragment {
        let pc = self.program.emit(Op::Char(Box::new(single(char))), NONE, NONE);
        Fragment { start: pc, outs: vec![(pc, 0)] }
    }

    fn character_class(&mut self) -> Fragment {
        self.take();
        let negated = self.peek(0) == b'^';
        if negated {
            self.take();
        }
        let mut table = [false; ALPHABET];
        while self.peek(0) != b']' {
            let low = self.class_character();
            if self.peek(0) == b'-' {
                let high = self.peek(1);
                if high != 0 && high != b']' {
                    self.take();
                    let high = self.class_character();
                    for code in low..=high {
                        table[code as usize] = true;
                    }
                    continue;
                }
            }
            table[low as usize] = true;
        }
        self.take();
        if negated {
            for code in 0..ALPHABET {
                table[code] = !table[code];
            }
        }
        let pc = self.program.emit(Op::Char(Box::new(table)), NONE, NONE);
        Fragment { start: pc, outs: vec![(pc, 0)] }
    }

    fn class_character(&mut self) -> u8 {
        if self.peek(0) == b'\\' {
            self.take();
        }
        self.take()
    }

    fn star(&mut self, inner: Fragment) -> Fragment {
        let pc = self.program.emit(Op::Split, inner.start, NONE);
        for (out, slot) in inner.outs {
            self.program.link(out, slot, pc);
        }
        Fragment { start: pc, outs: vec![(pc, 1)] }
    }

    fn plus(&mut self, inner: Fragment) -> Fragment {
        let pc = self.program.emit(Op::Split, inner.start, NONE);
        for (out, slot) in inner.outs {
            self.program.link(out, slot, pc);
        }
        Fragment { start: inner.start, outs: vec![(pc, 1)] }
    }

    fn optional(&mut self, inner: Fragment) -> Fragment {
        let pc = self.program.emit(Op::Split, inner.start, NONE);
        let mut outs = inner.outs;
        outs.push((pc, 1));
        Fragment { start: pc, outs }
    }
}

fn compile(pattern: &[u8]) -> (Program, usize, usize) {
    let mut program = Program { instructions: Vec::new() };
    let entry = program.emit(Op::Split, 1, NONE);
    program.emit(Op::Char(Box::new(full())), 0, NONE);
    let root = {
        let mut parser = Parser { pattern, at: 0, program: &mut program };
        parser.alternative()
    };
    program.link(entry, 1, root.start);
    let accept = program.emit(Op::Match, NONE, NONE);
    for (pc, slot) in root.outs {
        program.link(pc, slot, accept);
    }
    (program, entry, accept)
}

fn closure(program: &Program, seeds: &[usize], position: usize, length: usize) -> Vec<usize> {
    let mut seen = vec![false; program.instructions.len()];
    let mut stack: Vec<usize> = seeds.to_vec();
    let mut alive = Vec::new();
    while let Some(pc) = stack.pop() {
        if seen[pc] {
            continue;
        }
        seen[pc] = true;
        let instruction = &program.instructions[pc];
        match instruction.op {
            Op::Split => {
                stack.push(instruction.x);
                stack.push(instruction.y);
            }
            Op::Jump => stack.push(instruction.x),
            Op::Begin => {
                if position == 0 {
                    stack.push(instruction.x);
                }
            }
            Op::End => {
                if position == length {
                    stack.push(instruction.x);
                }
            }
            _ => alive.push(pc),
        }
    }
    alive
}

fn matches(pattern: &str, subject: &str) -> String {
    let (program, entry, accept) = compile(pattern.as_bytes());
    let text = subject.as_bytes();
    let length = text.len();
    let mut alive = closure(&program, &[entry], 0, length);
    let mut position = 0;
    loop {
        if alive.contains(&accept) {
            return "match".to_string();
        }
        if position == length {
            break;
        }
        let char = text[position];
        let mut seeds = Vec::new();
        for &pc in &alive {
            let instruction = &program.instructions[pc];
            if let Op::Char(ref table) = instruction.op {
                if table[char as usize] {
                    seeds.push(instruction.x);
                }
            }
        }
        alive = closure(&program, &seeds, position + 1, length);
        position += 1;
    }
    "no match".to_string()
}

fn main() {
    let mut text = String::new();
    io::stdin().read_to_string(&mut text).expect("read stdin");
    match text.find('\n') {
        None => println!("{}", matches(&text, "")),
        Some(cut) => {
            let rest = &text[cut + 1..];
            let subject = rest.strip_suffix('\n').unwrap_or(rest);
            println!("{}", matches(&text[..cut], subject));
        }
    }
}
