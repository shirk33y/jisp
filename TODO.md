# Jisp remaining work

This file lists unfinished work only. Current capabilities live in
[README.md](README.md); product order lives in [ROADMAP.md](ROADMAP.md).
Completed milestones stay in Git history and their owning documents.

## Next

1. Add isolated monomorphic portable fixtures for helper contracts currently
   blocked by generic definitions in their fixture modules. Keep each backend
   classification explicit and preserve the existing polymorphism rejections.
2. Extend direct interpreter/native comparisons for collection bounds, callback
   failure paths, immutable updates, and numeric edge cases. Keep the native
   integration inventory and canonical corpus evidence consistent.
3. Improve package, LSP, and source diagnostics for concrete reported failures.
   Preserve offline determinism and the current incremental-sync contract.

The support inventories and compatibility policy are implemented. Their owning
contracts are [NATIVE.md](docs/NATIVE.md), [STABILITY.md](docs/STABILITY.md), and
[TESTING.md](docs/TESTING.md).

## Deferred by design

- Raw `{}` stays unsupported in canonical JSON and YAML. `json-data-v1` and
  `yaml-data-v1` are research only; require an accepted profile contract and
  conformance corpus before implementation.
- FFI: first define ABI, ownership, errors, dynamic-library delivery, headers,
  and optional binding generation.
- No runtime `eval`, classes, methods, Rust-surface idioms, GC, or dynamic
  `any` in the core language.
- Native open-row monomorphisation and heterogeneous dynamic selection need a
  source-visible type and ABI design. Never use `jisp_eval::Value`,
  `serde_json::Value`, or `Box<dyn Any>` as the compiled ABI.
- General compile-time evaluation needs a capability, sandbox, dependency, and
  determinism contract.
- Full arbitrary structural pattern-matrix checking remains future work.
- Remote registry lookup/downloads need complete network, checksum, lockfile,
  cache, and trust policy first.
