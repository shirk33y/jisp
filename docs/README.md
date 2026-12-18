# Jisp documentation

[Quick start](../README.md#quick-start) · [Examples](../examples/README.md) ·
[CLI reference](CLI.md) · [UI playground](https://shirk33y.github.io/jisp/)

## Write and run Jisp

| Task | Start here |
| --- | --- |
| Choose a syntax or understand a language rule | [Language specification](SPEC.md), [`ws` indentation](SPEC.md#indentation-based-ws), [canonical JSON](SPEC.md#canonical-json) |
| Look up a function or its types | [Standard library](STDLIB.md) and [runnable examples](STDLIB.md#runnable-examples) |
| Run a program, start the REPL or configure an editor | [CLI](CLI.md) |
| Resolve imports and lock dependencies offline | [Packages](PACKAGES.md) |
| Trace an error to its source | [Diagnostics](DIAGNOSTICS.md) |

## Embed in Rust

- [Rust embedding](RUST_EMBEDDING.md) shows how to compile a file into Rust
  items or an expression and which dependencies the consuming crate needs.
- [Native Rust subset](NATIVE.md) lists supported layouts and intentional
  rejections. The [integration inventory](native-support.json) covers helpers
  and ABI tests. The [portable inventory](portable-native-support.json)
  classifies complete test programs.
- [Stability and compatibility](STABILITY.md) covers upgrades, changes to
  generated code and release notes.

## Build a UI

- Start with [components and elements](UI.md) and the
  [static HTML example](../examples/ui_components.lisp).
- Add [state and event handlers](UI.md#update-driven-applications), then
  [commands and subscriptions](UI_EFFECTS.md).
- Compare the [browser provider](UI_EFFECTS.md#playground-browser-provider)
  with the [WIT prototype](UI_EFFECTS.md#wit-boundary-prototype).
  [Portable UI tests](TESTING.md#portable-ui-scenarios) exercise reducers
  and resource declarations without a browser.

## Work on the implementation

- [Architecture](ARCHITECTURE.md) maps the frontend, runtime and hosts to
  their crates. [Testing](TESTING.md) covers local checks and CI.
- [Contributor workflow](../AGENTS.md) and [agent handoff](AGENT_HANDOFF.md)
  describe repository conventions and where to resume work.
- The [roadmap](../ROADMAP.md) sets direction. [TODO](../TODO.md) orders
  unfinished implementation work.

Keep each rule in the document that owns it. Link to that document from
other pages. Follow the [documentation test convention](TESTING.md#documentation-examples)
for runnable examples.

## Research and design history

These notes explain design decisions and proposals. For implemented behavior,
use the specification and reference pages above.

- **Compiler design** — [Gleam mapping](research/GLEAM.md),
  [Rust Lisp implementations](research/RUST_LISP_IMPLEMENTATIONS.md),
  [JSON and YAML dialects](research/JSON_DATA_DIALECTS.md).
- **Memory** — [memory safety audit](research/MEMORY_SAFETY.md),
  [ownership and allocation strategies](research/OWNERSHIP_QUEST.md).
- **Host integration** — [MAL and multi-host execution](research/MAL.md),
  [interop architecture](research/INTEROP.md), [Valen review](research/VALEN.md),
  [I/O and storage](research/IO_STORAGE.md), [deferred FFI design](FFI_FUTURE.md).
- **Implementation plans** — [all plans](../.agents/plans/),
  [portable UI runtime](../.agents/plans/0019-compiled-portable-ui-runtime.md),
  [indentation reader](../.agents/plans/0023-indentation-reader-syntax-evaluation.md),
  [post-P2 priorities](../.agents/plans/0022-non-toy-project-plan.md),
  [native conformance](../.agents/plans/0024-native-conformance-and-examples.md).
