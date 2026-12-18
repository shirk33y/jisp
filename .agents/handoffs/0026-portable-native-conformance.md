# Portable/native conformance handoff

## Current contract

`docs/internals/portable-native-support.json` assigns exactly one backend obligation to
every named test in `tests/language/*.lisp`. Each row gives a reason. Rejection
rows also give the expected Jisp diagnostic.

`docs/internals/native-support.json` separately owns the 25 native integration contracts.
Those fixtures prove concrete ABI, helper, import, or proc-macro behavior.
They no longer claim parity with different portable tests through thematic IDs.

## Implemented

- `native_contract.rs` checks inventory completeness and rejects missing,
  duplicate, or unknown portable IDs and incomplete rejection evidence.
- `native_portable.rs` runs the original canonical assertion with all fixture
  definitions through the interpreter and the declared native path.
- Six canonical programs compile and return the same boolean assertion outcome.
- Sixty programs pass in the interpreter and require their source-specific
  downstream Jisp rejection. Their fixture modules contain polymorphic helpers.
- Five frontend `test-error` cases remain interpreter-only. The portable runner
  checks them in all four syntaxes.
- The separate integration runner still executes all 25 native ABI/helper rows.
- The two imported-definition LSP tests compare canonical file paths. Standard
  workspace tests no longer need a canonical `TMPDIR` workaround on macOS.

## Next useful slice

Add isolated monomorphic portable fixtures for existing concrete helper
contracts. Start with collection bounds, callback failure paths, immutable
updates, and numeric edges. Retain the original generic fixture programs and
their rejection evidence.

The current 60 rejections describe complete modules. They do not imply that
every operator in those assertions lacks native support. Do not specialize or
remove fixture definitions silently to turn a rejection into a supported row.

## Validation

Run the complete workspace and macro suites as documented in
[Testing](../../docs/internals/testing.md). The macro suite includes the native portable
runner and inventory regression tests. Browser and external capability-host
checks remain separate validation gates.

The implementation queue is [next tasks](../../docs/roadmap.md#next). Native support and
compatibility live in [Native Rust](../../docs/reference/native-rust.md) and
[Compatibility](../../docs/reference/compatibility.md).
