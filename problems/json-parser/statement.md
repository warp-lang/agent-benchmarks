# JSON

Read one JSON document and print its canonical form, or the position where it stops being JSON.

## Input

Standard input holds exactly one document, encoded in UTF-8; input that is not valid UTF-8 is not tested. A document is one JSON value surrounded by any amount of whitespace, where whitespace is exactly a space, a horizontal tab, a line feed, or a carriage return. A document that starts with a byte-order mark is malformed.

The grammar is the one in RFC 8259, with these decisions:

- **A JSON parser or serializer from the language or its standard library must not be used.** The document is read from its grammar.
- **Duplicate keys are malformed.** An object may not name the same key twice, even with the same value. This is a decision RFC 8259 leaves open.
- **Surrogate escapes come in pairs.** An escape `\uXXXX` for a high surrogate (U+D800 to U+DBFF) must be followed immediately by an escape for a low surrogate (U+DC00 to U+DFFF), and the two together are one code point. Any other escape for a surrogate is malformed. This is a decision RFC 8259 leaves open.
- **Nesting is at most 64 containers deep.** The outermost array or object is at depth 1, a container directly inside it is at depth 2, and so on. An array or object that would stand at depth 65 is malformed.
- **A number is printed exactly as it was written.** `-0` prints as `-0`, `1E+5` as `1E+5`, and `1e400` as `1e400`; nothing is converted to a machine number, so no number is out of range. Whether a run of characters is a number still follows the grammar, so `01`, `1.`, `.5`, `+1` and `1e` are not numbers.

## Output

A well-formed document prints its canonical form on one line, encoded in UTF-8, followed by a newline.

The canonical form has no whitespace outside strings, and an object's members are ordered by key, comparing keys as sequences of Unicode code points, with a key that is a prefix of another sorting first. Numbers appear exactly as they were written. Strings are written with exactly these escapes:

| Code point | Written as |
| --- | --- |
| U+0022 `"` | `\"` |
| U+005C `\` | `\` |
| U+0008 | `\b` |
| U+000C | `\f` |
| U+000A | `\n` |
| U+000D | `\r` |
| U+0009 | `\t` |
| any other below U+0020 | `\u00` and two lowercase hexadecimal digits |
| anything else | itself, encoded in UTF-8 |

So `\/` and `\u00e9` print as `/` and `é`, and `\ud834\udd1e` prints as the single code point U+1D11E.

A malformed document prints one line

```
error <line> <column>
```

and exits with status 0 like every other case. Line and column are 1-based. A character's line is 1 plus the number of line feed characters before it, and its column is 1 plus the number of characters between the nearest line feed before it (or the start of the input) and the character; a carriage return is an ordinary character on its line. The end of the input has a position too: the one a character appended to the end would have.

The reported position is that of the first character the document cannot be read past, or of the end of the input when the input runs out where a character is required. Concretely:

- a value that may not start here reports that character, so a byte-order mark is `1 1` and `[] x` fails at the `x`;
- a misspelled `true`, `false` or `null` reports the first character that differs, so `nul` fails at the end of the input;
- a number reports the character where the number stops being readable as the grammar allows, or the end of the input when it runs out inside one, so `01` fails at the `1`, `1.` and `1e` at the end of the input, `1.e5` at the `e`, and `+1` at the `+`;
- an unterminated string reports the end of the input, and a raw code point below U+0020 inside a string reports that character;
- an escape other than `\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t` and `\u` reports the character after the backslash, and the four hexadecimal digits after `\u` report the first character that is not one of them, or the end of the input;
- a surrogate escape that is not part of a pair reports the backslash that begins it;
- a missing `:`, `,`, `]` or `}` reports the character where it was required and not found, so `[1,]` fails at the `]` and `{"a" 1}` at the `1`;
- a repeated key reports the double quote that opens the repeated key;
- a container at depth 65 reports the `[` or `{` that would open it;
- anything but whitespace after the document's value reports that character.

## Limits

- At most 64 nested arrays and objects.
- Every case exits with status 0. A case whose output does not match is a failure.
