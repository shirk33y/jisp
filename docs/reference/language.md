[Jisp](../../README.md) / [Documentation](../README.md) / Reference

# Language reference

A file contains definitions, imports and exports. When you run a program,
Jisp calls the exported `main` function with no arguments. For a first
example, follow [Getting started](../getting-started.md).

[Forms](#core-forms) · [Modules](#definitions-and-modules) ·
[Functions](#functions-and-calls) · [Types](#types) · [Data](#data) ·
[Numbers](#numbers) · [Maps](#maps) · [Patterns](#pattern-matching) ·
[Macros](#compile-time-macros)

See also [source formats](source-formats.md) and [built-in functions](standard-library.md).

## Core forms

In Lisp syntax, the first item in parentheses names the operation. For
example, `(+ 2 3)` adds two numbers. `(let (x 2 y 3) (+ x y))` binds names
for the body. `(if (> x 0) x 0)` evaluates only the selected branch.

- `def`, `defn`, `export`, `import`, `macro-import`, `type`, `component`
- `fn`, `let`, `do`, `if`, `case`, `use`
- `quote`, `quasiquote`, `unquote`, `unquote-splicing`, `macro` (alias `~`)
- `.`, `and`, `or`, `not`

Arguments evaluate left-to-right. Only `false` and `null` are falsey.
Put executable expressions inside a function or a definition.

## Definitions and modules

The following lines show individual form shapes in YAML notation. Wrap
multiple forms in a single flow sequence and separate them with commas.

```text
[def, private-name, value]
[defn, private-function, [parameter], body]
[export, public-name, value]
[export, existing-name]
[import, "std/list"]
[import, xs, "some/long/module"]
```

A directory module shares one namespace across its source files. Imports
use qualified names such as `tasks.weighted-total` in the
[task pipeline](../../examples/task-pipeline/main.lisp). See
[package resolution](packages.md#local-imports) for lookup order.

Definition names, type names, constructors, and import aliases must each be
unique within a module. Constructors share the value namespace with
definitions. Reusing one is a lowering error rather than a shadowing rule.

`defn` is top-level function-definition sugar. It accepts a name, parameter
list, and one or more body expressions, and lowers exactly as a private `def`
whose value is an `fn`. It adds no function or runtime semantics.

## Functions and calls

Functions are values and use lexical scope. Their parameters are inferred; a
definition may have a final rest binding introduced by `...`. The rest binding
is a list of the remaining arguments, including an empty list when no
arguments remain.

```lisp test=spec.variadic-function mode=run
(defn sum-rest (head ... tail)
  (+ head (list.fold + 0 tail)))

(export main
  (fn () (sum-rest 40 1 1)))
```

Calls evaluate the callee and arguments left to right. A typed function value
can be called directly, returned, or passed to a fixed-arity callback helper.
`str.cat`, `list.cat`, and `obj.cat` are prelude functions that are themselves
variadic; see [Standard library](standard-library.md) for their signatures.

## Types

Jisp infers types from the values you use. A type declaration lists the
possible constructors and the fields each one carries. The `response` type
below holds either an integer or an error string. [Native Rust](native-rust.md)
requires concrete layouts.

```yaml
[type, response,
  [ok, int],
  [err, str]]
```

Constructors and patterns use the same shape.

```lisp test=spec.case mode=run
(type response
  (ok int)
  (err str))

(export main
  (fn ()
    (case (ok 42)
      ((ok value) (str "ok: " ,(str.from value)))
      ((err message) (str "failed: " ,message)))))
```

## Errors as values

Use `case` to handle both branches of a `result`. To continue only on
success, combine `use` with `result.try`. The body of `use` becomes the
last argument of the call, a callback that receives the successful value.
See the [working example](standard-library.md#continue-on-success-with-use).

## Data

| Value | Example | When to use it |
| --- | --- | --- |
| [List](standard-library.md#list) | `(list 2 3 5)` | A sequence of items of one type |
| [Object](standard-library.md#obj) | `(obj "name" "Ada" "age" 37)` | Known fields with potentially different types |
| [Map](standard-library.md#map) | `(map "Ada" 37 "Jo" 42)` | Keys chosen at runtime with one value type |

`obj` takes alternating keys and values. Repeated static keys are errors
both in objects and in patterns. Raw `{}` syntax is reserved.

[UI components](../guides/build-a-ui.md) describe structural nodes. `ui.html` produces escaped
static HTML. Interactive applications use [`ui.app`](../guides/build-a-ui.md#update-driven-applications)
and pure views. A reducer may return the next state or a `ui.result` that
also declares commands and subscriptions. The [host](ui-effects.md) reconciles
those declarations and delivers results to the application.

## Numbers

Integers are signed 64-bit values. Integer arithmetic is checked: overflow is a
runtime error in the evaluator and must remain a compile-time or runtime error
in native backends. `/` is truncating integer division for integer operands.
`//` and `%` use Euclidean division and modulo. Division or modulo by zero is an
error. `i64::MIN / -1`, `i64::MIN // -1`, and `i64::MIN % -1` are overflow
errors.

BigInts are arbitrary-precision signed integers constructed explicitly with
`(bigint "...")`, where the string is a base-10 integer. Plain integer literals
remain checked `i64` literals. BigInts support `+`, `-`, `*`, `/`, `//`, `%`,
numeric comparisons, `math.abs`, `math.min`, and `math.max`. `/` truncates
toward zero, while `//` and `%` use Euclidean division and modulo. Division or
modulo by zero is an error. `math.pow` does not currently accept bigints.

Floats are IEEE-754 `f64` values. Float arithmetic follows host `f64`
semantics except that `/`, `//`, and `%` reject a zero divisor instead of
producing infinities or NaN from division by zero. Other invalid float
operations, such as `math.sqrt(-1.0)`, may produce NaN.

Numeric operations do not implicitly coerce between integers, bigints, and
floats. A numeric builtin receives operands of one numeric type. Mixed numeric
arguments are type errors in checked code and runtime errors in the interpreter.

NaN follows `f64` equality: it is not equal to itself. Structural equality does
not normalise or canonicalise NaN payloads.

```lisp test=spec.bigint mode=run
(export main
  (fn ()
    (+ (bigint "9223372036854775808") (bigint "4"))))
```

## Object lookup

`(. object key)` reads a field. If that field holds a function, call the
returned value in the usual way. There is no implicit receiver.

```lisp test=spec.object-lookup mode=run
(export main
  (fn ()
    (. (obj "name" "Ada") "name")))
```

## Maps

`obj` describes structural objects whose known keys are part of the inferred
row. Use `map` for runtime-sized homogeneous dictionaries:

```lisp test=spec.map mode=run
(export main
  (fn ()
    (case (map.get (map "primary" 40 "secondary" 2) "secondary")
      ((ok value) value)
      ((err _) 0))))
```

The source type is `(map str A)`. Native Rust uses
`indexmap::IndexMap<String, A>` for this shape. Dynamic object lookup on
heterogeneous closed rows is a type error unless the key is statically known. A
heterogeneous dynamic JSON value is not implicit in map or object lookup; if the
language needs that, it must be a future source-visible sum type consumed with
`case`.

Homogeneous closed objects can be converted explicitly to maps with
`obj.to-map` before using runtime-sized helpers such as `map.del`:

```lisp test=spec.obj-to-map mode=run
(export main
  (fn ()
    (let (scores (obj.to-map (obj "primary" 40 "secondary" 2)))
      (case (map.get (map.del scores "primary") "secondary")
        ((ok value) value)
        ((err _) 0)))))
```

## Equality and mutability

Equality is structural for data values. Functions and opaque native handles are
not comparable. Values are semantically immutable: every list/object/map update
returns a new value and leaves aliases to the input unchanged. The interpreter
currently copies the affected container; evaluators may later use COW and native
code may reuse unique allocations when observably equivalent.

## Pattern matching

`case` tries branches in order. A pattern can bind names for use in the
branch body. The wildcard `_` matches any value without binding a name.
For example, the following function returns the first score, or zero when
the list is empty.

```lisp test=language.first-score mode=run
(defn first-score (scores)
  (case (list.first scores)
    ((ok score) score)
    ((err _) 0)))

(export main (fn () (first-score (list 42 17))))
```

### Case alias patterns

`(as pattern name)` both applies `pattern` and binds `name` to the entire
matched value. It is transparent to exhaustiveness checking, so aliases do not
make a case less complete.

```lisp test=spec.case-alias mode=run
(type response
  (ok int)
  (err int))

(export main
  (fn ()
    (case (ok 7)
      ((as (ok value) whole)
        (case whole
          ((ok repeated) (+ value repeated))
          ((err _) 0)))
      ((err _) 0))))
```

### Case guards

Wrap a pattern in `(when pattern condition)` to evaluate a boolean condition
after its bindings are available. A guarded branch does not by itself establish
exhaustiveness: retain an unguarded branch for the remaining values.

```lisp test=spec.case-guard mode=run
(export main
  (fn ()
    (case 7
      ((when value (> value 10)) 1)
      (_ 2))))
```

### Case alternatives

`(or first second ...)` matches any alternative. Every alternative must bind
the same names, so the case body is valid regardless of which one matched.

```lisp test=spec.case-or mode=run
(type response
  (ok int)
  (pending int)
  (err int))

(export main
  (fn ()
    (case (pending 7)
      ((or (ok value) (pending value)) (+ value 1))
      ((err _) 0))))
```

### Case exhaustiveness and redundancy

The current checker is intentionally conservative and only proves coverage for
domains it can enumerate cheaply:

- closed algebraic data constructors, `bool`, and `null`;
- list lengths with irrefutable rest patterns;
- exact-length list patterns whose element type has a finite domain, such as
  `bool`, `null`, or a closed algebraic data type;
- object fields whose value type has a finite domain, including nested fields
  and products of up to 256 finite field combinations.

When a finite list or object product is incomplete, diagnostics name the
missing combinations, for example `list [false]` or
`object {active: false, visible: true}`. Open structural domains still use a
conservative generic missing-pattern message.

Guarded branches are type-checked but do not contribute new exhaustiveness
coverage, because the checker does not prove guard predicates. They can still
be reported as redundant when earlier unguarded branches already cover the
whole finite domain. Keep an unguarded fallback for the remaining values.

## Compile-time macros

A module can define an ordered, compile-time macro with `~` (or `macro`) around
one `fn`. Macro definitions are consumed before lowering: they do not create a
runtime value and must appear before their first use. Parameters receive raw
syntax nodes. The function body is exactly a `quote` or `quasiquote` template;
in a quasiquote, `,parameter` inserts one argument node and `,@rest` splices a
final `... rest` parameter.

```lisp test=spec.user-macro mode=run
(def unless
  (~ (fn (condition then otherwise)
       `(if ,condition ,otherwise ,then))))

(export main
  (fn ()
    (unless false 1 2)))
```

Macros can be used locally or imported explicitly at compile time with
`macro-import`. Imported macros are namespaced under the chosen alias and are
called as `alias.name`; ordinary runtime `import` does not import macro
bindings. The path-aware facade resolves `macro-import` before Core IR lowering,
so a raw `macro-import` that reaches the lowerer is an error.

```lisp
(macro-import m "macros.lisp")

(export main
  (fn ()
    (m.wrap 7)))
```

Macros cannot be exported; exporting a macro is an expansion error in every
source syntax. Transitive `macro-import` source files are tracked as module
dependencies, and transitive import cycles are rejected before expansion.
Template bindings introduced by `fn`, `let`, `use`, list-rest patterns,
aliases, and ordinary `case` pattern bindings are hygienic: each expansion gives
them a fresh internal name, while unquoted and spliced caller syntax keeps its
original spelling and scope. The macro body is not a general compile-time Jisp
evaluator; this keeps expansion deterministic and avoids a second prelude, IO,
and host capability contract. Future macro work needs sandboxing rules only if
a general compile-time evaluator is added.
The full design and future boundaries are recorded in
[template macros](../../.agents/plans/0010-user-macros.md) and
[macro hygiene](../../.agents/plans/0018-macro-hygiene.md).
