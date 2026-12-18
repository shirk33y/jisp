[Jisp](../../README.md) / [Documentation](../README.md) / [Research](README.md)

# Valen Rust interop review

This report records a targeted review of
[Valen](https://github.com/valen-lang/valen). It does not propose a Jisp
feature. It records patterns that can guide a later FFI design.

Reviewed on 2026-09-29 against commit
[`3932eaca21dea573b1b6461b7b53e20484f776f4`](https://github.com/valen-lang/valen/tree/3932eaca21dea573b1b6461b7b53e20484f776f4).
The repository is Apache-2.0 licensed. Valen calls itself a prototype, so this
report treats its implementation as an experiment, not a stable dependency.

## Jisp boundary

Jisp has four source syntaxes, one typed Core IR, and an interpreter as the
semantic reference. Native Rust emission uses concrete layouts. It rejects
unsupported shapes. It must not use a dynamic `Value` as a compiled ABI.

FFI is not implemented. [FFI future](ffi.md) owns its required ABI,
ownership, allocation, error, and panic contracts. [Interop architecture](interop.md)
owns the layered integration decision. This report does not change either
contract.

## Reuse as an engineering pattern

### Separate generation from effects

Valen parses a project manifest, creates a generated Cargo workspace, stages
the source tree, then runs Cargo. Its current
[orchestrator](https://github.com/valen-lang/valen/blob/3932eaca21dea573b1b6461b7b53e20484f776f4/src/typing/rust_interop/bifrost/orchestrator.rs#L49-L127)
separates the Cargo manifest renderer from `stage_workspace` and `run_build`.

If Jisp adds a Rust binding feature, it must use the same separation in a
Jisp-local design:

1. Transform a validated Jisp binding manifest into an in-memory build plan.
2. Test this transformation without the filesystem, Cargo, or a toolchain.
3. Stage the plan in an isolated directory.
4. Run the selected toolchain in one small effectful operation.
5. Map errors back to Jisp source ranges.

Jisp already follows part of this pattern. `jisp native-check` creates an
isolated offline Cargo crate and maps generated Rust diagnostics to Jisp spans.
A future binding feature can extend that boundary. It must not replace it with
a second evaluator or a new general-purpose host import.

### Use a real end-to-end fixture

Valen stages a minimal Rust dependency and builds a language project. Its
[interop integration test](https://github.com/valen-lang/valen/blob/3932eaca21dea573b1b6461b7b53e20484f776f4/tests/rust_interop/valen_build_e2e.rs#L12-L78)
then runs the produced binary.
This is a useful "golden spike" test shape.

After Jisp has an approved ABI, add one small fixture for each supported
direction:

- Jisp calls one declared, monomorphic Rust function.
- A host calls one declared, monomorphic Jisp export.
- The build runs with the documented toolchain and without network access.
- A rejected signature reports a Jisp diagnostic with the original source
  range.

Keep callbacks, generic Rust APIs, host objects, and trait implementation out
of the first fixture. They need separate ownership and lifecycle contracts.

## Do not reuse

Do not adopt these Valen mechanisms:

- A patched `rustc`, `rustc` private APIs, `RUSTC_WORKSPACE_WRAPPER`, or the
  `COMPANION_RUSTC` environment variable. The current Valen build runner depends
  on all of them. They make a Jisp build depend on an unstable compiler fork.
- Group borrowing, linear types, mutable aliasing, or Rust trait callbacks.
  They change the immutable Jisp value model and add a new language-wide memory
  and lifetime system.
- A source-level foreign `import` form. A Jisp import remains a Jisp module
  import. A future host binding must be target-scoped and declared.
- A foreign dependency section in `jisp.toml` before the ABI, versioning,
  reproducibility, and supply-chain rules exist.
- The Valen parser, C++ backend, or broad test corpus. They do not match the Jisp
  source formats, Core IR, or native ABI.

## Adoption gate

Start a Jisp Rust-binding proof of concept only after a design specifies all
of these items:

- supported signatures and their monomorphic type mapping.
- direction of each call, ownership, allocation, freeing, and panic handling.
- error and cancellation mapping.
- versioned symbols and package/toolchain selection.
- offline and reproducible build behavior.
- source-range diagnostics for build and binding errors.
- a positive and a negative end-to-end fixture.

The first implementation must use the stable `jisp-abi/1` direction from
[Interop architecture](interop.md). It must not require a Rust compiler fork.

## Provenance

No Valen source code is copied into Jisp. This report records independent
architectural conclusions.

If a later Jisp change adapts Valen source code, retain the Apache-2.0 notices.
Record an immutable repository, commit, file, and line permalink. The source at
the reviewed commit is useful for comparison. A Jisp implementation must be
independently designed and tested.

## Related documents

- [FFI future](ffi.md) owns the preconditions for any FFI work.
- [Interop architecture](interop.md) owns the integration layers and ABI
  direction.
- [Memory safety](memory-safety.md) defines the current safe-Rust boundary.
- [Testing](../internals/testing.md) owns native conformance and downstream diagnostics.
