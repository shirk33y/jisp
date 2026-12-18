[Jisp](../../README.md) / [Documentation](../README.md) / Internals

# Testing strategy

## Local checks

Run the Rust checks from the workspace root with `rustfmt` and `clippy`
installed. The [CI workflow](../../.github/workflows/ci.yml) pins the toolchain.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --exclude jisp-macros --quiet
cargo test -p jisp-macros --quiet
```

The workspace suite includes [documentation examples](#documentation-examples).
The separate macro suite compiles generated Rust in downstream fixtures.
To include CI's C syntax check, set `JISP_VERIFY_C_BINDING=1` on the workspace
test command with a C compiler available (`CC` defaults to `cc`).

CI also runs the [browser regression](#browser-host-regression) and checks
the [WIT component](../reference/ui-effects.md#wit-boundary-prototype) in two hosts.

## Portable language fixtures

`tests/language/*.lisp` generate one interpreter test per `(test "...")` or
`(test-error "...")` form. Positive tests use a normal boolean assertion:

```lisp
(test "append keeps order"
  (assert (= (list 1 2 3) (list.append (list 1 2) 3))))
```

The runner parses, expands quote/user macros, lowers, type-checks, evaluates,
and requires the assertion condition to be exactly `true`. This makes the
fixture language useful beyond equality as more boolean predicates arrive.
Use `assert` and ordinary Jisp predicates; there is no special equality
assertion. Negative tests use
`(test-error "name" "expected message substring" expr)`; the runner inserts
`expr` into a temporary export and expects lowering or type-checking to fail
with a diagnostic containing that substring. To test top-level rejections,
wrap temporary module items in the fixture-only pseudo form `(module ...)`,
for example `(test-error "name" "message" (module (macro-import macros
"macros.lisp")))`.

Add a fixture here for language semantics that should be independent of native
Rust codegen, especially parser/lowering edge cases, macro expansion, pattern
matching, stdlib behaviour, immutable value semantics, and portable frontend
rejections such as redundant or non-exhaustive `case` patterns.

### Backend conformance contract

[`portable-native-support.json`](portable-native-support.json) classifies each
stable test ID in [`tests/language/`](../../tests/language/) exactly once.

- `supported`: run the canonical assertion through the interpreter and compiled
  Rust, then compare its boolean outcome.
- `intentionally-rejected`: require interpreter success and the specified Jisp
  diagnostic from downstream native compilation of that same program.
- `interpreter-only`: retain an explicit reason and the portable test contract.

The interpreter-only entries are frontend `test-error` cases.
Their lowering/type contracts run across all four syntaxes. The inventory
contract rejects missing, duplicate, or unknown IDs and rejection rows without
an expected diagnostic.

The native runner retains all fixture definitions. A generic helper can make
the complete module unsupported even when one assertion does not call it.
The classification describes that complete program, not every individual
operator. Native integration fixtures separately prove concrete helper and ABI
behavior. Their inventory is [`native-support.json`](native-support.json).

### Cross-syntax semantic parity

The build script treats each canonical `tests/language/*.lisp` fixture and its
JSON, YAML, and `ws` peers as one registry. A missing peer, orphaned generated
fixture, duplicate ID, changed test name, changed `test`/`test-error` kind, or
changed order fails the build. The generated parity suite also compares the
source-aware AST after quote-alias normalization and macro expansion, then
executes every logical test through all four spellings and compares a normalized outcome:
`assert-passed`, `JISP-LOWER`, or `JISP-TYPE` at the same frontend stage. It
deliberately does not compare source byte spans or rendered message prose.

`tests/language/parity-boundaries.lisp` and its generated peers exercise nested
data, Unicode/escaping, quote/unquote macro expansion, and a portable type
error. UI fixtures remain on their renderer-aware runner and are outside this
language-only parity gate.

## LSP protocol conformance

The CLI LSP test suite drives framed JSON-RPC through the real server loop. It
checks incremental UTF-16 edits, ordered multi-change notifications, full-text
replacements, document versions, stale and invalid edits, diagnostics,
hover/definition after edits, close cleanup, session lifecycle, JSON-RPC
request errors, and malformed frame handling. The server keeps only open
in-memory documents; it does not watch files or maintain a workspace index.

## Portable UI scenarios

`tests/ui/*.lisp` are the canonical UI scenarios and generate matching JSON,
YAML, and WS fixtures under `tests/generated-ui/`. A `ui.test` is fixture-only:
the app source remains ordinary Jisp and declares one `ui.app`. Its scenario
steps are deliberately data and renderer neutral:

```lisp
(ui.test "counter updates"
  (assert (= "<button>0</button>" (ui.test.html)))
  (dispatch Increment)
  (assert (= 1 (ui.test.state)))
  (assert (= "<button>1</button>" (ui.test.html))))
```

For a complete app and its scenarios, see the [counter fixture](../../tests/ui/counter.lisp).
`dispatch` passes a portable action value to the declared reducer. Assertions
can observe `(ui.test.state)`, the escaped static `(ui.test.html)`, the raw
renderer-neutral `(ui.test.tree)`, reducer-declared `(ui.test.commands)`, or
reducer-declared `(ui.test.subscriptions)`. The resource accessors report the
declarations from the most recent `dispatch`; they never invoke a host
capability. To test a reducer completion, declare the deterministic fixture
host's capabilities before other steps, then deliver a portable result or
stable host error:

```lisp
(ui.test "save completes"
  (supports "storage.write" 1)
  (dispatch Save)
  (deliver command "save:1" 42)
  (assert (= 42 (ui.test.state))))
```

`deliver` chooses the currently active generation, materializes the resource's
`on-ok` action template, and calls the normal reducer. `deliver-error` takes a
resource kind/id plus one of `unsupported-capability`, `permission-denied`,
`invalid-request`, `cancelled`, or `host-failure`, and an error message; it
does the same with `on-error`. This is deterministic host simulation, not I/O.
Each assertion also compares the reference
component value with the compiled JUIR execution, so a passing test covers both
the reducer and renderer contract without a browser. Keep pure helper tests in
ordinary `(test ...)` fixtures; UI scenarios should only exercise the
`ui.app` boundary.

The playground recognises the same forms. Its **Run tests** button executes
them in Wasm and shows pass/fail results, while the preview compiles the source
with fixture-only `ui.test` forms removed.

## Browser-host regression

`scripts/test-playground.sh` drives a real locally built Wasm playground with
agent-browser. It verifies that a controlled input retains its DOM identity,
focus, value, and selection after an incremental reducer update and SSR
hydration; that a focused keyed row survives an in-place reorder; and that the
preview keeps a stable scrollbar gutter and width. The test communicates with
the opaque sandboxed iframe only through its existing host message boundary and
a read-only diagnostic probe; it does not evaluate Jisp or access preview DOM
state from the outer page.

Build the package first, then run the regression:

```sh
wasm-pack build crates/jisp-wasm --target web --out-dir ../../playground/pkg --out-name jisp_wasm
scripts/test-playground.sh
```

CI installs the pinned `agent-browser` release and runs this command on pull
requests and pushes to `master`.

## Native conformance

The [contract tests](../../crates/jisp-macros/tests/native_contract.rs) check
the two inventories against the [support matrix](../reference/native-rust.md), fixtures and
test IDs.

- [`native_conformance.rs`](../../crates/jisp-macros/tests/native_conformance.rs)
  runs the integration obligations.
- [`native_portable.rs`](../../crates/jisp-macros/tests/native_portable.rs)
  compares each positive canonical Lisp assertion with its native outcome.
  Supported programs run in one temporary offline Cargo crate. Rejected
  programs compile in a separate pass. Each rejection must name the source
  file and expected Jisp diagnostic. The [parity suite](#cross-syntax-semantic-parity)
  covers the other three syntaxes.

### Differential and downstream tests

[`native_differential.rs`](../../crates/jisp-macros/tests/native_differential.rs)
compares concrete values returned by the interpreter and `lisp_file!`.
Its [fixture](../../crates/jisp-macros/tests/fixtures/differential.lisp) covers
scalar and collection operations, callback pipelines, closures, variadics,
pattern matching and result layouts. When code generation gains a value shape
or intrinsic, add an export to the fixture and a structural comparison to
the test. Record the evidence in the [integration inventory](native-support.json).

- [Compile-fail tests](../../crates/jisp-macros/tests/native_compile_fail.rs)
  check that unsupported shapes produce Jisp diagnostics during expansion.
- [Example tests](../../crates/jisp-macros/tests/native_examples.rs) compare the
  [maintained examples](../../examples/README.md) on both execution paths.
- [Embedding tests](../../crates/jisp-macros/tests/native_embedding.rs) build
  the [downstream crate](../../crates/jisp-macros/tests/fixtures/downstream-embedding/)
  offline. Its paired failure fixture checks the diagnostic, file and range.
  The macro suite also builds a bigint fixture with a direct `num-bigint`
  dependency. See [Rust embedding](../guides/embed-in-rust.md) for the manifest.

## Offline package determinism

[Package tests](../../crates/jisp-cli/src/package_test.rs) cover local registry
indexing, stable sorted lockfiles, verified cache reuse after the registry
disappears, checksum and malformed-index failures, rollback of provisional lock/cache writes, cache-name collision
avoidance, and rejection of escaped lockfile sources. Remote registry URLs are
local failures; no test or command selects a network path.

## Documentation examples

[The build script](../../crates/jisp/build.rs) extracts tagged source blocks
from the README, getting started, source formats, language reference,
standard library and UI guide. Each block becomes one
[test](../../crates/jisp/tests/readme_examples.rs) in the workspace suite.

Use a fence such as `lisp test=readme.hello-lisp mode=run` with a stable
`test` name unique across all pages. Add new pages to `documents` in
the build script when they contain executable examples.

- `mode=check` (default) checks the module without requiring an entry point.
- `mode=run` evaluates an exported zero-argument `main`. It checks that
  execution succeeds without comparing the displayed value.

The extractor accepts `lisp`, `jisp`, `ws`, `json`, `yaml` and `yml`.
Use untagged blocks for fragments and intentionally invalid examples.

The [language tour](../guides/language-tour.md) has its own
[REPL test](../../crates/jisp-cli/src/main_test.rs). Pair each `lisp`
block with a `text` block showing the exact output without prompts.
The test evaluates one form per line in a single session. Definitions
carry over between examples and produce no output.
See [cross-syntax tests](#cross-syntax-semantic-parity) for parity checks.
Review signatures in [Standard library](../reference/standard-library.md) against the prelude and add
tagged examples for non-obvious guarantees.
