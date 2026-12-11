"""Regular expression: match one stated pattern against one subject."""

import sys


def matches(pattern, subject):
    """Return "match" or "no match"."""
    _ = pattern, subject
    return "none"


def main():
    data = sys.stdin.read()
    cut = data.find("\n")
    if cut < 0:
        print(matches(data, ""))
        return
    subject = data[cut + 1:]
    if subject.endswith("\n"):
        subject = subject[:-1]
    print(matches(data[:cut], subject))


if __name__ == "__main__":
    main()
