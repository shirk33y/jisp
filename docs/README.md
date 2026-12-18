[Jisp](../README.md) / Documentation

# Jisp documentation

- [Take the language tour](guides/language-tour.md) — try short expressions in the REPL and compare results.
- [Write your first program](getting-started.md) — create a package, filter HTTP responses and catch a type error.
- [Coming from Rust?](guides/jisp-for-rust-users.md) Compare expressions, collections and error handling side by side.
- [Try the UI playground](https://shirk33y.github.io/jisp/) in your browser without installing Rust.

## Guides

- [Build a UI](guides/build-a-ui.md) — render a task list and test a counter.
- [Embed Jisp in Rust](guides/embed-in-rust.md) — call a function or evaluate an expression.
- [Troubleshoot a program](guides/troubleshooting.md) — locate a failing import, type error or native build issue.
- [Browse examples](../examples/README.md) — compare the interpreter and compiled output.

## Reference

| Topic | Pages |
| --- | --- |
| Writing Jisp | [Language](reference/language.md) · [Source formats](reference/source-formats.md) · [Standard library](reference/standard-library.md) |
| Project tools | [CLI and REPL](reference/cli.md) · [Packages and dependencies](reference/packages.md) |
| Interactive apps | [Elements and directives](guides/build-a-ui.md#explicit-directives) · [Commands and subscriptions](reference/ui-effects.md) |
| Rust integration | [Native support](reference/native-rust.md) · [Compatibility](reference/compatibility.md) |

## Working on Jisp

Start with [Contributing](../CONTRIBUTING.md) and the [roadmap](roadmap.md).
For implementation details, see [architecture](internals/architecture.md),
[diagnostics](internals/diagnostics.md), the [UI runtime](internals/ui-runtime.md)
and [testing](internals/testing.md).

[Research notes](research/README.md) collect design comparisons and proposals.
