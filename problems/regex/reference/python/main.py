"""Regular expression: match one stated pattern against one subject."""

import sys

CHAR, SPLIT, JUMP, BEGIN, END, MATCH = range(6)
ALPHABET = 128
LINEFEED = 10


def full():
    table = bytearray([1]) * ALPHABET
    return table


def single(char):
    table = bytearray(ALPHABET)
    table[ord(char)] = 1
    return table


def every_but(char):
    table = full()
    table[ord(char)] = 0
    return table


class Program:
    def __init__(self):
        self.ops = []
        self.args = []
        self.tables = []

    def emit(self, op, x=-1, y=-1, table=None):
        pc = len(self.ops)
        self.ops.append(op)
        self.args.append([x, y])
        self.tables.append(table)
        return pc

    def link(self, pc, slot, target):
        self.args[pc][slot] = target


class Parser:
    def __init__(self, pattern):
        self.pattern = pattern
        self.at = 0
        self.program = Program()

    def peek(self, offset=0):
        at = self.at + offset
        return self.pattern[at] if at < len(self.pattern) else ""

    def take(self):
        char = self.pattern[self.at]
        self.at += 1
        return char

    def alternative(self):
        fragment = self.concatenation()
        while self.peek() == "|":
            self.take()
            fragment = self.choose(fragment, self.concatenation())
        return fragment

    def concatenation(self):
        fragment = None
        while self.peek() not in ("", "|", ")"):
            atom = self.repetition()
            fragment = atom if fragment is None else self.follow(fragment, atom)
        if fragment is None:
            pc = self.program.emit(JUMP)
            return pc, [(pc, 0)]
        return fragment

    def repetition(self):
        fragment = self.atom()
        while self.peek() in ("*", "+", "?"):
            quantifier = self.take()
            if quantifier == "*":
                fragment = self.star(fragment)
            elif quantifier == "+":
                fragment = self.plus(fragment)
            else:
                fragment = self.optional(fragment)
        return fragment

    def atom(self):
        char = self.peek()
        if char == "(":
            self.take()
            fragment = self.alternative()
            self.take()
            return fragment
        if char == ".":
            self.take()
            pc = self.program.emit(CHAR, table=every_but("\n"))
            return pc, [(pc, 0)]
        if char == "[":
            return self.character_class()
        if char == "^":
            self.take()
            pc = self.program.emit(BEGIN)
            return pc, [(pc, 0)]
        if char == "$":
            self.take()
            pc = self.program.emit(END)
            return pc, [(pc, 0)]
        if char == "\\":
            self.take()
            return self.literal(self.take())
        return self.literal(self.take())

    def literal(self, char):
        pc = self.program.emit(CHAR, table=single(char))
        return pc, [(pc, 0)]

    def character_class(self):
        self.take()
        negated = self.peek() == "^"
        if negated:
            self.take()
        table = bytearray(ALPHABET)
        while self.peek() != "]":
            low = self.class_character()
            if self.peek() == "-" and self.peek(1) not in ("", "]"):
                self.take()
                high = self.class_character()
                for code in range(ord(low), ord(high) + 1):
                    table[code] = 1
            else:
                table[ord(low)] = 1
        self.take()
        if negated:
            table = bytearray(1 - value for value in table)
        pc = self.program.emit(CHAR, table=table)
        return pc, [(pc, 0)]

    def class_character(self):
        if self.peek() == "\\":
            self.take()
        return self.take()

    def follow(self, first, second):
        for pc, slot in first[1]:
            self.program.link(pc, slot, second[0])
        return first[0], second[1]

    def choose(self, first, second):
        pc = self.program.emit(SPLIT, first[0], second[0])
        return pc, first[1] + second[1]

    def star(self, fragment):
        pc = self.program.emit(SPLIT, fragment[0])
        for out, slot in fragment[1]:
            self.program.link(out, slot, pc)
        return pc, [(pc, 1)]

    def plus(self, fragment):
        pc = self.program.emit(SPLIT, fragment[0])
        for out, slot in fragment[1]:
            self.program.link(out, slot, pc)
        return fragment[0], [(pc, 1)]

    def optional(self, fragment):
        pc = self.program.emit(SPLIT, fragment[0])
        return pc, fragment[1] + [(pc, 1)]


def compile_pattern(pattern):
    program = Program()
    parser = Parser(pattern)
    parser.program = program
    entry = program.emit(SPLIT, 1, -1)
    program.emit(CHAR, 0, table=full())
    fragment = parser.alternative()
    program.link(entry, 1, fragment[0])
    accept = program.emit(MATCH)
    for pc, slot in fragment[1]:
        program.link(pc, slot, accept)
    return program, entry, accept


def closure(program, seeds, position, length):
    seen = bytearray(len(program.ops))
    stack = list(seeds)
    alive = []
    while stack:
        pc = stack.pop()
        if seen[pc]:
            continue
        seen[pc] = 1
        op = program.ops[pc]
        if op == SPLIT:
            stack.append(program.args[pc][0])
            stack.append(program.args[pc][1])
        elif op == JUMP:
            stack.append(program.args[pc][0])
        elif op == BEGIN:
            if position == 0:
                stack.append(program.args[pc][0])
        elif op == END:
            if position == length:
                stack.append(program.args[pc][0])
        else:
            alive.append(pc)
    return alive


def matches(pattern, subject):
    """Return "match" or "no match"."""
    program, entry, accept = compile_pattern(pattern)
    length = len(subject)
    alive = closure(program, [entry], 0, length)
    for position in range(length + 1):
        if accept in alive:
            return "match"
        if position == length:
            break
        char = ord(subject[position])
        seeds = []
        for pc in alive:
            if program.ops[pc] == CHAR and program.tables[pc][char]:
                seeds.append(program.args[pc][0])
        alive = closure(program, seeds, position + 1, length)
    return "no match"


def main():
    data = sys.stdin.read()
    cut = data.find("\n")
    if cut < 0:
        print(matches(data, ""))
        return
    subject = data[cut + 1:]
    if subject.endswith("\n"):
        subject = subject[:-1]
    print(matches(data[:cut], subject))


if __name__ == "__main__":
    main()
