#!/usr/bin/env python3
"""Run a problem's cases against one language's folder, or against every language.

    python tools/run.py two-sum go
    python tools/run.py two-sum rust --dir path/to/the/agent/folder
    python tools/run.py two-sum all

The folder is copied to a temporary directory before it is built, so judging
never leaves build output in the repository or in the agent's workspace.

A language whose toolchain is not installed is reported as skipped, with the
binary that was looked for, and the other languages still run: a sweep that
quietly measures fewer languages than it claims is worse than one that refuses
loudly. The exit code says which happened: 0 every case passed, 1 a case
failed, 2 a language could not run.
"""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

LANGUAGES = {
    "go": {
        "toolchain": "go",
        "build": ["go", "build", "-o", "out/app", "."],
        "run": ["out/app"],
    },
    "rust": {
        "toolchain": "cargo",
        "build": ["cargo", "build", "--release", "--quiet"],
        "run": ["target/release/run"],
    },
    "python": {
        "toolchain": sys.executable,
        "build": [],
        "run": [sys.executable, "main.py"],
    },
    "typescript": {
        "toolchain": "node",
        "build": [],
        "run": ["node", "src/main.ts"],
    },
}


def toolchain(language: str) -> str:
    """The binary a language cannot be judged without."""
    return LANGUAGES[language]["toolchain"]


def toolchain_missing(language: str) -> bool:
    return shutil.which(toolchain(language)) is None


def normalize(text: str) -> str:
    lines = [line.rstrip() for line in text.splitlines()]
    while lines and lines[-1] == "":
        lines.pop()
    return "\n".join(lines)


def resolve(folder: Path, command: list[str]) -> list[str]:
    """A relative executable is looked up in the folder, with or without .exe."""
    if len(command) != 1:
        return command
    relative = Path(command[0])
    if relative.is_absolute() or "/" in command[0] or "\\" in command[0]:
        for candidate in (folder / relative, folder / (command[0] + ".exe")):
            if candidate.is_file():
                return [str(candidate)]
    return command


def cases_for(problem: Path) -> list[Path]:
    cases_dir = problem / "cases"
    if not cases_dir.is_dir():
        raise SystemExit(f"{problem}: no cases/ directory")
    return sorted(path for path in cases_dir.iterdir() if (path / "input.txt").is_file())


def run_cases(language: str, folder: Path, cases: list[Path], timeout: float) -> tuple[int, int]:
    spec = LANGUAGES[language]
    if spec["build"]:
        try:
            build = subprocess.run(spec["build"], cwd=folder, capture_output=True, text=True)
        except OSError as error:
            print(f"BUILD FAILED  could not run {spec['build'][0]}: {error}")
            return 0, len(cases)
        if build.returncode != 0:
            print("BUILD FAILED")
            print((build.stdout + build.stderr).strip()[-4000:])
            return 0, len(cases)
    passed = 0
    for case in cases:
        expected_text = (case / "expected.txt").read_text(encoding="utf-8")
        stdin = (case / "input.txt").read_bytes()
        command = resolve(folder, spec["run"])
        started = time.perf_counter()
        try:
            proc = subprocess.run(
                command, cwd=folder, input=stdin, capture_output=True, timeout=timeout
            )
            code, output = proc.returncode, proc.stdout.decode("utf-8", "replace")
            note = proc.stderr.decode("utf-8", "replace").strip().splitlines()
            note = note[-1] if note else ""
        except subprocess.TimeoutExpired:
            code, output, note = 124, "", f"timed out after {timeout:g}s"
        except OSError as error:
            code, output, note = 127, "", f"could not run {command[0]}: {error}"
        elapsed = time.perf_counter() - started
        ok = code == 0 and normalize(output) == normalize(expected_text)
        passed += ok
        print(f"{'PASS' if ok else 'FAIL'}  {case.name:<20} {elapsed:6.3f}s")
        if not ok:
            print(f"      exit {code}" + (f": {note}" if note else ""))
            print(f"      expected {normalize(expected_text)!r}")
            print(f"      got      {normalize(output)!r}")
    return passed, len(cases)


def judge(language: str, source: Path, cases: list[Path], timeout: float) -> tuple[int, int]:
    with tempfile.TemporaryDirectory(prefix="bench-") as temporary:
        folder = Path(temporary) / language
        shutil.copytree(source, folder, ignore=shutil.ignore_patterns("out", "target", "node_modules"))
        return run_cases(language, folder, cases, timeout)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Judge one folder against one problem's cases.",
        epilog=(
            "Exit codes: 0 every case passed; 1 a case failed; 2 a language's toolchain is "
            "missing, and the other languages were still judged."
        ),
    )
    parser.add_argument("problem")
    parser.add_argument(
        "language",
        nargs="+",
        choices=sorted(LANGUAGES) + ["all"],
        metavar="language",
        help="one language, several, or `all`",
    )
    parser.add_argument("--dir", help="the folder to judge (default: the problem's boilerplate folder)")
    parser.add_argument("--timeout", type=float, default=10.0, help="seconds per case (default: 10)")
    args = parser.parse_args(argv)

    problem = ROOT / "problems" / args.problem
    if not problem.is_dir():
        raise SystemExit(f"no problem named {args.problem!r}")
    cases = cases_for(problem)
    if not cases:
        raise SystemExit(f"{problem}: cases/ is empty")

    languages = sorted(LANGUAGES) if "all" in args.language else list(dict.fromkeys(args.language))
    if args.dir and len(languages) > 1:
        raise SystemExit("--dir judges one folder, so name one language with it")

    missing = [language for language in languages if toolchain_missing(language)]
    present = [language for language in languages if language not in missing]
    if len(languages) > 1:
        for language in languages:
            state = "SKIP   " if language in missing else "present"
            print(f"{state}  {language:<12} {toolchain(language)}")
        print()

    failed = False
    for language in present:
        source = Path(args.dir) if args.dir else problem / "boilerplate" / language
        if not source.is_dir():
            raise SystemExit(f"{source}: no such folder")
        passed, total = judge(language, source, cases, args.timeout)
        failed |= passed != total
        print(f"\n{passed}/{total} cases passed in {language} ({source})")

    if missing and present:
        print()
    for language in missing:
        print(
            f"{language}: skipped, the toolchain `{toolchain(language)}` is not on PATH, "
            "so no case was judged"
        )

    if failed:
        return 1
    return 2 if missing else 0


if __name__ == "__main__":
    sys.exit(main())
