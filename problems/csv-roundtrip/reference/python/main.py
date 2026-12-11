"""Print a CSV document's records, its canonical form, and whether that form is the input."""

from __future__ import annotations

import sys

BOM = "\ufeff"
ESCAPE_NAMES = {
    "\b": "b",
    "\f": "f",
    "\n": "n",
    "\r": "r",
    "\t": "t",
}


class Malformed(Exception):
    pass


def parse(text: str) -> tuple[bool, list[list[str]]]:
    bom = text.startswith(BOM)
    if bom:
        text = text[1:]
    rows: list[list[str]] = []
    pos = 0
    size = len(text)
    if size == 0:
        return bom, rows
    fields: list[str] = []
    while True:
        if pos < size and text[pos] == '"':
            pos += 1
            collected: list[str] = []
            while True:
                if pos >= size:
                    raise Malformed("unterminated quoted field")
                ch = text[pos]
                if ch == '"':
                    if pos + 1 < size and text[pos + 1] == '"':
                        collected.append('"')
                        pos += 2
                        continue
                    pos += 1
                    break
                collected.append(ch)
                pos += 1
            if pos < size and text[pos] not in ",\r\n":
                raise Malformed("character after a quoted field")
            fields.append("".join(collected))
        else:
            start = pos
            while pos < size and text[pos] not in ',"\r\n':
                pos += 1
            if pos < size and text[pos] == '"':
                raise Malformed("quote inside an unquoted field")
            fields.append(text[start:pos])
        if pos >= size:
            rows.append(fields)
            break
        ch = text[pos]
        if ch == ",":
            pos += 1
            continue
        if ch == "\r":
            if pos + 1 >= size or text[pos + 1] != "\n":
                raise Malformed("carriage return without a line feed")
            pos += 2
        elif ch == "\n":
            pos += 1
        else:
            raise Malformed("unexpected character")
        rows.append(fields)
        fields = []
        if pos >= size:
            break
    return bom, rows


def serialize(rows: list[list[str]]) -> str:
    records: list[str] = []
    for fields in rows:
        cells: list[str] = []
        for field in fields:
            if any(ch in ',"\r\n' for ch in field):
                cells.append('"' + field.replace('"', '""') + '"')
            else:
                cells.append(field)
        records.append(",".join(cells) + "\r\n")
    return "".join(records)


def quote(text: str) -> str:
    out = ['"']
    for ch in text:
        if ch == '"':
            out.append('\\"')
        elif ch == "\\":
            out.append("\\\\")
        elif ch in ESCAPE_NAMES:
            out.append("\\" + ESCAPE_NAMES[ch])
        elif ord(ch) < 0x20:
            out.append("\\u%04x" % ord(ch))
        else:
            out.append(ch)
    out.append('"')
    return "".join(out)


def main() -> None:
    data = sys.stdin.buffer.read()
    bom, rows = parse(data.decode("utf-8"))
    canonical = serialize(rows)
    document = (BOM if bom else "") + canonical
    output = (
        '{"bom":'
        + ("true" if bom else "false")
        + ',"rows":['
        + ",".join("[" + ",".join(quote(field) for field in record) + "]" for record in rows)
        + '],"serialized":'
        + quote(canonical)
        + ',"roundtrip":'
        + ("true" if document.encode("utf-8") == data else "false")
        + "}"
    )
    sys.stdout.buffer.write((output + "\n").encode("utf-8"))


if __name__ == "__main__":
    main()
