<!-- project-index-summary: Jisp is an experimental, statically oriented Lisp for JSON-shaped programs. Four source formats share one interpreter and a Rust backend. -->

# Jisp

Jisp is an experimental, statically oriented Lisp for JSON-shaped programs.
Write immutable transformations in Lisp, indentation-based `ws`, canonical JSON
or a restricted YAML syntax. All four use the same type checker and interpreter.
You can also [embed a subset in Rust](docs/RUST_EMBEDDING.md).

[Documentation](docs/README.md) · [Examples](examples/README.md) ·
[UI playground](https://shirk33y.github.io/jisp/) · [Roadmap](ROADMAP.md)

## Quick start

With Rust and Cargo installed, run these commands from the repository root
in a POSIX shell. They build the CLI, check the example and create a local
package in a fresh `demo/` directory.

```sh
cargo build --locked -p jisp-cli
./target/debug/jisp check --types examples/hello.lisp
./target/debug/jisp init demo
(cd demo && ../target/debug/jisp run ../examples/hello.lisp)
```

The last command prints `Hello from Jisp!`. Run it from inside the package
because [`jisp run`](docs/CLI.md#run-a-program) currently reads `jisp.toml`
even with an explicit file path. For an interactive session, run
`./target/debug/jisp repl` from the repository root.

## One program in four formats

[`hello.lisp`](examples/hello.lisp) exports a zero-argument function named
`main`. Inside `str`, a comma evaluates the following expression.

```lisp test=readme.hello-lisp mode=run
(export main
  (fn ()
    (str "Hello from " ,"Jisp" "!")))
```

In [`ws`](docs/SPEC.md#indentation-based-ws), two spaces introduce a nested form.

```ws
export main
  fn ()
    str "Hello from " ,"Jisp" "!"
```

In [canonical JSON](examples/hello.json), ordinary strings name symbols.
Use `["str", "text"]` for literal text.

```json test=readme.hello-json mode=run
[
  ["export", "main",
    ["fn", [],
      ["str", "Hello from ", "Jisp", "!"]]]
]
```

In [flow-style YAML](examples/hello.yaml), unquoted names are symbols and
quoted strings are literals.

```yaml test=readme.hello-yaml mode=run
[
  [export, main,
    [fn, [],
      [str, "Hello from ", "Jisp", "!"]]]
]
```

## Where to go next

- **Write a program.** Start with the [language specification](docs/SPEC.md)
  and [standard library](docs/STDLIB.md). Use the [CLI](docs/CLI.md) to check
  types, inspect imports, format files or generate schemas.
- **Generate Rust.** The interpreter defines the reference behavior.
  [Native code generation](docs/NATIVE.md) requires concrete types and rejects
  unsupported layouts. Try `./target/debug/jisp emit-rust examples/native.lisp`.
- **Build a UI.** [Components](docs/UI.md) can render static HTML or run in
  the browser with [commands and subscriptions](docs/UI_EFFECTS.md).
- **Contribute.** Read the [workflow](AGENTS.md), [architecture](docs/ARCHITECTURE.md)
  and [test instructions](docs/TESTING.md). [TODO](TODO.md) lists open work.
