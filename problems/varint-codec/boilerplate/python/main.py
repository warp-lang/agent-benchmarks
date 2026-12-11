"""Varint codec: encode a payload as a frame, or decode a frame's answer line."""

import sys

OFFSET = 2166136261
PRIME = 16777619
MASK = 0xFFFFFFFF


def encode(payload):
    """Return the frame: the varint length, the payload, and four checksum bytes."""
    _ = payload
    return b"none"


def decode(frame):
    """Return the answer line for the frame."""
    _ = frame
    return "none"


def main():
    lines = sys.stdin.read().split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    if not lines:
        return
    mode = lines[0].strip()
    text = lines[1].strip() if len(lines) > 1 else ""
    data = bytes.fromhex(text)
    if mode == "encode":
        print(encode(data).hex())
    else:
        print(decode(data))


if __name__ == "__main__":
    main()
