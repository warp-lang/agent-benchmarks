# LRU cache

A cache with a fixed capacity that gives up its least recently used entry when a new key has to be stored and the cache is full. Read a trace of operations, then report what each lookup returned and what was still stored at the end.

## Input

Standard input:

1. `capacity`, the maximum number of entries the cache holds.
2. `n`, the number of operations.
3. `n` lines, one operation each, in the order they happen:
   - `put <key> <value>` stores `value` under `key`.
   - `get <key>` looks up `key`.

A key is a non-empty run of letters and digits. A value is between 0 and 1000000000 inclusive.

## Rules

- The cache starts empty.
- `get` of a stored key returns its value and makes that entry the most recently used one.
- `get` of a key that is not stored returns `-1` and leaves the cache unchanged.
- `put` of a key that is already stored replaces its value and makes that entry the most recently used one. The cache keeps the same size.
- `put` of a key that is not stored adds it as the most recently used entry. If the cache already holds `capacity` entries, the least recently used of them is removed first.
- A capacity of 0 holds nothing: every `put` is discarded and every `get` returns `-1`.
- A key that was removed can be stored again later, as a new entry.

## Output

One line per `get`, in the order the operations appear: the value that lookup returned, or `-1` when the key was not stored.

After the last lookup, one line per entry still stored, least recently used first, each as `<key> <value>`: the key, a single space, the value. If no entry is stored at the end, print one line: `empty`.

## Limits

- `0 <= capacity <= 10000`
- `0 <= n <= 100000`
- Every value is between 0 and 1000000000 inclusive.
- Every case exits with status 0. A case whose output does not match is a failure.

## The code

`lru` in the starter is the function to implement. It receives the capacity and the operations, and returns every `get` result in order, then the surviving entries least recently used first. `main` already reads the input and prints the result.
