<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/warp-lang/.github/main/profile/warp-logo-white.svg">
    <img src="https://raw.githubusercontent.com/warp-lang/.github/main/profile/warp-logo.svg" alt="Warp" width="240">
  </picture>
</p>

# agent-benchmarks

`agent-benchmarks` measures how agents implement the same problem in Go, Rust, Python, TypeScript, and [Warp](https://github.com/warp-lang/warp), one run and one language at a time.

**Status: one problem.** `two-sum` ships a statement, a boilerplate folder and a reference solution for each language, and eight cases. There is no `warp/` folder yet, because nothing can run a `.warp` file.

## Start here

| Read | What it covers |
| --- | --- |
| [`problems/two-sum/statement.md`](problems/two-sum/statement.md) | The statement an agent is given, verbatim. |
| [`problems/two-sum/boilerplate/README.md`](problems/two-sum/boilerplate/README.md) | The folder an agent starts from, and the command that runs each language. |
| [`tools/run.py`](tools/run.py) | The judge: one folder against one problem's cases. |
| [The design §7](https://github.com/warp-lang/warp/blob/main/docs/design.md) | The five hypotheses these runs measure. |
| [AGENTS.md](AGENTS.md) | The rules a problem, a case, and a reference solution follow. |

## How a run works

1. Copy a problem's `boilerplate/<language>/` folder.
2. Give a fresh subagent that copy and the problem's `statement.md`, and nothing else.
3. Let it implement; the boilerplate in this repository is never edited.
4. Judge the result.

```
python tools/run.py two-sum rust --dir path/to/agent
python tools/run.py two-sum go
python tools/run.py two-sum all
```

The judge copies the folder to a temporary directory, builds it, prints one line per case, and exits non-zero if any case fails. `all` judges every language in turn: one whose toolchain is not installed is reported as skipped, with the binary the judge looked for, the others are still judged, and the exit code says which happened — 0 every case passed, 1 a case failed, 2 a language could not run. A boilerplate folder parses the input, stubs the function under test, and prints the result, so judging it fails by design; a `reference/<language>/` folder passes every case, which is what proves the cases are satisfiable.

## License

No license file yet.
