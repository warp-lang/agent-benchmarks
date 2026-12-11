# Expression

Read one arithmetic expression over integers, evaluate it, and print its value, or the position where it has none.

## Input

Standard input holds exactly one expression. Whitespace is exactly a space, a horizontal tab, a line feed, or a carriage return. It may appear before the expression, after it, and between any two of its parts; it may not appear inside a number.

## The expression

An expression is described by this grammar:

```
expression := unary (binary unary)*
unary      := "-" unary | power
power      := primary ("**" unary)?
primary    := number | "(" expression ")"
binary     := "+" | "-" | "*" | "/" | "%"
number     := one or more ASCII digits
```

- `-` in front of an operand negates it. It binds looser than `**` on its left, so `-2**2` is `-(2**2)` and `(-2)**2` is `4`.
- `**` binds tighter than every other operator and is right-associative, so `2**3**2` is `2**(3**2)`.
- `+` and `-` are one level, `*`, `/` and `%` the level above them, and each level is left-associative: `2-3-4` is `(2-3)-4`, `100/10/5` is `(100/10)/5`, and `20%7%3` is `(20%7)%3`.
- An operator may be followed by `-` or by a parenthesised expression, so `2*-3`, `3--2` and `2**-1` are expressions.
- `/` truncates towards zero, so `7/-2` is `-3` and `-7/2` is `-3`. `%` is the remainder that goes with it: `a % b` is `a - (a/b)*b`, so `-7%3` is `-1` and `7%-3` is `1`.
- `a**b` for `b` at least 0 is `a` multiplied by itself `b` times, and `a**0` is `1` for every `a`, including `0`. A `**` whose right operand is below 0 has no value.
- Two adjacent `*` characters are one `**`. A single `*` is multiplication, so `2*3` is `6`, `2**3` is `8`, and `2***3` is not an expression.
- A number is a decimal integer, and leading zeros mean nothing: `007` is `7`.
- There is no unary `+`: `+3` is not an expression.

## Output

An expression that has a value prints it on one line as a decimal integer, with `-` in front of a negative value.

An expression that has no value prints one line

```
error <offset>
```

and exits with status 0 like every other case. An offset is 1-based and counts every character of the input, whitespace included. The end of the input has a position too, the one a character appended to the end would have, so an empty input reports offset 1.

An expression has no value for one of two reasons.

- **It is not an expression.** The parts of the input are its numbers (maximal runs of digits), `**` where two `*` characters are adjacent, the single characters `( ) + - * / %`, and every other character that is not whitespace, alone. The reported offset is that of the first part that no expression continues with: the parts before it are the beginning of some expression's parts and the parts up to and including it are not. When the parts read so far are the beginning of some expression and the input ends before the expression does — a `(` with no `)`, an operator with no right operand, no expression at all — the offset is the end of the input.
- **It divides by zero or raises to a negative power.** `/` and `%` have no value when their right operand is zero, and `**` has no value when its right operand is below zero. The reported offset is that of the first character of the first such operator in evaluation order, where an operator's left operand is evaluated before its right operand and an operand is evaluated before the operator that consumes it. So `1/(0**-1)` reports the offset of the `**`, and `1/(2-2)+5/0` reports the offset of the first `/`.

An expression that is not an expression reports its offset first, even where a part of it would also divide by zero.

## Limits

- The input holds at most 2000 characters.
- Every number has at most 10 digits.
- A number, every value, and every intermediate value of an expression that has a value lie between -9223372036854775808 and 9223372036854775807, so 64-bit signed arithmetic is exact and no value wraps.
- At most 200 parentheses are open at once.
- Every character of the input is an ASCII character, so an offset counts the same whether it counts characters or bytes.
- Every case exits with status 0. A case whose output does not match is a failure.

## The code

`evaluate` in the starter is the function to implement. It receives the expression as text and returns `"value"` and the value, or `"error"` and the offset. `main` already reads the input and prints the answer.
