# Collection toolbox

[`main.lisp`](main.lisp) maps `(1, 2)` to `(2, 3)` and appends `3`.
The updated list sums to `8`. Looking up `"third"` in the updated map adds
`7`, so `main` returns `15`. Both original collections remain unchanged.

Two files illustrate different [native limits](../../docs/reference/native-rust.md).

- [`unsupported.lisp`](unsupported.lisp) uses a dynamic key on a heterogeneous
  closed object. Type checking rejects the lookup.
- [`open-row.lisp`](open-row.lisp) runs in the interpreter, but native
  code generation rejects the generic function's polymorphic layout.
