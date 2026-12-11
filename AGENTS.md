# AGENTS.md

Instructions for agents (and humans) working in the `agent-benchmarks` repository: the problems and boilerplate used to compare how agents implement the same task in different languages.

Read this file before you do anything else.

## The one rule everything else follows

**Every change gets its own issue and its own pull request, and the pull request must close the issue.**

That means:

1. **Find or file an issue first.** Search this repository's GitHub issues for one that already covers the work. If there is one, use it and say so. If there is not, open one before you write anything.
2. **One issue, one PR.** Do not bundle unrelated problems, fixes, or boilerplate into one PR.
3. **Every PR closes its issue.** Put `Closes #<issue-number>` on its own line in the PR description.
4. **Never push directly to `main`.**
5. **Do not merge your own PR** unless the owner explicitly asks for that specific merge.

## Issues

- **Where:** GitHub issues on this repository.
- **Title:** present tense, prefixed with its type: `FEAT: Add a Rust boilerplate folder for the matrix problem`. The eight types are defined once in [how the repositories work](https://github.com/warp-lang/warp/blob/main/docs/repositories.md) §7, and a type is also a label (`type/…`).
- **Body:** what the problem or boilerplate is for, and how a reviewer can tell it works.
- **Scope:** one problem, or one language's folder for one problem. Not both.

## Rules this repository adds

- **The statement is identical in every language.** A statement that mentions `cargo`, `tsc`, `go test`, or a file layout tilts the comparison. The only language-specific text in this repository is a boilerplate folder and the run command in `boilerplate/README.md`.
- **Boilerplate parses and prints; it does not solve.** A starter that already solves the problem measures nothing, and one that does not build measures the agent's ability to repair scaffolding. Both are bugs.
- **Boilerplate is never edited by a run.** A run copies the folder out. A PR that changes a boilerplate folder changes every past comparison and says so.
- **A case is a judge, not a hint.** Cases live under `cases/` and are never given to the agent.
- **Every case must be correct.** A problem ships a correct solution per language under `reference/`, and `python tools/run.py <problem> <language> --dir problems/<problem>/reference/<language>` must pass every case in every language before the problem lands. An expected answer nobody verified is worse than no case.
- **Never claim a check you did not run.** If you changed `tools/run.py` or a case, run it and paste the result.

## Pull requests

- **Title:** repeats the issue's type prefix.
- **Description:** `Closes #<n>`, what changed, and the command you ran with its output.
- **Size:** the smallest change that resolves the issue.

## Commits

Small, self-contained, and described by what they change.
