[Jisp](../../README.md) / [Documentation](../README.md) / Guides

# Jisp for Rust users

Read `(f x y)` as `f(x, y)`. Operators follow the same rule.
Try the Jisp expressions in the [REPL](../reference/cli.md#repl-and-editor).

## Expressions and functions

| Rust | Jisp |
| --- | --- |
| `2 + 3 * 4` | `(+ 2 (* 3 4))` |
| `x == 0` | `(= x 0)` |
| `if x > 0 { x } else { 0 }` | `(if (> x 0) x 0)` |
| `{ let x = 2; x + 1 }` | `(let (x 2) (+ x 1))` |
| `fn double(x: i64) -> i64 { x * 2 }` | `(defn double (x) (* x 2))` |
| `double(21)` | `(double 21)` |
| `\|x\| x * 2` | `(fn (x) (* x 2))` |

Jisp infers parameter and return types. An `int` holds a signed 64-bit
integer. Watch the sign of the [remainder](../reference/language.md#numbers).
`(% -5 2)` gives `1`, like `(-5_i64).rem_euclid(2)` in Rust.

## Collections

Start with `let xs = vec![2, 4, 6];` in Rust and `(def xs (list 2 4 6))`
in Jisp. Jisp's [list functions](../reference/standard-library.md#list)
produce their results immediately. When an operation takes a callback,
pass it first.

| Rust | Jisp |
| --- | --- |
| `xs.len()` | `(list.len xs)` |
| `xs.contains(&4)` | `(list.has xs 4)` |
| `xs.iter().any(\|&x\| x > 5)` | `(list.some (fn (x) (> x 5)) xs)` |
| `xs.iter().map(\|x\| x * 2).collect::<Vec<_>>()` | `(list.map (fn (x) (* x 2)) xs)` |
| `xs.iter().sum::<i64>()` | `(list.fold (fn (a x) (+ a x)) 0 xs)` |

For a value with known fields, use an [object](../reference/language.md#object-lookup).
`(. (obj "name" "Ada" "age" 37) "age")` reads the integer field.
For keys chosen at runtime, use a [map](../reference/language.md#maps)
with a single value type.

## Missing values

Rust's `xs.get(i)` returns an `Option<&T>`. Jisp's
[`list.get`](../reference/standard-library.md#listget) returns a
`result<T, str>`. Both examples below fall back to zero.

```rust
xs.get(i).copied().unwrap_or(0)
```

```lisp
(case (list.get xs i)
  ((ok value) value)
  ((err _) 0))
```

To propagate an error as you would with `?`, see
[`use` with `result.try`](../reference/standard-library.md#continue-on-success-with-use).
To run Jisp from a Rust application, see [Embed Jisp in Rust](embed-in-rust.md).
