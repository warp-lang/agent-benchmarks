# Varint codec

Read a mode and a byte string in hexadecimal, and either encode a payload as a frame or decode a frame.

## Input

Standard input:

1. A line holding the mode: `encode` or `decode`.
2. A line holding a byte string: two lowercase hexadecimal digits per byte, with no spaces, possibly empty.

In `encode` mode the byte string is the payload. In `decode` mode it is a frame, which may be truncated or otherwise damaged.

## The frame

A frame holds a payload and is three parts in order:

- The payload's length as a **varint**: the value's groups of seven bits, least significant group first, every byte but the last holding its group in its low seven bits with the high bit set, and the last holding its group with the high bit clear. A varint holds an unsigned 32-bit value in at most five bytes, so its fifth byte holds at most the value's four highest bits (its low seven bits are at most 0x0F), and a varint is minimal: it is one byte, or its last byte is not zero.
- The payload: its bytes, in order.
- A **checksum** of the payload in four bytes, most significant first. The checksum is the 32-bit FNV-1a value of the payload: start at 2166136261; for each payload byte, exclusive-or the byte into the lowest eight bits of the value and multiply the value by 16777619, keeping the value's low 32 bits. An empty payload's checksum is 2166136261, which is 0x811C9DC5.

## Rules

- `encode` reads the payload and returns its frame.
- `decode` reads the frame and returns the payload or what is wrong with the frame. It checks in this order and reports the first failure:
  1. The varint at offset 0. When the bytes run out before the varint ends, the frame is `truncated-varint` at the offset of the first missing byte, which is the frame's length. A varint is over-long, at the offset of the byte that makes it so, when its fifth byte still has its high bit set or holds bits above the 32-bit value, or when it ends on a byte holding zero and is longer than one byte.
  2. The payload, which starts right after the varint and holds as many bytes as the varint says. When fewer bytes remain, the frame is `truncated-payload` at the offset of the first missing byte.
  3. The checksum, which starts right after the payload and is four bytes. When fewer bytes remain, the frame is `truncated-checksum` at the offset of the first missing byte.
  4. The checksum's value. When a checksum byte differs from the payload's checksum at that position, the frame is `checksum-mismatch` at the offset of the earliest such byte.
  5. Extra bytes after the checksum. When the frame is longer than the varint, the payload and the four checksum bytes together, the frame is `trailing-bytes` at the offset of the first extra byte.
- **A varint, LEB128, length-prefixed framing or FNV routine from the language, its standard library, or a package must not be used.** The codec is the thing being written.

## Output

- `encode`: one line, the frame in lowercase hexadecimal, two digits per byte, with no spaces.
- `decode`: one line,
  - `ok <length> <payload>` when the frame is valid: the payload's length in decimal, a space, and the payload in lowercase hexadecimal. When the payload is empty the line is `ok 0`.
  - `error <reason> <offset>` when it is not: the literal reason from the list in the rules, a space, and the byte offset in decimal.

## Limits

- `0 <= payload length <= 65536` for `encode`.
- `0 <= frame length <= 70000` for `decode`.
- Every case exits with status 0. A case whose output does not match is a failure.

## The code

`encode` and `decode` in the starter are the functions to implement. `encode` receives the payload's bytes and returns the frame's bytes. `decode` receives the frame's bytes and returns the line to print. `main` already reads the input and prints the result.
