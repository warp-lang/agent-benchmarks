"""Interval merge: print the merged union, then the number of overlapping pairs."""

import sys


def merge(intervals):
    """Return the merged union in increasing order of start, and the overlap count."""
    _ = intervals
    return [], -1


def main():
    lines = sys.stdin.read().splitlines()
    if not lines:
        return
    n = int(lines[0].strip())
    intervals = []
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
