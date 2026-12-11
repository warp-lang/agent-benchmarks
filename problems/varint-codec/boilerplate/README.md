# Boilerplate

One folder per language, all with the same shape: the input is read, `encode` and `decode` are stubbed, and the result is printed. A run copies one of these folders out and hands it to an agent; the copy is what the agent edits.

| Folder | Run it | Check the types |
| --- | --- | --- |
| `go/` | `go run .` | `go vet ./...` |
| `rust/` | `cargo run --release --quiet --` | `cargo check` |
| `python/` | `python main.py` | — |
| `typescript/` | `node src/main.ts` | `tsc --noEmit` (needs `npm i -D typescript @types/node`) |

`node` runs `.ts` directly, so the TypeScript folder needs no build step.

Every folder exits with status 0 and prints a placeholder result that no case matches: `decode` returns the line `none`, a kind of answer the statement does not define, and `encode` returns the four bytes of `none`, which are fewer than any frame's five. The starter reads the whole input, and `encode` and `decode` are the parts to write.

Every folder reads a case from standard input and writes the answer to standard output. `python tools/run.py varint-codec <language>` runs all of a problem's cases against one folder.
