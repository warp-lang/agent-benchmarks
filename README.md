# agent-benchmarks

One problem per subagent. The agent gets a statement and a language, and one boilerplate folder to work in. What it produces is the comparison.

Warp's case is that its toolchain lets an agent implement a problem in fewer guesses, with fewer failed edits, and with less review than the same agent in Go, Rust, TypeScript, or Python. This repository is where that gets looked at instead of argued: the same problem, the same statement, the same judge, one language at a time.

The five hypotheses being measured are stated in [warp's design](https://github.com/warp-lang/warp/blob/main/docs/design.md) §7.

## How a run works

1. Pick a problem from `problems/` and a language from its `boilerplate/`.
2. Give a fresh subagent a copy of that boilerplate folder and the problem's `statement.md` — the statement verbatim, and nothing else.
3. Let it implement. It works in its own copy; the boilerplate in this repository is never edited.
4. Judge the result with `tools/run.py`, which runs the agent's folder against the problem's cases.

```
python tools/run.py two-sum go                       # judge problems/two-sum/boilerplate/go
python tools/run.py two-sum rust --dir path/to/agent  # judge a subagent's folder
```

The tool copies the folder to a temporary directory, builds it, and prints one line per case. It exits non-zero if any case fails, so a run is green or it is not.

## Layout

```
problems/
    two-sum/
        statement.md              what the agent is given, verbatim
        boilerplate/<language>/   the folder the agent starts from
        reference/<language>/     a correct solution; proves the cases are satisfiable
        cases/<name>/             input.txt and expected.txt, one directory per case
tools/run.py                      the judge
```

Every problem has the same shape, so adding a problem is copying a directory and filling it in. `problems/two-sum/boilerplate/README.md` lists the command that runs each language's folder.

A boilerplate folder parses the input, stubs the function under test, and prints the result; it does not solve the problem. A reference solution must pass every case. `python tools/run.py <problem> <language> --dir problems/<problem>/reference/<language>` is how that stays true.

## Status

One problem: `two-sum`, in Go, Rust, Python, and TypeScript. Warp has no compiler, so there is no `warp/` folder yet; it is added with the same shape as the others once a compiler accepts `.warp` files, which is why every comparison today is between existing languages.

## Contributing

Every change starts as an issue and lands as its own pull request that closes it. Read [AGENTS.md](AGENTS.md) before opening either.
