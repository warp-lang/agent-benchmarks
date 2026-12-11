"""CSV round-trip: report a CSV document's records and canonical form."""

import sys

PLACEHOLDER = '{"bom":false,"rows":[[""]],"serialized":"","roundtrip":false}'


def analyze(document: bytes) -> str:
    """Return the one-line report for a CSV document."""
    return PLACEHOLDER


def main() -> None:
    document = sys.stdin.buffer.read()
    sys.stdout.buffer.write((analyze(document) + "\n").encode("utf-8"))


if __name__ == "__main__":
    main()
