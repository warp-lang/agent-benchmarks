# CSV round-trip

Read one CSV document, print its records, print the document's canonical form, and say whether the canonical form reproduces the input byte for byte.

## Input

Standard input holds exactly one document, encoded in UTF-8; input that is not valid UTF-8 is not tested. A CSV parser or writer from the language or its standard library must not be used: the format is read from these rules.

- A byte-order mark at the start of the input is not data: it is reported, and the document begins after it. A byte-order mark anywhere else is ordinary text.
- A record is a list of fields separated by commas, ended by CRLF (U+000D then U+000A), by LF (U+000A), or by the end of the document. A terminator inside a quoted field is not a record terminator. A document with no characters has no records; every other document has one record per terminator, plus one more when characters follow the last terminator.
- A field is quoted or unquoted.
  - An unquoted field is the longest run of characters that holds no comma, no double quote, no CR and no LF. It may be empty, and it may hold spaces and tabs, leading and trailing included.
  - A quoted field begins with a double quote and ends with the next double quote that is not doubled. Between them anything may appear, including commas, CR, LF and double quotes, and `""` stands for one double quote.
- A double quote that does not open or close a quoted field is malformed; so is a quoted field that never closes; so is a character other than a comma, CR, LF or the end of the document after a quoted field closes; so is a CR not followed by LF where a field ends. Every case is a document that follows these rules: a malformed document is not tested.

## Output

One line, encoded in UTF-8, followed by a newline:

```
{"bom":<bom>,"rows":[<rows>],"serialized":<serialized>,"roundtrip":<roundtrip>}
```

exactly these four keys, in this order, with no whitespace between them.

- `bom` is `true` when the document began with a byte-order mark and `false` otherwise.
- `rows` is an array of records in order, each an array of its fields in order, with the quoting undone.
- `serialized` is the canonical text as a string, without the byte-order mark.
- `roundtrip` is `true` when the byte-order mark (present exactly when `bom` is `true`) followed by the canonical text is byte for byte the input, and `false` otherwise.

The canonical text is built from the records: each record's fields are joined with commas, a field is quoted when it holds a double quote, a comma, CR or LF and left unquoted otherwise, every double quote inside a quoted field is written twice, and every record, the last one included, ends with CRLF.

## Strings in the output

Every string in the output is a JSON string: `"` is written `\"` and `\` is written `\\`; U+0008, U+000C, U+000A, U+000D and U+0009 are written `\b`, `\f`, `\n`, `\r` and `\t`; every other code point below U+0020 is written as `\u00` and two lowercase hexadecimal digits; every other code point is written as itself in UTF-8.

## Limits

- Every case exits with status 0. A case whose output does not match is a failure.
