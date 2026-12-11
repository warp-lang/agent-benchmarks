"""Token bucket: print which requests the bucket allows, in order."""

import sys


def decide(capacity: int, num: int, den: int, timestamps: list[int]) -> list[str]:
    """The decision for each request, in order.

    The bucket's credit is carried as a whole number of `1/den` token units,
    which keeps every step exact: `full` is the bucket's capacity in those
    units, and a request costs `den` of them.
    """
    full = capacity * den
    credit = full
    now = 0
    decisions: list[str] = []
    for stamp in timestamps:
        if stamp > now:
            credit = min(full, credit + (stamp - now) * num)
            now = stamp
        if credit >= den:
            credit -= den
            decisions.append("allowed")
        else:
            decisions.append("denied")
    return decisions


def main() -> None:
    lines = sys.stdin.buffer.read().decode("utf-8").splitlines()
    if len(lines) < 3:
        return
    capacity = int(lines[0].strip())
    num, den = (int(field) for field in lines[1].split())
    count = int(lines[2].strip())
    timestamps = [int(line.strip()) for line in lines[3:3 + count]]
    decisions = decide(capacity, num, den, timestamps)
    if decisions:
        print("\n".join(decisions))


if __name__ == "__main__":
    main()
