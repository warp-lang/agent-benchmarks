"""Two-sum: print the indices of the pair of values that adds up to the target."""

import sys


def two_sum(values: list[int], target: int) -> tuple[int, int]:
    """Return the indices of the two values that add up to target."""
    raise NotImplementedError("two_sum")


def main() -> None:
    lines = sys.stdin.read().splitlines()
    if len(lines) < 3:
        return
    n = int(lines[0].strip())
    values = [int(field) for field in lines[1].split()][:n]
    target = int(lines[2].strip())
    i, j = two_sum(values, target)
    print(i, j)


if __name__ == "__main__":
    main()
