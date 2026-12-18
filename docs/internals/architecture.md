[Jisp](../../README.md) / [Documentation](../README.md) / Internals

# Architecture

The [`jisp` facade](../../crates/jisp/src/lib.rs) coordinates the frontend for
the CLI, Rust callers and proc macros. [Language semantics](../reference/language.md) are
shared across all four source formats.

## Crates

### Frontend

| Stage | Crate | Responsibility |
| --- | --- | --- |
| Source model | [`jisp-core`](../../crates/jisp-core/) | Source files, spans, AST nodes, diagnostics, special forms and core schema |
| Reading | [Lisp](../../crates/jisp-syntax-lisp/), [`ws`](../../crates/jisp-syntax-ws/), [JSON](../../crates/jisp-syntax-json/), [YAML](../../crates/jisp-syntax-yaml/) | Normalize syntax through `SyntaxParser` into the same source-aware AST |
| Expansion | [`jisp-expand`](../../crates/jisp-expand/) | Expand quotes and template macros, track origins and remove compile-time forms |
| Lowering | [`jisp-ir`](../../crates/jisp-ir/) | Translate expanded nodes to syntax-independent Core IR |
| Inference | [`jisp-types`](../../crates/jisp-types/) | Unify types, apply prelude and import environments, and produce typed modules |

The facade resolves `macro-import` before expansion. For runtime imports it
builds the environments needed to check the lowered module. Its detailed APIs
retain source maps and expansion origins for [diagnostics](diagnostics.md).

### Execution and integration

- [`jisp-runtime`](../../crates/jisp-runtime/) provides reusable operations on
  numbers, strings and collections. [`jisp-eval`](../../crates/jisp-eval/)
  interprets Core IR with lexical environments and defines reference behavior.
- [`jisp-codegen-rust`](../../crates/jisp-codegen-rust/) classifies the layouts
  of a `TypedModule` and emits Rust with expression and item source mappings.
  The [native support matrix](../reference/native-rust.md) defines the accepted subset.
- [`jisp-macros`](../../crates/jisp-macros/) calls the facade and tracks files
  for Cargo. [Rust embedding](../guides/embed-in-rust.md) covers both macro entry points.
- [`jisp-cli`](../../crates/jisp-cli/) exposes the [command line](../reference/cli.md),
  including package workflows, the REPL and the language server.

### UI and hosts

- [`jisp-ui`](../../crates/jisp-ui/) compiles typed components to JUIR, the
  renderer-neutral [UI representation](ui-runtime.md#lowered-contract-and-host-status).
  Its structural executor supplies the reference tree for host tests.
- [`jisp-wasm`](../../crates/jisp-wasm/) exposes sessions, event dispatch and
  patches to the [playground host](../../playground/app.js). The host applies
  DOM changes and runs the [browser capabilities](../reference/ui-effects.md#playground-browser-provider).
- [`jisp-wit-check`](../../crates/jisp-wit-check/) generates Rust and C bindings
  from the [WIT contract](../../wit/jisp-ui-capabilities.wit).
  [`jisp-ui-capability-component`](../../crates/jisp-ui-capability-component/)
  implements a deterministic [test component](../reference/ui-effects.md#wit-boundary-prototype).

## Invariants

1. Parsers contain no language semantics beyond normalisation.
2. Features are implemented against Core IR, not separately per syntax.
3. Interpreter and codegen share frontend, IR, and runtime helpers.
4. The interpreter's internal `Value` is not the compiled language ABI.
5. Raw `{}` remains unsupported in canonical JSON and YAML unless a versioned
   source-dialect contract is accepted.
6. FFI is not implemented opportunistically; start with a written ABI design.

Checked facade operations retain the normalized Core IR for every resolved
import. `check`, `evaluate`, and `run_main` therefore use one imported module
graph for type inference and interpretation instead of reparsing imports during
evaluation. The native-import path reuses the same resolver cache while it
builds its prefixed typed module.

## Design reference

Gleam is the external reference for ADTs, inference, exhaustiveness,
diagnostics, and module loading. [The Gleam mapping](../research/gleam.md) tracks
the feature mapping and rationale. [The MAL report](../research/mal.md) covers the
separate portability and host-integration strategy. Both are references for
architecture and behavior, not sources of vendored code or a reason to redesign
Jisp surface syntax.
