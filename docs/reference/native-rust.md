[Jisp](../../README.md) / [Documentation](../README.md) / Reference

# Native Rust support

Start with `jisp check --types file.lisp`. If that passes, run
`jisp native-check file.lisp` to compile the generated Rust in a temporary
crate. See [the CLI](cli.md#generate-and-check-rust) for offline dependencies.

| If your program uses… | What to expect |
| --- | --- |
| A record with fixed fields | Generated Rust struct |
| A dictionary with runtime keys and one value type | `map<str, A>` backed by `IndexMap` |
| A generic function over arbitrary record fields | [Open rows](../../examples/collection-toolbox/open-row.lisp) require a concrete layout |
| A computed key on a record with mixed value types | [Type checking rejects the lookup](../../examples/collection-toolbox/unsupported.lisp) |
| UI nodes or `ui.html` | Run with the interpreter or the browser host |

For a consuming Rust crate, see [Rust embedding](../guides/embed-in-rust.md).
[ABI rules](#abi-rules) describe the generated types. The
[integration inventory](../internals/native-support.json) lists individual helpers and
fixtures. The [portable inventory](../internals/portable-native-support.json) covers
entire programs. [Testing](../internals/testing.md#native-conformance) explains how to
update both.

## Rejections and diagnostics

Native compilation deliberately rejects host/UI values, dynamic access to a
heterogeneous object, and polymorphic row definitions. A downstream crate must
receive a Jisp diagnostic during macro expansion; it must not receive opaque
generated-Rust errors. Unresolved types and unrepresentable function values are
likewise outside the native ABI. There is no source form that asks codegen to
fall back to `jisp_eval::Value`.

## ABI rules

- Scalars use native Rust scalars; strings are owned `String`; lists are
  `Vec<T>`; maps are `indexmap::IndexMap<String, T>`; bigints are
  `num_bigint::BigInt`.
- Closed `obj` rows become generated structs. Native operations clone/update
  snapshots instead of exposing shared mutable runtime values.
- Functions and closures carry their inferred concrete types. Variadic direct
  calls pass a concrete `Vec<T>` rest value; codegen does not expose a dynamic
  callable ABI.
- Enums, `option`, and `result` use generated concrete Rust enum layouts.

## Native integration contracts

The table below links each supported feature or rejection to the name of
its test fixture. Find the full paths in the [inventory](../internals/native-support.json).

| id | source fixture | backend obligation | native expectation |
| --- | --- | --- | --- |
| scalars | differential.lisp | supported | concrete scalar layouts |
| strings-lists | differential.lisp | supported | `String`, `Vec<T>` |
| list-callbacks | differential.lisp | supported | typed callbacks |
| closed-objects | differential.lisp | supported | generated closed-row structs |
| collection-snapshots | differential.lisp | supported | immutable snapshots |
| homogeneous-dynamic-objects | differential.lisp | supported | key dispatch over one field type |
| maps | differential.lisp | supported | `IndexMap<String, A>` |
| list-get-boundaries | differential.lisp | supported | concrete `ok`/`err` result branches |
| list-slice-boundaries | differential.lisp | supported | valid and out-of-bounds ranges |
| empty-list-callbacks | differential.lisp | supported | typed empty list after filter/map |
| object-view-helpers | differential.lisp | supported | `len`, `has`, keys, values, `to-map` |
| map-view-helpers | differential.lisp | supported | `cat`, `len`, `has`, keys, values |
| pattern-fallback | differential.lisp | supported | failed nested alternative reaches `_` |
| functions-closures | differential.lisp | supported | typed concrete calls/closures |
| variadics | differential.lisp | supported | concrete `Vec<T>` rest values |
| imports | imports/main.lisp | supported | resolved, Cargo-tracked imports |
| macros | macro-normalizer/main.lisp | supported | expansion before codegen |
| result-helpers | differential.lisp | supported | concrete result layouts |
| option-case | differential.lisp | supported | concrete option enum |
| enum-case | differential.lisp | supported | generated Rust enum |
| patterns | differential.lisp | supported | structural native matches |
| bigint | differential.lisp | supported | `num_bigint::BigInt` |
| ui-values | unsupported_ui_html.lisp | intentionally-rejected | Jisp diagnostic at macro expansion |
| heterogeneous-dynamic-objects | collection-toolbox/unsupported.lisp | intentionally-rejected | Jisp diagnostic at macro expansion |
| open-row-polymorphism | collection-toolbox/open-row.lisp | intentionally-rejected | concrete-layout diagnostic at macro expansion |

## Portable corpus

Each portable row has a stable fixture/test ID, a backend obligation, and a
reason. Rejected rows also name the expected Jisp diagnostic. Unknown IDs,
duplicate IDs, missing classifications, and incomplete rejection evidence fail
the contract suite.

| Backend obligation | Current tests | Required evidence |
| --- | --- | --- |
| `supported` | 6 | the same canonical assertion returns `true` in the interpreter and compiled Rust |
| `intentionally-rejected` | 60 | the interpreter passes, and a downstream proc macro reports the specified Jisp error for that program |
| `interpreter-only` | 5 | the portable runner checks the frontend `test-error` in all four syntaxes |

These counts classify 71 complete fixture/test programs. They do not count
individual supported helpers. The runner retains every fixture definition,
removes the test wrappers, and exports the selected assertion as a zero-argument
`main`. It copies the original Lisp expressions without rewriting their
operators or specializing their helpers.

The 60 rejected programs include polymorphic definitions. The current native
backend rejects those modules even if the selected assertion does not call the
generic helper. This does not mean that each operator in those assertions lacks
native support. The integration contracts above still prove concrete helper
behavior. Separate monomorphic portable fixtures can provide broader direct
semantic coverage without changing the native ABI.

## Parity policy

`native_portable.rs` reads the complete classification and runs every positive
canonical program through the interpreter. It compiles supported programs in
one offline downstream crate and compares their boolean assertion outcomes.
It compiles rejected programs in a second pass and requires the expected Jisp
message in a compiler diagnostic for each generated source file. An unrelated
compiler error cannot satisfy another row.

The frontend `test-error` cases remain in the portable runner because their
contract ends before native codegen. Renderer-aware `tests/ui` scenarios remain
outside this language corpus.

The separate integration runner executes every declared native integration
obligation. New native claims require the corresponding inventory entry and
executable evidence. Changes to portable classifications require a reason and
passing canonical tests. The suite never selects a backend from source syntax
or silently changes a failed native test to interpreter-only.
