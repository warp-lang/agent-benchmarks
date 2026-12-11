# Minimal diff

Read two line lists and print the smallest edit script that turns the first into the second.

## Input

Standard input:

1. `n`, the number of lines in the first list.
2. `n` lines, the first list's lines.
3. `m`, the number of lines in the second list.
4. `m` lines, the second list's lines.

A line is what lies between two line feeds, so a line may be empty: a text that ends with a line feed has an empty last line, and a text that does not has no such line. The input gives the list directly, so an empty list and a list of one empty line are different. A line holds only characters from space (0x20) through `~` (0x7E), and a line that is not empty does not end with a space, so a line may start with spaces.

## Rules

- An edit script is a sequence of operations, each one of:
  - `=`, keeping the first list's next line, which must equal the second list's next line; both lists advance by one.
  - `-`, deleting the first list's next line; the first list advances by one.
  - `+`, inserting the second list's next line before the first list's next line; the second list advances by one.

  Running the operations in order from the start of both lists turns the first list into the second, and uses every line of each.
- A script is minimal when no script uses fewer `-` and `+` operations. Every minimal script for one pair of lists has the same number of lines.
- Among the minimal scripts, the one to print is the smallest read line by line, where `=` is smaller than `-` and `-` is smaller than `+`. Reading both lists from the start, that means: keep the next lines whenever they are equal; otherwise delete the first list's next line when the rest of the lists still needs the fewest edits without it, and insert the second list's next line otherwise.
- **A diff, sequence-alignment or longest-common-subsequence routine from the language, its standard library, or a package must not be used.** The script is the thing being written.

## Output

One line per operation: the marker, a single space, and the line's text. The text of an empty line is empty, so that line ends with the space. When both lists are empty the script has no operations and the output is empty.

## Limits

- `0 <= n <= 1000`
- `0 <= m <= 1000`
- Every case exits with status 0. A case whose output does not match is a failure.

## The code

`diff` in the starter is the function to implement. It receives the two line lists, and returns the operations as marker and line pairs. `main` already reads the input and prints the result.
