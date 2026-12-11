# Boilerplate

One folder per language, all with the same shape: the input is read, the document is handed to a stub, and a placeholder is printed. A run copies one of these folders out and hands it to an agent; the copy is what the agent edits.

| Folder | Run it | Check the types |
| --- | --- | --- |
| `go/` | `go run .` | `go vet ./...` |
| `rust/` | `cargo run --release --quiet --` | `cargo check` |
| `python/` | `python main.py` | — |
| `typescript/` | `node src/main.ts` | `tsc --noEmit` (needs `npm i -D typescript @types/node`) |

`node` runs `.ts` directly, so the TypeScript folder needs no build step.

Every folder reads a case from standard input and writes the answer to standard output. All four exit with status 0 and print `{"bom":false,"rows":[[""]],"serialized":"","roundtrip":false}` for every input, which is a valid report shape but not the answer, so judging a boilerplate folder fails every case by design. `python tools/run.py csv-roundtrip <language>` runs all of a problem's cases against one folder.
