# Jisp examples

Follow the [quick start](../README.md#quick-start) to build the CLI and
create `demo/`. From the repository root, try a program with an import.

```sh
./target/debug/jisp check --deps examples/task-pipeline/main.lisp
(cd demo && ../target/debug/jisp run ../examples/task-pipeline/main.lisp)
./target/debug/jisp emit-rust examples/task-pipeline/main.lisp
```

The first command lists the imported [tasks module](task-pipeline/tasks.lisp).
The second prints `42`. The last prints generated Rust. See the
[CLI guide](../docs/reference/cli.md) for the package requirement and `native-check`.

## Single files

| Start with | What to look for |
| --- | --- |
| [Hello in Lisp](hello.lisp), [JSON](hello.json) or [YAML](hello.yaml) | String literals and an exported `main`. The [source formats guide](../docs/reference/source-formats.md) also shows `ws`. |
| [Object helpers](object_helpers.lisp) | Immutable updates, deletion and key enumeration. |
| [Native code generation](native.lisp) | List and object patterns, string helpers and nested calls. |
| [UI components](ui_components.lisp) | Render a list as escaped HTML through the interpreter. |
| [Button data](ui_button.lisp) | A plain structural object used for code generation, without component rendering. |

## Interpreter and Rust examples

The [integration suite](../crates/jisp-macros/tests/native_examples.rs)
compares each `main.lisp` below with its compiled Rust counterpart.

| Example | Focus | Result |
| --- | --- | ---: |
| [Task pipeline](task-pipeline/) | Imports, folding and a named result type | `42` |
| [Pricing rules](pricing-rules/) | Variadic prices and a discount | `0` |
| [Rust embedded report](rust-embedded-report/) | Callbacks and a report result | `42` |
| [Macro normalizer](macro-normalizer/) | Hygienic template expansion | `42` |
| [Collection toolbox](collection-toolbox/) | Immutable lists and maps | `15` |

To explore [native rejections](../docs/reference/native-rust.md#rejections-and-diagnostics),
compare the [generic row function](collection-toolbox/open-row.lisp) with
the [heterogeneous lookup](collection-toolbox/unsupported.lisp).
