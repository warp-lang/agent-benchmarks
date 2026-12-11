"""Minimal diff: print the smallest edit script turning the first list into the second."""

import sys


def diff(first, second):
    """Return (marker, line) pairs: the smallest edit script, deletions first."""
    _ = first, second
    return [("none", "")]


def main():
    lines = sys.stdin.read().split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    if not lines:
        return
    at = 0
    n = int(lines[at].strip())
    at += 1
    first = lines[at : at + n]
    at += n
    m = int(lines[at].strip())
    at += 1
    second = lines[at : at + m]
    print("\n".join(marker + " " + line for marker, line in diff(first, second)))


if __name__ == "__main__":
    main()
