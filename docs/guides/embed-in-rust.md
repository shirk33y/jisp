[Jisp](../../README.md) / [Documentation](../README.md) / Guides

# Embed Jisp in Rust

Choose `lisp_expr!` when you need one value and `lisp_file!` when you
want to call exported functions. Both macros check the Jisp source at
compile time and track its imports for Cargo rebuilds.

## Return a value

In a Rust crate next to your `jisp` checkout, add the following dependency
to `Cargo.toml`. Adjust the path if you keep the checkout elsewhere.

```toml
[dependencies]
jisp-macros = { path = "../jisp/crates/jisp-macros" }
```

Save the following as `src/expression.lisp`.

```lisp
(export main
  (fn ()
    (+ 40 2)))
```

Use the expression in `src/main.rs`. The macro resolves the path from the
directory containing `Cargo.toml`.

```rust
fn main() {
    let answer: i64 = jisp_macros::lisp_expr!("src/expression.lisp");
    println!("{answer}");
}
```

Run `cargo run` from your crate. It should print `42`.

## Call an exported function

For a working example with imports, open the
[downstream crate](../../crates/jisp-macros/tests/fixtures/downstream-embedding/).
Its [report](../../crates/jisp-macros/tests/fixtures/downstream-embedding/src/report.lisp)
imports [values](../../crates/jisp-macros/tests/fixtures/downstream-embedding/src/values.lisp)
and exports `report`. The macro generates Rust items at module scope.

```rust
jisp_macros::lisp_file!("src/report.lisp");

fn main() {
    assert_eq!(report().to_string(), "9223372036854775810");
}
```

The example crate uses the following manifest entries. The relative path
here is specific to its location inside the Jisp repository.

```toml
[dependencies]
jisp-macros = { path = "../../.." }
indexmap = "2"
num-bigint = "0.4"
```

Declare `num-bigint` directly for generated big integers and `indexmap` for
generated maps. See [native Rust support](../reference/native-rust.md)
for the full list of layouts and [troubleshooting](troubleshooting.md#trace-a-rust-build-error)
for compiler errors.
