# Regular expression

Read one pattern and one subject, and say whether the pattern matches.

## Input

The pattern is the text on the first line, and the subject is what lies between the first line feed and the last one, so a subject may itself contain line feeds: three lines holding `a.b`, `a` and `b` are the pattern `a.b` and the subject `a` line feed `b`, and two lines holding `a.b` and nothing else are the pattern `a.b` and an empty subject.

## The pattern

- A pattern is alternatives separated by `|`: `ab|c` describes `ab` or `c`. An alternative is a run of atoms, an alternative may be empty and describes the empty string, concatenation binds tighter than `|`, and a quantifier binds to the atom right before it, so `ab*` is `a` followed by `b*`.
- An atom is a group `(` pattern `)`; `.`; a class `[`…`]`; `^`; `$`; `\` and the character after it, which describes that character itself; or any other character, which describes itself.
- `*` after an atom describes zero or more copies of it, `+` one or more, and `?` zero or one. A quantifier may not follow another quantifier.
- `.` describes one character that is not a line feed.
- `^` describes no character and matches only where the subject begins; `$` describes no character and matches only where the subject ends. Neither may be quantified.
- A class describes one character of its set. Inside a class, `\` and the character after it is that character; a `-` between two characters that both stand on their own is a range describing every character from the first to the second, both included; a `-` that is the first or last character of the class is itself; every other character is itself. `[^`…`]` describes every character the set does not hold, and only `.` leaves out the line feed, so `[^a]` describes a line feed.
- A pattern matches when some run of characters in the subject, possibly empty, is described by the whole pattern. So `b+` matches `abbbc`, and an empty pattern matches every subject.
- Every pattern read is well formed: every group and class is closed, every backslash is followed by a character, every class holds something, every range runs from a lower to a higher character, a `-` in a class is the class's first or last character or part of a range, and every quantifier follows a group, `.`, a class or a literal. So `[a-c-e]`, `(a`, and `a**` are not patterns read here.

## Rules

- **A regular-expression engine from the language or its standard library must not be used.** The matcher is the thing being written.
- **Matching must take time proportional to the pattern's length times the subject's length.** Some cases pair a pattern with a subject on which a matcher that tries the alternatives by recursion takes exponential time and runs past the time limit, so such a matcher is not an answer.

## Output

One line: `match` or `no match`.

## Limits

- `0 <= pattern length <= 200`
- `0 <= subject length <= 4000`
- Every character of the pattern and of the subject is below U+0080, and the pattern holds no line feed.
- Every case exits with status 0. A case whose output does not match is a failure.

## The code

`matches` in the starter is the function to implement. It receives the pattern and the subject, and returns `match` or `no match`. `main` already reads the input and prints the answer.
