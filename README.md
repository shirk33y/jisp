<!-- project-index-summary: Jisp is an experimental Lisp for JSON-shaped data, with type inference, an interpreter and a Rust backend. -->

# Jisp

Jisp is an experimental Lisp for working with JSON-shaped data. Write a
transformation, check its types and run it in the interpreter. You can also
compile a [subset of Jisp](docs/reference/native-rust.md) into a Rust crate.

[Get started](docs/getting-started.md) · [Language tour](docs/guides/language-tour.md) ·
[Documentation](docs/README.md) ·
[Examples](examples/README.md) · [UI playground](https://shirk33y.github.io/jisp/)

## A first example

Which requests returned server errors? Given a list of HTTP status codes,
this program keeps the 5xx responses and returns `[503, 500]`.

```lisp test=readme.server-errors mode=run
(defn server-error (code)
  (and (>= code 500) (< code 600)))

(export main
  (fn ()
    (list.filter server-error (list 200 503 404 500))))
```

You can write the same operations in [four source formats](docs/reference/source-formats.md).
They share one type checker and interpreter.

## Quick start

From a checkout with Rust and Cargo installed, run these commands in a
POSIX shell. Choose a fresh directory name for `demo`.

```sh
cargo build --locked -p jisp-cli
./target/debug/jisp init demo
(cd demo && ../target/debug/jisp run)
```

You should see `Hello from Jisp`. Replace the contents of `demo/main.lisp`
with the example above and run the last command again.
[Continue the tutorial](docs/getting-started.md#count-the-errors) to count
the errors and see how type checking catches a mistake.

## Explore Jisp

- [CLI](docs/reference/cli.md) and [standard library](docs/reference/standard-library.md)
- [Call Jisp from Rust](docs/guides/embed-in-rust.md)
- [Render HTML or build an interactive counter](docs/guides/build-a-ui.md)
- [Roadmap](docs/roadmap.md) and [contributing](CONTRIBUTING.md)

Jisp is pre-1.0. See the [compatibility policy](docs/reference/compatibility.md)
before depending on generated Rust or package formats.

Licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE).
