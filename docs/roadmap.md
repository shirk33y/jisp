[Jisp](../README.md) / [Documentation](README.md) / Roadmap

# Roadmap

The current priority is to check that the interpreter and generated Rust
agree on programs both can run. This page lists open work in priority
order. See [native support](reference/native-rust.md) for what works now.

## Next

1. **Isolate native test cases.** Some portable fixtures define generic
   helpers that prevent compilation of the whole module. Add smaller examples
   with concrete types. Keep the existing rejection tests for generic code.
2. **Compare results across backends.** Cover collection bounds, callback
   failures, immutable updates and numeric edge cases. Keep the
   [two inventories](internals/testing.md#native-conformance) consistent
   with the tests they describe.
3. **Improve diagnostics.** Reproduce reported package, editor and source
   errors. Keep offline resolution deterministic and preserve the behavior
   of incremental edits.

## Future work

- **Pattern matching.** Extend [coverage checks](reference/language.md#case-exhaustiveness-and-redundancy)
  to combinations of nested patterns beyond the current finite domains.
- **Structural types.** Design source types and concrete Rust layouts for
  open rows and dynamic access to heterogeneous objects. Use
  [maps](reference/language.md#maps) for homogeneous dictionaries today.
- **UI hosts.** Specify how a native renderer, utility styles and server
  delivery would work. Validate each against the [UI runtime](internals/ui-runtime.md).
- **Tools.** Keep schema generation, formatting, the REPL, editor support
  and package loading consistent with the shared module system.

## Intentionally deferred

| Proposal | What must be decided first |
| --- | --- |
| [Raw JSON and YAML objects](research/json-data-dialects.md) | Versioned syntax rules and cross-format fixtures |
| General compile-time evaluation | Capabilities, sandboxing, dependencies and determinism |
| [Foreign functions](research/ffi.md) | ABI, ownership, errors, library distribution and binding generation |
| Downloading registry packages | Trust, checksums, lockfiles and offline cache policy |

The core language excludes runtime `eval`, classes, methods, Rust-specific
syntax, a general dynamic `any` type and garbage collection. See
[Contributing](../CONTRIBUTING.md) for how to propose and test changes.
