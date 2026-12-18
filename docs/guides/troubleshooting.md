[Jisp](../../README.md) / [Documentation](../README.md) / Guides

# Troubleshoot a program

Run `jisp check --types <path>` first. From the repository root, use
`./target/debug/jisp` if you followed the [quick start](../../README.md#quick-start).

| Symptom | What to check |
| --- | --- |
| `read ./jisp.toml` | Run the command from a package directory, even when passing a file. See [running a program](../reference/cli.md#run-a-program). |
| `main` missing or invalid | Export a function with zero parameters, for example `(export main (fn () 42))`. |
| An import picks up the wrong module | Use `jisp check --deps <path>`. A sibling file can shadow a [package dependency](../reference/packages.md#local-imports). |
| `JISP-TYPE` | Follow the file and range in the diagnostic. Check argument types against the [standard library](../reference/standard-library.md). |
| `JISP-RUNTIME` | Read the evaluation frames. Check for division by zero or integer overflow. |
| A macro points to generated code | Follow the `expanded from here` labels to the call site. |
| The interpreter succeeds but `native-check` fails | Check [supported layouts](../reference/native-rust.md). Offline Cargo also needs the generated dependencies in its cache. |
| `fmt` rejects a `.ws` file | The indentation reader works with `check` and `run`. The formatter has no `ws` support. |

## Read a type error

Suppose `main.lisp` contains this invalid program.

```lisp
(export main
  (fn ()
    (+ 1 true)))
```

`jisp check --types main.lisp` reports `JISP-TYPE` at line 3, column 5.
The message about an overload of `+` means that none of its supported
argument pairs fits an integer and a boolean. Change `true` to `2` and
the function returns `3`.

## Trace a Rust build error

Run `jisp native-check <path>` on the same Jisp file you passed to
the macro. For a `JISP-RUST` error, start with the highlighted Jisp
expression. Additional labels can identify another expression involved
in the same error. See [how diagnostics are mapped](../internals/diagnostics.md).
