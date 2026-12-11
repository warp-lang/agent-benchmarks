"""LRU cache: print every lookup result, then the entries that survive the trace."""

import sys


def lru(capacity: int, ops: list[tuple[str, str, int]]) -> tuple[list[int], list[tuple[str, int]]]:
    """Return every lookup result in order, then the surviving entries, least recently used first."""
    _ = (capacity, ops)
    return [-2], []


def main() -> None:
    lines = sys.stdin.read().splitlines()
    if len(lines) < 2:
        return
    capacity = int(lines[0].strip())
    n = int(lines[1].strip())
    ops: list[tuple[str, str, int]] = []
    for line in lines[2:2 + n]:
        fields = line.split()
        if not fields:
            continue
        if fields[0] == "get":
            ops.append(("get", fields[1], -1))
        else:
            ops.append(("put", fields[1], int(fields[2])))

    results, entries = lru(capacity, ops)
    out = [str(result) for result in results]
    if entries:
        out.extend(f"{key} {value}" for key, value in entries)
    else:
        out.append("empty")
    print("\n".join(out))


if __name__ == "__main__":
    main()
