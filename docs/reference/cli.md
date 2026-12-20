[Jisp](../../README.md) / [Documentation](../README.md) / Reference

# Jisp CLI

[Run](#run-a-program) · [Check and format](#check-and-format) ·
[Schema](#generate-json-schema) · [Rust](#generate-and-check-rust) ·
[REPL and editor](#repl-and-editor)

Build from the repository root with `cargo build --locked -p jisp-cli`.
The examples below use `jisp` for the resulting binary. In a POSIX shell,
run `export PATH="$PWD/target/debug:$PATH"` from the root to use that name
for the rest of the session. Use `jisp <command> --help` for argument details.

## Run a program

```sh
jisp init my-app
(cd my-app && jisp run)
(cd my-app && jisp run ../examples/task-pipeline/main.lisp)
```

The first run prints `Hello from Jisp` from the generated `main.lisp`.
The second prints `42` from the [task pipeline](../../examples/task-pipeline/).

| Command | Behavior |
| --- | --- |
| `jisp init [directory]` | Create `jisp.toml` and `main.lisp`. Refuse to overwrite either file. |
| `jisp run [path]` | Type-check the module and evaluate its exported zero-argument `main`. The default path is the manifest entry. |
| `jisp lock [directory]` | Resolve the package entry and write a deterministic [lockfile](packages.md) for the dependencies in use. |

`init` and `lock` default to the current directory. `run` always reads a
quoted `entry = "..."` from `./jisp.toml`, even when a path overrides the
entry. If you see `read ./jisp.toml`, change into a package directory.
An explicit relative path is resolved from that directory.

## Check and format

```sh
jisp check --types examples/hello.lisp
jisp check --deps examples/task-pipeline/main.lisp
jisp fmt examples/hello.json
```

- `jisp check [--types] [--deps] <path>` parses, expands macros and lowers the
  module. Either flag also enables type checking. `--deps` prints resolved
  dependency paths in place of the success message.
- `jisp fmt [--check | --write] <path>` prints formatted source by default.
  `--check` fails if formatting would change the file. `--write` replaces
  the file. The formatter accepts `.lisp`, `.jisp`, `.json`, `.yaml` and
  `.yml`. The `.ws` reader has no formatter.

## Generate JSON Schema

- `jisp schema [output]` describes the language's core forms.
- `jisp export-schema [--type <type>] <path> <export> [output]` describes
  a JSON-compatible public value. Functions have no JSON representation.

Both print JSON unless given an output file. For a polymorphic export such
as `(export values (list))` in `values.lisp`, specify the concrete type with
`jisp export-schema --type "(list int)" values.lisp values`. See the
[schema tests](../../crates/jisp/tests/export_schema.rs) for generic variants.

## Generate and check Rust

```sh
jisp emit-rust examples/native.lisp
jisp native-check examples/native.lisp
```

`jisp emit-rust <path>` prints Rust tokens for the [native subset](native-rust.md).
`jisp native-check <path>` runs `cargo check --offline` in a temporary crate
and [maps compiler errors](../internals/diagnostics.md) back to Jisp source. Cargo needs
`indexmap` and `num-bigint` in its local cache. For use in another crate,
see [Rust embedding](../guides/embed-in-rust.md).

## REPL and editor

Start `jisp repl` and enter `(+ 40 2)` at the prompt. It prints `42`.
Follow the [language tour](../guides/language-tour.md) for a complete session.

`jisp repl [--state <file>]` reads one Lisp form per line. Definitions
(`def`, `defn`, `component`, `type` and `import`) persist across expressions.
`--state` also saves accepted definitions between sessions. `:reset` clears
both the session and its state file. Use `:help` or `:quit` at the prompt.

`jisp lsp` starts a language server over standard input and output. It supports
incremental UTF-16 edits, diagnostics, completion and hover for core and UI
forms, and go-to-definition for local and imported names. The server tracks
open documents in memory. See [protocol tests](../internals/testing.md#lsp-protocol-conformance)
for version handling and invalid edits.
