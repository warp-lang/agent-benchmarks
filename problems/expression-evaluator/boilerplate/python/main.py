"""Expression: evaluate one arithmetic expression, or report the offset where it has none."""

import sys


def evaluate(expression: str) -> tuple[str, int]:
    """Return ("value", n), or ("error", the 1-based offset where the expression has no value)."""
    _ = expression
    return "error", 0


def main() -> None:
    text = sys.stdin.buffer.read().decode("utf-8")
    kind, number = evaluate(text)
    if kind == "error":
        print(f"error {number}")
    else:
        print(number)


if __name__ == "__main__":
    main()
