"""Print the canonical form of a JSON document read from standard input, or its error position."""

from __future__ import annotations

import sys

WHITESPACE = " \t\n\r"
MAX_DEPTH = 64
HEXADECIMAL = "0123456789abcdefABCDEF"
SHORT_ESCAPES = {
    '"': '"',
    "\\": "\\",
    "/": "/",
    "b": "\b",
    "f": "\f",
    "n": "\n",
    "r": "\r",
    "t": "\t",
}
ESCAPE_NAMES = {
    "\b": "b",
    "\f": "f",
    "\n": "n",
    "\r": "r",
    "\t": "t",
}


class Malformed(Exception):
    def __init__(self, index: int) -> None:
        self.index = index


class Parser:
    def __init__(self, text: str) -> None:
        self.text = text
        self.pos = 0

    def fail(self, index: int | None = None) -> None:
        raise Malformed(self.pos if index is None else index)

    def peek(self) -> str | None:
        return self.text[self.pos] if self.pos < len(self.text) else None

    def skip(self) -> None:
        while self.pos < len(self.text) and self.text[self.pos] in WHITESPACE:
            self.pos += 1

    def document(self) -> str:
        self.skip()
        value = self.value(0)
        self.skip()
        if self.pos != len(self.text):
            self.fail()
        return value

    def value(self, depth: int) -> str:
        ch = self.peek()
        if ch == "{":
            return self.object(depth + 1)
        if ch == "[":
            return self.array(depth + 1)
        if ch == '"':
            return quote(self.string())
        if ch == "t":
            self.literal("true")
            return "true"
        if ch == "f":
            self.literal("false")
            return "false"
        if ch == "n":
            self.literal("null")
            return "null"
        if ch is not None and (ch == "-" or "0" <= ch <= "9"):
            return self.number()
        self.fail()

    def literal(self, word: str) -> None:
        for expected in word:
            if self.peek() != expected:
                self.fail()
            self.pos += 1

    def number(self) -> str:
        start = self.pos
        if self.peek() == "-":
            self.pos += 1
        ch = self.peek()
        if ch == "0":
            self.pos += 1
        elif ch is not None and "1" <= ch <= "9":
            self.pos += 1
            while self.peek() is not None and "0" <= self.peek() <= "9":
                self.pos += 1
        else:
            self.fail()
        if self.peek() == ".":
            self.pos += 1
            if not self.digits():
                self.fail()
        if self.peek() is not None and self.peek() in "eE":
            self.pos += 1
            if self.peek() is not None and self.peek() in "+-":
                self.pos += 1
            if not self.digits():
                self.fail()
        return self.text[start:self.pos]

    def digits(self) -> bool:
        first = self.pos
        while self.peek() is not None and "0" <= self.peek() <= "9":
            self.pos += 1
        return self.pos > first

    def string(self) -> str:
        self.pos += 1
        out: list[str] = []
        while True:
            ch = self.peek()
            if ch is None:
                self.fail()
            if ch == '"':
                self.pos += 1
                return "".join(out)
            if ch == "\\":
                escape = self.pos
                self.pos += 1
                ch = self.peek()
                if ch is None:
                    self.fail()
                if ch in SHORT_ESCAPES:
                    out.append(SHORT_ESCAPES[ch])
                    self.pos += 1
                elif ch == "u":
                    out.append(self.unicode_escape(escape))
                else:
                    self.fail()
            elif ord(ch) < 0x20:
                self.fail()
            else:
                out.append(ch)
                self.pos += 1

    def hex_unit(self) -> int:
        self.pos += 1
        value = 0
        for _ in range(4):
            ch = self.peek()
            if ch is None or ch not in HEXADECIMAL:
                self.fail()
            value = value * 16 + int(ch, 16)
            self.pos += 1
        return value

    def unicode_escape(self, escape: int) -> str:
        value = self.hex_unit()
        if 0xD800 <= value <= 0xDBFF:
            if self.peek() == "\\" and self.text[self.pos + 1:self.pos + 2] == "u":
                self.pos += 1
                low = self.hex_unit()
                if 0xDC00 <= low <= 0xDFFF:
                    return chr(0x10000 + ((value - 0xD800) << 10) + (low - 0xDC00))
            self.fail(escape)
        if 0xDC00 <= value <= 0xDFFF:
            self.fail(escape)
        return chr(value)

    def object(self, depth: int) -> str:
        if depth > MAX_DEPTH:
            self.fail()
        self.pos += 1
        members: list[tuple[str, str]] = []
        seen: set[str] = set()
        self.skip()
        if self.peek() == "}":
            self.pos += 1
            return "{}"
        while True:
            self.skip()
            if self.peek() != '"':
                self.fail()
            key_start = self.pos
            key = self.string()
            if key in seen:
                self.fail(key_start)
            seen.add(key)
            self.skip()
            if self.peek() != ":":
                self.fail()
            self.pos += 1
            self.skip()
            members.append((key, self.value(depth)))
            self.skip()
            ch = self.peek()
            if ch == ",":
                self.pos += 1
                continue
            if ch == "}":
                self.pos += 1
                break
            self.fail()
        members.sort(key=lambda member: [ord(ch) for ch in member[0]])
        return "{" + ",".join(quote(key) + ":" + value for key, value in members) + "}"

    def array(self, depth: int) -> str:
        if depth > MAX_DEPTH:
            self.fail()
        self.pos += 1
        items: list[str] = []
        self.skip()
        if self.peek() == "]":
            self.pos += 1
            return "[]"
        while True:
            self.skip()
            items.append(self.value(depth))
            self.skip()
            ch = self.peek()
            if ch == ",":
                self.pos += 1
                continue
            if ch == "]":
                self.pos += 1
                break
            self.fail()
        return "[" + ",".join(items) + "]"


def quote(text: str) -> str:
    out = ['"']
    for ch in text:
        if ch == '"':
            out.append('\\"')
        elif ch == "\\":
            out.append("\\\\")
        elif ch in ESCAPE_NAMES:
            out.append("\\" + ESCAPE_NAMES[ch])
        elif ord(ch) < 0x20:
            out.append("\\u%04x" % ord(ch))
        else:
            out.append(ch)
    out.append('"')
    return "".join(out)


def position(text: str, index: int) -> tuple[int, int]:
    line = text.count("\n", 0, index) + 1
    return line, index - text.rfind("\n", 0, index)


def main() -> None:
    text = sys.stdin.buffer.read().decode("utf-8")
    try:
        output = Parser(text).document()
    except Malformed as error:
        line, column = position(text, error.index)
        output = f"error {line} {column}"
    sys.stdout.buffer.write((output + "\n").encode("utf-8"))


if __name__ == "__main__":
    main()
