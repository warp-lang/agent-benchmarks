"""JSON: print the canonical form of a JSON document read from standard input."""

import sys


def canonical(document: str) -> str:
    """Return the canonical form of a JSON document, or its error line."""
    return "null"


def main() -> None:
    document = sys.stdin.buffer.read().decode("utf-8")
    sys.stdout.buffer.write((canonical(document) + "\n").encode("utf-8"))


if __name__ == "__main__":
    main()
