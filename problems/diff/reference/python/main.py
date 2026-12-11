"""Minimal diff: print the smallest edit script turning the first list into the second."""

import sys


def diff(first, second):
    """Return (marker, line) pairs: the smallest edit script, deletions first."""
    n, m = len(first), len(second)
    lcs = [[0] * (m + 1) for _ in range(n + 1)]
    for i in range(n - 1, -1, -1):
        row, below = lcs[i], lcs[i + 1]
        for j in range(m - 1, -1, -1):
            if first[i] == second[j]:
                row[j] = below[j + 1] + 1
            else:
                row[j] = below[j] if below[j] >= row[j + 1] else row[j + 1]

    script = []
    i = j = 0
    while i < n and j < m:
        if first[i] == second[j]:
            script.append(("=", first[i]))
            i += 1
            j += 1
        elif lcs[i + 1][j] == lcs[i][j]:
            script.append(("-", first[i]))
            i += 1
        else:
            script.append(("+", second[j]))
            j += 1
    while i < n:
        script.append(("-", first[i]))
        i += 1
    while j < m:
        script.append(("+", second[j]))
        j += 1
    return script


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
