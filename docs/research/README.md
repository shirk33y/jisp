[Jisp](../../README.md) / [Documentation](../README.md) / Research

# Research and design notes

These reports record comparisons and proposals at the time of writing.
Check the [language reference](../reference/language.md) for current behavior
and the [roadmap](../roadmap.md) for priorities.

## Language and compiler design

- [Gleam](gleam.md) — type inference, pattern matching and diagnostics.
- [Rust Lisp implementations](rust-lisp-implementations.md) — embedding, sandboxing and modules.
- [JSON and YAML dialects](json-data-dialects.md) — proposals for data literals and symbol notation.
- [Memory safety](memory-safety.md) — audit scope and limits of the safety claim.
- [Ownership](ownership.md) — options for reducing copies of immutable values.

## Running Jisp in other environments

- [MAL and miniMAL](mal.md) — source formats and portable execution.
- [Interop architecture](interop.md) — process runners, components, native adapters and code generation.
- [Foreign functions](ffi.md) — design questions for a future ABI.
- [Valen](valen.md) — lessons from Rust interop and integration tests.
- [I/O and storage](io-storage.md) — filesystem models and access to host capabilities.

## User interface hosts

- [GPUI](gpui.md) — a GPU-rendered desktop adapter, shared session and proof of concept.

For implementation history, see the [design plans](../../.agents/plans/).
