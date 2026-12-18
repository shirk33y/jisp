[Jisp](../../README.md) / [Documentation](../README.md) / Reference

# Source formats

## Equivalent source syntaxes

- `.json`: canonical interchange syntax.
- `.yaml`/`.yml`: restricted flow-style YAML-like syntax. Plain scalars are
  symbols; quoted scalars are strings.
- `.lisp`/`.jisp`: conventional S-expression syntax.
- `.ws`: indentation-based syntax equivalent to Lisp forms.

All four readers produce the same syntax tree.

## One program in four formats

[`hello.lisp`](../../examples/hello.lisp) exports a zero-argument function named
`main`. Each version prints `Hello from Jisp!`. In a Lisp `str` form, a
comma evaluates the following expression.

```lisp test=readme.hello-lisp mode=run
(export main
  (fn ()
    (str "Hello from " ,"Jisp" "!")))
```

In [`ws`](#indentation-based-ws), two spaces introduce a nested form.

```ws test=readme.hello-ws mode=run
export main
  fn ()
    str "Hello from " ,"Jisp" "!"
```

In [canonical JSON](../../examples/hello.json), ordinary strings name symbols.
Use `["str", "text"]` for literal text.

```json test=readme.hello-json mode=run
[
  ["export", "main",
    ["fn", [],
      ["str", "Hello from ", "Jisp", "!"]]]
]
```

In [flow-style YAML](../../examples/hello.yaml), unquoted names are symbols and
quoted strings are literals.

```yaml test=readme.hello-yaml mode=run
[
  [export, main,
    [fn, [],
      [str, "Hello from ", "Jisp", "!"]]]
]
```

## Indentation-based `ws`

`ws` uses two-space indentation to express nested forms. A multi-token line is a
form. A one-token line without children is a value; a one-token line with
children is a form headed by that value. A line whose first token is exactly
`...` appends the remaining tokens to the immediate parent form at that source
position:

```ws
call-this a b
  ... c d
  foo 123
  ... e f
```

This reads as `(call-this a b c d (foo 123) e f)`. The `...` marker is only a
layout marker as the first token of a layout line. Inside explicit `(...)`
tokens, or after another token such as `(a b ... rest)`, it remains an ordinary
Jisp symbol suitable for rest parameters and patterns. Explicit `(...)` islands
must close on the same physical line.

Use parentheses to call a function with no arguments. A line containing
only `answer` would return the function itself.

```ws test=syntax.call-answer mode=run
def answer
  fn ()
    + 40 2

export main
  fn ()
    (answer)
```

Nested call trees use child lines:

```ws
def normalized-name
  fn (user)
    str.replace
      str.lower (. user "name")
      " "
      "-"
```

This is equivalent to:

```lisp
(def normalized-name
  (fn (user)
    (str.replace
      (str.lower (. user "name"))
      " "
      "-")))
```

Flat object arguments need explicit continuation when they are split across
lines:

```ws
obj
  ... "kind" "user"
  ... "slug"
  normalized-name user
  ... "active" true
```

This is equivalent to:

```lisp
(obj
  "kind" "user"
  "slug" (normalized-name user)
  "active" true)
```

A single-token child line is a value unless it has children. Use explicit Lisp
islands for dense parameter lists, rest markers, and calls-as-values:

```ws
def prepend-all
  fn (head ... tail)
    list.prepend head tail

def call-adder
  fn ()
    (make-adder 10)
      32
```

## Canonical JSON

```text
"name"                       symbol
["str", "name"]             string
["f", "x"]                  call
["list", 1, 2]              list value
["obj", ["str", "x"], 1]   object value
["quote", form]             unevaluated syntax
["`", form]                 quasiquote
[",", expr]                 unquote
[",@", expr]                unquote-splicing
```

`["str", ...]` concatenates literal fragments. Nested unquote evaluates an
expression that must produce a string.

See [language rules](language.md) and [the formatter](cli.md#check-and-format).
