"""Varint codec: encode a payload as a frame, or decode a frame's answer line."""

import sys

OFFSET = 2166136261
PRIME = 16777619
MASK = 0xFFFFFFFF


def encode(payload):
    """Return the frame: the varint length, the payload, and four checksum bytes."""
    out = bytearray()
    value = len(payload)
    while True:
        group = value & 0x7F
        value >>= 7
        if value:
            out.append(group | 0x80)
        else:
            out.append(group)
            break
    out += payload
    out += checksum(payload).to_bytes(4, "big")
    return bytes(out)


def checksum(payload):
    value = OFFSET
    for byte in payload:
        value = ((value ^ byte) * PRIME) & MASK
    return value


def decode(frame):
    """Return the answer line for the frame."""
    total = len(frame)
    value = 0
    at = 0
    while True:
        if at == total:
            return f"error truncated-varint {total}"
        byte = frame[at]
        if at == 4:
            low = byte & 0x7F
            if byte & 0x80 or low > 0x0F or low == 0:
                return "error overlong-varint 4"
            value |= low << 28
            at += 1
            break
        value |= (byte & 0x7F) << (7 * at)
        at += 1
        if not byte & 0x80:
            if byte == 0 and at > 1:
                return f"error overlong-varint {at - 1}"
            break
    length = value
    if length > total - at:
        return f"error truncated-payload {total}"
    payload = frame[at : at + length]
    at += length
    if total - at < 4:
        return f"error truncated-checksum {total}"
    expected = checksum(payload).to_bytes(4, "big")
    for k in range(4):
        if frame[at + k] != expected[k]:
            return f"error checksum-mismatch {at + k}"
    at += 4
    if at != total:
        return f"error trailing-bytes {at}"
    if length == 0:
        return "ok 0"
    return f"ok {length} {payload.hex()}"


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
