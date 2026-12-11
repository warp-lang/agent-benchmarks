"""Interval merge: print the merged union, then the number of overlapping pairs."""

import sys


def merge(intervals: list[tuple[int, int]]) -> tuple[list[tuple[int, int]], int]:
    """Return the merged union in increasing order of start, and the overlap count."""
    merged: list[tuple[int, int]] = []
    for start, end in sorted(interval for interval in intervals if interval[0] < interval[1]):
        if merged and start <= merged[-1][1]:
            if end > merged[-1][1]:
                merged[-1] = (merged[-1][0], end)
            continue
        merged.append((start, end))

    overlaps = 0
    for i in range(len(intervals)):
        start_i, end_i = intervals[i]
        for j in range(i + 1, len(intervals)):
            start_j, end_j = intervals[j]
            if max(start_i, start_j) < min(end_i, end_j):
                overlaps += 1
    return merged, overlaps


def main() -> None:
    lines = sys.stdin.read().splitlines()
    if not lines:
        return
    n = int(lines[0].strip())
    intervals: list[tuple[int, int]] = []
    for line in lines[1:1 + n]:
        fields = line.split()
        if len(fields) < 2:
            continue
        intervals.append((int(fields[0]), int(fields[1])))

    merged, overlaps = merge(intervals)
    out = [str(len(merged))]
    out.extend("%d %d" % interval for interval in merged)
    out.append(str(overlaps))
    print("\n".join(out))


if __name__ == "__main__":
    main()
