[Jisp](../../README.md) / [Documentation](../README.md) / [Research](README.md)

# The Ownership Quest: reusable memory optimization for Jisp

Research snapshot: 2026-11-26. Status: exploratory, not an accepted language
design or implementation plan.

## Goal and selection criteria

Preserve Jisp's JSON-shaped canonical source, immutable functional semantics,
static inference and native compilation. Aim for performance close to
idiomatic Rust without exposing lifetimes, borrowing, allocation or reference
counting to ordinary Jisp authors. Avoid a tracing GC on the native path.
There is no established universal performance ratio to Rust.

Prefer maintained Rust libraries with a documented, versioned public API
and published Cargo packages over copying source or maintaining a compiler
fork. Evaluate semantic fit, ability to consume an external typed IR, test
quality, CI, release history, API stability, maintainer concentration, licensing
and runtime/ABI requirements separately. Popularity is a weak proxy for
production readiness.

## Current Jisp implementation

The existing typed Core IR and concrete Rust code generator are useful
starting points. The compiler deliberately rejects unsupported layouts rather
than falling back to a dynamic Value ABI.

- [emit.rs](../../crates/jisp-codegen-rust/src/emit.rs): local name emission
  conservatively clones values, including when a move or borrow could suffice.
- [closures.rs](../../crates/jisp-codegen-rust/src/closures.rs): clones captured
  values and emits Rc-backed closures; function value types use Rc<dyn Fn>.
- [intrinsics.rs](../../crates/jisp-codegen-rust/src/intrinsics.rs): collection
  and structural object operations can clone inputs or unchanged fields.
- [layout.rs](../../crates/jisp-codegen-rust/src/layout.rs): concrete layout
  classification, not ownership or escape analysis.
- [runtime object helpers](../../crates/jisp-runtime/src/object.rs) copy maps
  for updates; [list helpers](../../crates/jisp-runtime/src/list.rs) already
  consume owned vectors for some operations.
- [Interpreter values](../../crates/jisp-eval/src/value.rs),
  [environments](../../crates/jisp-eval/src/env.rs) and
  [evaluator](../../crates/jisp-eval/src/evaluator.rs): Rc<str>, owned
  collections and Rc/RefCell lexical frames. A closure stored in a frame
  that it strongly captures can create an ownership cycle; this is a
  static inspection finding, not a measured leak.

See [Memory safety](memory-safety.md) for the existing safety contract.
Safety and performance are distinct: emitting safe Rust does not establish
zero-copy behavior, and reference counting does not automatically exclude
memory leaks. The interpreter remains the semantic reference; do not expose
its dynamic representation as the compiled ABI.

## Candidate survey

Repository statistics and recent workflow observations below are a dated
snapshot, not a guarantee of current status or evidence of independent
production adoption. A green workflow is not proof of semantic equivalence.
The inspection did not execute the candidates or build a Jisp adapter.

| Candidate | Relevant functionality | Integration / maturity |
| --- | --- | --- |
| [Depyler](https://github.com/paiml/depyler) | Lifetime inference, ownership/use-after-move analysis, strategic clone placement | Separate analysis/HIR crates; versioned manifests; 374 stars; recent CI and nightly benchmarks green, recent release workflow failed |
| [Pen](https://github.com/pen-lang/pen) | MIR-level reference-count insertion and validation | Git dependency; private-to-workspace MIR crate; 474 stars; recent test and benchmark workflows green; older release history |
| [Almide](https://github.com/almide/almide) | Borrow inference, clone insertion, ownership certification, Rust generation, layouts | Modular Rust crates; 36 stars; created 2026-03; recent CI/performance jobs failed, Miri/trust jobs passed; single human maintainer |
| [Shape](https://github.com/shape-lang/shape) | Liveness, borrow/escape analysis, storage planning | Public MIR modules in shape-vm; 1 star; recent main CI failed, benchmark workflow passed; experimental |
| [Ante](https://github.com/jfecher/ante) | Lifetime inference and native language design | 2,377 stars; active source development, old prerelease history; no verified stable standalone analysis API |
| [Polonius](https://github.com/rust-lang/polonius) | Loan/region constraint solving and borrow checking | Rust ecosystem crate; 1,764 stars; verifier, not automatic ownership inference or data-layout optimizer |
| [Datafrog](https://github.com/rust-lang/datafrog) | Datalog-style fixed-point computation | 913 stars; generic analysis building block, not an ownership optimizer |
| [Cranelift / Wasmtime](https://github.com/bytecodealliance/wasmtime) | Mature low-level code generation and machine-level optimization | 18,899 stars for Wasmtime; does not infer high-level ownership or choose a functional data representation |
| [Gleam](https://github.com/gleam-lang/gleam) | Mature typed functional frontend and diagnostics | 22,097 stars; Erlang/JS targets use managed runtimes; not a native memory optimizer |
| [Reussir](https://github.com/reussir-lang/reussir) | Research on ownership/memory optimization and MLIR | 34 stars; experimental; reusable package/API and licensing not verified |
| [Mojito](https://github.com/bpr/mojito) | Ownership-aware native compiler research | 5 stars; active but early; package/API and CI not verified |

### Depyler: first integration experiment

[depyler-analysis](https://docs.rs/depyler-analysis/latest/depyler_analysis/)
and [depyler-hir](https://docs.rs/depyler-hir/latest/depyler_hir/) expose
Rust libraries; confirm registry versions and API compatibility before pinning.
The inspected repository manifest reports 4.1.3 dependencies.

- [escape_analysis.rs](https://github.com/paiml/depyler/blob/main/crates/depyler-analysis/src/escape_analysis.rs):
  analyze_ownership(&HirFunction), StrategicCloneAnalysis, UseAfterMoveAnalysis.
  The inspected file contains 48 test annotations.
- [lifetime_analysis.rs](https://github.com/paiml/depyler/blob/main/crates/depyler-analysis/src/lifetime_analysis.rs):
  LifetimeInference::analyze_function and lifetime elision; 62 test annotations.
- [crate manifest](https://github.com/paiml/depyler/blob/main/crates/depyler-analysis/Cargo.toml):
  depends on depyler-hir, Python parser/AST and other analysis dependencies.
- [CI history](https://github.com/paiml/depyler/actions).

Its HIR is Python-oriented. Determine whether mapping immutable Jisp
expressions to this HIR preserves lexical scoping, function values, structural
types, branches and ownership semantics. Public analysis entry points are
not proof of a stable, language-neutral optimizer. Check whether outputs are
precise enough to drive Jisp Rust codegen, rather than only suggest fixes for
Python-derived code. Test counts are source counts, not independent coverage.

### Pen: reference-counting alternative

[lib/mir](https://github.com/pen-lang/pen/tree/main/lib/mir) has an explicit
reference-counting transform:

- [reference_count.rs](https://github.com/pen-lang/pen/blob/main/lib/mir/src/analysis/reference_count.rs):
  transform(&Module) -> Result<Module, ReferenceCountError>; invokes
  transformation and validation.
- [transformation.rs](https://github.com/pen-lang/pen/blob/main/lib/mir/src/analysis/reference_count/transformation.rs):
  tracks owned/moved variables and introduces clone/drop operations;
  closure environments must be inferred first.
- [validation.rs](https://github.com/pen-lang/pen/blob/main/lib/mir/src/analysis/reference_count/validation.rs):
  validates reference counts through expressions.
- [MIR manifest](https://github.com/pen-lang/pen/blob/main/lib/mir/Cargo.toml):
  MIT, publish = false, Git dependencies on hamt/plist.
- [MIR to FMM](https://github.com/pen-lang/pen/tree/main/lib/mir-fmm):
  optional backend to investigate, not an established safe-Rust emitter.

The public repository reports Apache-2.0 at repository level; inspect each
dependency's license when integrating. The analysis is relevant to Perceus
but the full reuse-in-place optimization suite has not been established by
this inspection. Avoid explicit low-level RC operations in generated safe
Rust unless the ownership and ABI model warrants them.

### Almide: broadest architectural fit, higher dependency risk

[almide-ir](https://github.com/almide/almide/tree/develop/crates/almide-ir),
[almide-codegen](https://github.com/almide/almide/tree/develop/crates/almide-codegen),
almide-optimize and almide-layout are separate crates. The inspected
[codegen module](https://github.com/almide/almide/blob/develop/crates/almide-codegen/src/lib.rs)
exports multiple passes, codegen and codegen_with.
[pass_borrow_inference.rs](https://github.com/almide/almide/blob/develop/crates/almide-codegen/src/pass_borrow_inference.rs)
exports infer_borrow_signatures(&mut IrProgram); the pipeline in
[pass.rs](https://github.com/almide/almide/blob/develop/crates/almide-codegen/src/pass.rs)
runs configurable nanopasses.

The [support policy](https://github.com/almide/almide/blob/develop/SUPPORT.md)
states that the project is pre-1.0, has one human maintainer, most code is
machine-written under review, and fixes are delivered only on the latest
release. Its [stability policy](https://github.com/almide/almide/blob/develop/docs/STABILITY.md)
protects the documented language surface, not necessarily Rust compiler
internals. Registry publication of the relevant crates was not confirmed.
The presence of ownership-certification and Miri workflows is encouraging
but some recent workflows were failing. Treat it as an isolated experimental
backend, not a foundational dependency.

### Shape: storage planning

[shape-vm MIR](https://docs.rs/shape-vm/latest/shape_vm/mir/) includes
[storage_planning.rs](https://github.com/shape-lang/shape/blob/main/crates/shape-vm/src/mir/storage_planning.rs)
with plan_storage(&StoragePlannerInput) and detect_escape_status, and
[liveness.rs](https://github.com/shape-lang/shape/blob/main/crates/shape-vm/src/mir/liveness.rs)
with compute_liveness(&MirFunction, &ControlFlowGraph). Storage planning
depends on Shape borrow summaries, escape facts and type tracking.
The inspected files contain 51 and 2 test annotations respectively.
Do not assume its VM storage model maps directly onto safe Rust or Jisp.

## Other models worth studying

- [Koka / Perceus](https://koka-lang.github.io/koka/doc/book.html) and
  [Perceus paper](https://doi.org/10.1145/3453483.3454032):
  precise reference counting, reuse of uniquely owned allocations.
- [Lean 4](https://github.com/leanprover/lean4) and
  [Counting Immutable Beans](https://arxiv.org/abs/1908.05647):
  borrowing inference and reuse of immutable data.
- [Lobster](https://github.com/aardappel/lobster):
  inferred lifetimes and elimination of reference-count operations.
- [Roc](https://github.com/roc-lang/roc):
  ownership/RC optimization; the active compiler is Zig, not the older Rust
  implementation. Evaluate the former Rust implementation only as a reference,
  not as a maintained dependency.

These designs demonstrate that immutable source semantics can coexist with
destructive implementation updates when observationally safe. Published
benchmarks are workload-specific, often author-run, and do not establish a
universal percentage of Rust performance. This report does not reproduce or
independently validate their results.

## Proposed direction (not a committed implementation)

Keep Jisp's shared frontend and typed IR. Introduce an optional ownership
analysis seam before native codegen. Prefer a small translation adapter with
no copied upstream compiler code. Do not create a second semantic frontend.

    Jisp Typed Core IR
      -> candidate analysis IR adapter
      -> ownership / lifetime / liveness analysis
      -> validated decisions on Jisp expressions and bindings
      -> safe Rust codegen

Possible internal decisions: Copy for suitable scalars; borrow for
non-escaping reads; move on last use; owned in-place update when old values
are not observable; shared storage when sharing is required; clone only when
needed. Rc/Arc, stack/heap decisions and static versus dynamic closure
dispatch are compiler details, not new source syntax. Thread-safe sharing
requires separate Send/Sync and effect/lifecycle checks; avoid assuming Rc is
thread-safe. Persistent data structures are another option for snapshots
with many live aliases; choose them only based on semantics and measured
workloads.

Start with Depyler as the most promising first **experiment**, not a final
dependency choice. Compare the adapter cost against a small native last-use
and borrow-analysis pass. Pen is a separate candidate for explicit RC; Almide
is a broader alternative. Do not combine all their internal IRs into a
mandatory chain. Polonius and Datafrog may help validate or implement
individual analyses without solving the whole optimization problem.

## Acceptance gates for any dependency

1. Pin a specific released Cargo version or immutable Git revision, record
   license and transitive dependencies, and confirm reproducible builds.
2. Translate a narrow representative typed Jisp subset, with no upstream fork.
   Demonstrate that returned decisions retain original source/IR identity and
   remain conservative around aliases, escaping values and control flow.
3. Generate safe Rust and use the existing interpreter as a differential
   oracle. Check immutable snapshots, borrowed reads, last-use moves, branch
   joins, nested records, list operations and escaping closures. No dynamic
   Value ABI fallback or new unsafe code.
4. Compare generated source, allocations and runtime against the current
   Jisp backend and idiomatic Rust in later benchmarks. Do not confuse
   eliminated RC operations with end-to-end speed.
5. Try an adjacent upstream version with the same adapter and tests. Require
   documented compatibility or an affordable migration path. Prefer a
   maintained published library over reliance on unstable internal modules.
6. Reject the integration if translation, runtime constraints or maintenance
   cost outweigh the saved implementation effort.

The survey found no verified production-grade Rust library that provides all
of Jisp's desired automatic memory/layout optimizations through a stable
language-neutral interface. No candidate has been integrated, built or
benchmarked in Jisp yet. The current roadmap, syntax and implementation remain
unchanged.

Source links above point to inspected repository paths (moving branches, not
immutable code-porting references). Before copying or adapting source, record
exact upstream commits and line ranges as required by AGENTS.md. No external
code is copied by this report.
