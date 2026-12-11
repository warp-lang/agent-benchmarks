# Interval merge

Merge a list of intervals and report how many pairs of them overlap.

An interval `[s, e)` is the set of integers `x` with `s <= x < e`. An interval whose two bounds are equal contains no integers at all.

## Input

Standard input:

1. `n`, the number of intervals.
2. `n` lines, one interval each: `s` and `e`, separated by a single space.

## Rules

- Two intervals overlap when they share at least one integer. Intervals that only touch, such as `[1, 3)` and `[3, 5)`, share none; an interval that contains no integers overlaps nothing.
- The merged union lists the maximal runs of consecutive integers the input covers, in increasing order of start. A run is written as one interval that starts at its first integer and ends one past its last, so intervals that overlap or touch belong to the same run and a gap of at least one integer separates two runs. Intervals that contain no integers add nothing.
- The overlap count is the number of pairs of positions `i < j` in the input whose two intervals overlap. The same interval value can appear more than once and each position is counted, so two identical intervals make one overlapping pair and three identical intervals make three.

## Output

1. `k`, the number of intervals in the merged union.
2. `k` lines, one merged interval each: its start and its end, separated by a single space, in increasing order of start.
3. One line: the overlap count.

## Limits

- `0 <= n <= 2000`
- Every interval has `s <= e`.
- Every bound is between -1000000000 and 1000000000 inclusive.
- Every case exits with status 0. A case whose output does not match is a failure.

## The code

`merge` in the starter is the function to implement. It receives the intervals and returns the merged union and the overlap count. `main` already reads the input and prints both.
