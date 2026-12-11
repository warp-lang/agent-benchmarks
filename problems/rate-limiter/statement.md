# Token bucket

Read a token bucket's settings and a stream of requests, and print which ones the bucket allows.

## Input

Standard input:

1. `capacity`, the most tokens the bucket can hold.
2. `num` and `den`, the bucket's refill rate in tokens per unit of time, separated by a single space: `num/den`.
3. `n`, the number of requests.
4. `n` lines, one timestamp each: the time, in whole units, at which a request arrives.

## Rules

- **The clock is the input.** The program must not read the system clock, sleep, or wait on anything, and a token-bucket, rate-limiting or timer library from the language or its standard library must not be used: the bucket is the thing being written. Every answer is a function of the numbers read, and the same input prints the same lines every time.
- The bucket holds between 0 and `capacity` tokens. It starts at time 0 holding `capacity` tokens.
- Tokens accrue continuously at `num/den` tokens per unit of time, and the bucket holds whatever has accrued by the time a request arrives, up to `capacity`; an accrual past `capacity` is lost.
- Accrual is exact, not rounded: a fraction of a token stays in the bucket and counts towards the next one. So at `1/3` tokens per unit, three units of time lend exactly one token however the requests are spaced, and a request one unit before the bucket's next whole token is denied.
- A request that arrives when the bucket holds at least one token is allowed and takes exactly one token out of it. A request that arrives when the bucket holds less than one token is denied, and the bucket keeps everything it holds.
- Time never goes backwards. A request whose timestamp is below a timestamp an earlier request carried is handled at the greatest timestamp seen so far: the bucket is never filled back to an earlier time, and such a request is decided on what the bucket holds at that greatest timestamp.
- A `capacity` of 0 holds nothing, so every request is denied. A `num` of 0 means the bucket never gains tokens.

## Output

One line per request, in the order the requests appear: `allowed` or `denied`.

## Limits

- `0 <= capacity <= 100000`
- `0 <= num <= 100000`
- `1 <= den <= 100000`
- `0 <= n <= 100000`
- Every timestamp is between 0 and 1000000000 inclusive.
- Every product in a case — `capacity * den`, and the difference of two timestamps times `num` — is below 2^53, so exact integer arithmetic needs no value wider than a 64-bit integer.
- Every case exits with status 0. A case whose output does not match is a failure.

## The code

`decide` in the starter is the function to implement. It receives the capacity, the rate as `num` and `den`, and the timestamps, and returns `"allowed"` or `"denied"` for each request in order. `main` already reads the input and prints the lines.
