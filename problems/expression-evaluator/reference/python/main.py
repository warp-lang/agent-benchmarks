"""Expression: evaluate one arithmetic expression, or report the offset where it has none."""

import sys

WHITESPACE = " \t\r\n"
SYMBOLS = "()+-*/%"
DIGITS = "0123456789"


class Failure(Exception):
    """The input has no value, at `offset`."""

    def __init__(self, offset: int):
        super().__init__(offset)
        self.offset = offset


class Parser:
    """Recursive descent that builds the expression, and then evaluates it.

    Reading is on demand, and the two steps are separate, because the input's
    shape is judged before its arithmetic: `1 2 $` reports the `2`, and
    `10%0 %(*1)` reports the `*`.
    """

    def __init__(self, text: str):
        self.text = text
        self.position = 0
        self.kind = "end"
        self.value = 0
        self.offset = len(text) + 1
        self.advance()

    def advance(self) -> None:
        """Reads the next token, skipping whitespace before it."""
        text = self.text
        while self.position < len(text) and text[self.position] in WHITESPACE:
            self.position += 1
        if self.position == len(text):
            self.kind, self.value, self.offset = "end", 0, len(text) + 1
            return
        character = text[self.position]
        if character in DIGITS:
            start = self.position
            while self.position < len(text) and text[self.position] in DIGITS:
                self.position += 1
            self.kind, self.value, self.offset = "number", int(text[start:self.position]), start + 1
            return
        if character == "*" and text.startswith("**", self.position):
            self.kind, self.offset = "**", self.position + 1
            self.position += 2
            return
        if character in SYMBOLS:
            self.kind, self.offset = character, self.position + 1
            self.position += 1
            return
        raise Failure(self.position + 1)

    def expression(self) -> tuple:
        node = self.term()
        while self.kind in ("+", "-"):
            operator, offset = self.kind, self.offset
            self.advance()
            node = ("binary", operator, offset, node, self.term())
        return node

    def term(self) -> tuple:
        node = self.unary()
        while self.kind in ("*", "/", "%"):
            operator, offset = self.kind, self.offset
            self.advance()
            node = ("binary", operator, offset, node, self.unary())
        return node

    def unary(self) -> tuple:
        if self.kind == "-":
            self.advance()
            return ("neg", self.unary())
        return self.power()

    def power(self) -> tuple:
        base = self.primary()
        if self.kind != "**":
            return base
        offset = self.offset
        self.advance()
        return ("binary", "**", offset, base, self.unary())

    def primary(self) -> tuple:
        if self.kind == "number":
            value = self.value
            self.advance()
            return ("number", value)
        if self.kind == "(":
            self.advance()
            node = self.expression()
            if self.kind != ")":
                raise Failure(self.offset)
            self.advance()
            return node
        raise Failure(self.offset)


def truncate(numerator: int, denominator: int) -> int:
    """Integer division that truncates towards zero."""
    quotient = abs(numerator) // abs(denominator)
    return -quotient if (numerator < 0) != (denominator < 0) else quotient


def evaluate_node(node: tuple) -> int:
    """The node's value, left operand before right operand."""
    if node[0] == "number":
        return node[1]
    if node[0] == "neg":
        return -evaluate_node(node[1])
    _, operator, offset, left, right = node
    value = evaluate_node(left)
    right = evaluate_node(right)
    if operator == "**":
        if right < 0:
            raise Failure(offset)
        return value**right
    if operator in ("/", "%"):
        if right == 0:
            raise Failure(offset)
        quotient = truncate(value, right)
        return quotient if operator == "/" else value - quotient * right
    if operator == "+":
        return value + right
    if operator == "-":
        return value - right
    return value * right


def evaluate(expression: str) -> tuple[str, int]:
    """Return ("value", n), or ("error", the 1-based offset where the expression has no value)."""
    try:
        parser = Parser(expression)
        node = parser.expression()
        if parser.kind != "end":
            raise Failure(parser.offset)
        return "value", evaluate_node(node)
    except Failure as failure:
        return "error", failure.offset


def main() -> None:
    text = sys.stdin.buffer.read().decode("utf-8")
    kind, number = evaluate(text)
    if kind == "error":
        print(f"error {number}")
    else:
        print(number)


if __name__ == "__main__":
    main()
