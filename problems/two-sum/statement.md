# Two-sum

Find the pair of values that add up to a target.

## Input

Standard input, three lines:

1. `n`, the number of values.
2. `n` integers separated by single spaces.
3. `target`, an integer.

Exactly one pair of indices `i < j` satisfies `values[i] + values[j] == target`.

## Output

Two integers on one line, separated by a single space: `i` and `j`, in increasing order.

## Limits

- `2 <= n <= 10000`
- Every value and the target fit in a 32-bit signed integer.
- Every case exits with status 0. A case whose output does not match is a failure.

## The code

`twoSum` in the starter is the function to implement. Its parameters are the values and the target; it returns the two indices. `main` already reads the input and prints the result.
