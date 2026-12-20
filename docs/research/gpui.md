[Jisp](../../README.md) / [Documentation](../README.md) / [Research](README.md)

# GPUI as a native UI backend

Research snapshot: 2026-12-20. Status: proposal, not implemented.

## Recommendation

Evaluate [GPUI](https://gpui.rs/) as Jisp's first GPU-rendered desktop
host. Keep JUIR, the reducer, effect ownership and the existing DOM host
independent of GPUI. Start with an interpreter-backed adapter using a small
portable widget and style profile. Do not introduce a second UI language,
a new reducer implementation or an obligatory GUI dependency.

Iced is the strongest alternative for the initial experiment: its Elm-style
update/view architecture and built-in controls may require less adapter code.
GPUI is particularly attractive for custom editor-like tools and large lists,
but its fit must be measured, not inferred from Zed's performance.

## What GPUI actually provides

GPUI is the Rust rendering toolkit behind Zed and Delta. It builds UI directly
on the GPU rather than placing an application inside a browser engine.
On December 9, 2026, Zed moved GPUI into its own Apache-2.0 repository and
published it independently. It remains pre-1.0, releases can break APIs,
and the project follows current stable Rust rather than promising an MSRV.

| Concern | GPUI mechanism | Implication for Jisp |
| --- | --- | --- |
| Persistent view state | `Entity<T>`, `Context<T>`, observers, `notify()` | Retain a root session and invalidate affected views; don't mirror the reducer's state. |
| Declarative UI | `Render` for persistent views; `RenderOnce` for transient components | Build elements from the canonical Jisp snapshot; GPUI does not need a Jisp-specific virtual DOM. |
| Layout and styling | Rust builders for Flexbox, spacing, colors and other visual properties; Taffy layout | Translate a defined utility-token profile, not arbitrary CSS. |
| Custom drawing | Low-level `Element` with layout, prepaint and paint phases; GPU scene primitives | Useful for specialized controls, not necessary for the first adapter. |
| Input | Focus handles, key bindings, listeners and window callbacks | Normalize input to the existing portable Jisp event contract. |
| Long lists | `uniform_list` for equal-height rows; `list` / `ListState` for measured rows | Virtualize rendering only after proving identity and lifecycle semantics. |
| Accessibility | AccessKit-backed roles, names, states and actions | A clickable rectangle alone is not an accessible button. |
| Async | App/window async contexts and executors | Drive existing capability requests off the event path; deliver results to the session. |
| Testing | `#[gpui::test]`, simulated clicks/keystrokes/input, controlled clock | Add host integration tests alongside portable Jisp scenarios. |

GPUI retains entities and interaction state while constructing element trees
when views need drawing. Its lack of a virtual DOM does not mean that no
layout, allocation or CPU work occurs. The 120 FPS design goal (8.3 ms per
frame) is not an application performance guarantee. Zed's November 2026
GPU-pipeline report describes substantial gains in particular Zed scenes;
those measurements do not measure Jisp evaluation or event handling.

See [views and elements], [entities], [contexts], [accessibility], [testing]
and the [GPUI pipeline report] for the relevant contracts.

### Platform and deployment scope

| Target | Upstream GPUI status | Proposed Jisp choice |
| --- | --- | --- |
| macOS | Metal; full Xcode shader toolchain and font support | Desktop PoC |
| Windows | DirectX 11; Win32 windowing and DirectWrite text | Desktop PoC |
| Linux | Wayland / X11; GPU renderer | Desktop PoC, exercise both windowing backends |
| FreeBSD | Listed as supported in GPUI's repository | Later verify packaging and input |
| Web | WebAssembly with WebGPU or WebGL2 | Keep the current DOM host by default |
| iOS | Experimental | Do not promise parity |
| Android | Not listed as an upstream supported target | Separate native host or explicitly experimental port |
| tvOS / Android TV | No verified upstream support | Out of scope |

GPUI separates its UI types from OS integration in `gpui_platform`; pin
compatible releases of both together. Its multithreaded web configuration
requires nightly Rust, shared Wasm memory and cross-origin isolation; a
single-threaded stable-Rust configuration also exists. A GPU-drawn browser
application is not equivalent to a DOM application: the existing SSR,
hydration, conventional HTML semantics and browser tooling remain valuable.

The community [GPUI Mobile] project implements iOS and Android platform
layers, including GPU rendering and platform text/input integration. This
is evidence of a possible port, not of upstream compatibility or mature mobile
support. [GPUI Kit] offers a substantial independent component library (with
input, editor, lists, theming and other widgets); evaluate it for difficult
controls before implementing them from scratch, and pin a compatible version.
It also advertises Native Shell, a separate native-widget rendering project:
an interesting precedent for separating the UI description from host
components. Neither is required by Jisp core.

### What Discord demonstrates

Discord's [Project Phoenix presentation] describes a shared Rust application
core, replacement of Electron on desktop and React Native on mobile, and
retention of platform-native mobile interfaces. Its CTO identified GPUI for
desktop, with Discord-specific patches, as reported by [PC Gamer]. Discord
confirmed Nitro early access starting December 10, 2026 in its [patch notes].

An early desktop build shown by the CTO used roughly 290 MB RAM. This is a
reported demonstration, not a standardized comparison across operating systems
or workloads, and does not establish that GPUI alone delivered the reduction.
Discord's changes also replace application code and runtime layers. The
details of its mobile bridge and local GPUI modifications are not established
by those announcements.

The architectural lesson is to share application semantics without requiring
one renderer on every platform. Jisp should apply that lesson to its existing
portable UI contract rather than copying Discord's client architecture or
attempting a mobile port as part of the desktop PoC.

## Start from the existing Jisp implementation

| Existing seam | Reuse or missing work |
| --- | --- |
| [`jisp-ui`](../../crates/jisp-ui/src/lib.rs) | JUIR components, typed slots, dependency tracking and incremental execution. Reuse these unchanged. |
| [`jisp-ui::native`](../../crates/jisp-ui/src/native.rs) | In-memory semantic widget registry. It validates metadata, retains keys and style tokens, and records event names. It does not create actual GUI objects or retain event-handler IDs. |
| [`jisp-wasm`](../../crates/jisp-wasm/src/lib.rs) | `PlaygroundSession` implements loading, evaluation, state updates, handler dispatch, snapshots, incremental patches and effect coordination; its exported API uses Wasm/JSON. Extract the reusable session logic before adding an independent interactive host. |
| [UI effects](../reference/ui-effects.md) | Commands, subscriptions, cancellation, local ownership, resource generation and portable delivery. Reuse the contract, with desktop providers implementing approved capabilities. |
| [UI tests](../internals/testing.md#portable-ui-scenarios) | Existing reducer/tree/effect scenarios are the semantic oracle; augment with renderer-specific input tests. |

The proposed shared session is a refactor, not a new public ABI. Keep the
existing browser API and its conformance tests working. In-process Rust calls
can use internal typed data without translating each node to JSON. Serialized
boundaries still negotiate the exact mount-plan protocol and capability versions
separately. This follows the [interop architecture](interop.md) and avoids
designing general FFI just to attach a renderer.

```text
Jisp sources (Lisp / JSON / YAML / ws)
    -> shared parser, type checker and JUIR
    -> shared update session (state, handlers, effects, patches)
       |                         |
       v                         v
    DOM host                  GPUI host
    HTML/SSR + browser        semantic widgets + style profile
                               |
                               v
                             GPUI platform / GPU

Pointer, keyboard and capability results flow back to the shared session.
```

## Adapter design

A separate experimental crate, tentatively `jisp-ui-gpui`, should depend on
Jisp's host/session interfaces and GPUI, not the reverse. Keep it out of the
default CLI and core build. Treat GPUI Kit as optional until the need for its
components is proven.

### Widgets and styles

Map the native registry's validated widget kinds to GPUI elements or persistent
entities as appropriate:

| Jisp kind | Initial GPUI mapping |
| --- | --- |
| Container / Form | `div` with explicit layout and form dispatch; not browser defaults |
| Text / Label | Text and accessible labeling |
| Button | Accessible button component with pointer, keyboard and assistive activation |
| TextInput | Retained input entity, with selection and real IME integration |
| List / ListItem | Containers first; appropriate GPUI virtualized list later |

Start with a documented subset of utility tokens for flex direction, gaps,
padding, dimensions, text, backgrounds, borders and focus/disabled visuals.
The prototype's `BTreeSet` of tokens loses declaration order, so define a
deterministic conflict rule (reject conflicting tokens initially) rather than
assuming CSS cascade order. Add token/unsupported-property tests. Unsupported
elements such as `img`, `a` and `select` currently fail the native registry;
expand coverage deliberately with a shared contract where needed.

Do not silently treat DOM-specific attributes, arbitrary CSS selectors, or
event modifiers as portable. Validate the host-specific profile and retain
source locations for diagnostics. Define how semantics such as hidden,
disabled, labels, links, focus and submit work; do not infer them from styling.

### State, identity and updates

Start from an existing portable fixture, e.g. the
[counter](../guides/build-a-ui.md#update-driven-applications). For small
trees, render from the canonical snapshot and notify the root view after a
successful state transition. This is simpler than implementing the browser
patch protocol on day one.

- The session owns application state, `ui.local` cells and action handlers;
  the host owns ephemeral widget mechanics such as focus, caret/selection and
  scrolling. Do not make GPUI entities a second source of application truth.
- Associate persistent widget state and GPUI element IDs with full instance
  ancestry, semantic kind and typed Jisp key. Do not key by an array index or
  stringify values that can collide across types. GPUI supports stable IDs
  and keyed entity state; verify compatibility with Jisp's identity rules.
- Preserve focus and selection through unrelated updates and keyed moves.
  Release entities, callbacks and resources when removed. Virtualized offscreen
  rows may lose host visuals, but must not accidentally unmount Jisp local
  state or cancel reducer-owned effects.
- Bridge the existing handler identity in addition to the widget's event
  name; the current native registry is intentionally lossy here. Normalize
  events to the portable schema and dispatch once. Reject stale or removed
  handler identities; serialize updates to avoid re-entering an exclusively
  borrowed GPUI entity.
- Split text editing into host-level composition/selection and committed
  Jisp input updates. Ensure stale updates do not reset a newer edit, and
  avoid dispatching another user event while applying a controlled value.
- Use GPUI's entity invalidation after Jisp state or presentation changes.
  Do not evaluate Jisp or launch effects from the GPUI paint/render callback.
  When profiling shows a bottleneck, consume existing JUIR patch batches
  into a retained host tree and invalidate only affected views. Keep snapshots
  for recovery; do not implement a competing general-purpose reconciler.

### Effects and lifecycle

A desktop host may provide `timer.tick@1` and `storage.write@1` through
the same portable request and result schemas. Select an explicit app storage
root, validate requests, and keep OS access behind named capabilities rather
than exposing arbitrary GPUI/Rust calls to the language.

Use GPUI async contexts or a separate worker for blocking I/O, then marshal
results to the session's owning UI thread. Do not require the interpreter's
internal values to be thread-safe or run multiple reducers concurrently.
Use generation-checked delivery and weak references where appropriate; a late
completion after cancellation or window close must not resurrect state.
Window ownership and multi-window session sharing are follow-up design work.

## Alternatives

These are candidate adapter strategies, not performance rankings.

| Candidate | Why consider it | Trade-off for Jisp |
| --- | --- | --- |
| GPUI | GPU-drawn, Flexbox-like layout, strong custom rendering, Apache-2.0 | Pre-1.0 API; semantic widgets and input need care; limited upstream mobile scope. |
| [Iced](https://github.com/iced-rs/iced) | Elm-style update/view, built-in controls, GPU and software renderers | Its update/task model must not duplicate Jisp reducer/effect ownership; layout mapping differs. |
| [Slint](https://slint.dev/faqs) | Declarative toolkit, compiled UI, desktop/embedded/mobile options | Another UI language/compiler boundary; runtime tree mapping and licensing need deliberate evaluation. |
| [Makepad](https://github.com/makepad/makepad) | Rust rendering engine, live-editable design DSL and broad platform ambitions | More toolkit-specific script/layout integration; test the platform and widget maturity needed by Jisp. |
| [Tauri](https://tauri.app/concept/process-model/) / [Dioxus desktop](https://dioxuslabs.com/learn/0.7/guides/platforms/desktop/) | Reuse web-style UI and native Rust logic | The documented desktop paths use a system WebView. Tauri could wrap the existing DOM host with less work; it does not meet the GPU-native UI objective. |
| Platform widgets | Direct OS accessibility/input and system appearance | Multiple host implementations; useful on mobile, but not a single desktop renderer. |

A small Iced spike with the same fixtures would test whether GPUI's low-level
control and style mapping justify its integration cost. Avoid maintaining
multiple experimental frameworks unless a measured benefit warrants it.

## Proof of concept before adopting GPUI

The current [roadmap](../roadmap.md) prioritizes interpreter/native-codegen
conformance. This is a proposed follow-up experiment, not a change to that
priority.

1. Extract a reusable Rust session from the Wasm-specific wrapper; run
   existing JUIR, browser and effect tests without changing observable behavior.
2. Build an optional desktop example with a counter and a static layout.
   Compare its state and structural output with the portable scenarios.
   Validate the chosen widget/style profile and unsupported features.
3. Exercise keyed editable rows, controlled text input, keyboard navigation,
   IME, accessibility, and a timer. Simulate clicks, input and cancellation
   in GPUI tests, then verify actual screen readers and input methods on
   shipped operating systems. Add tests for two equal leaf keys under
   different parents, reorder, unmount and late completions.
4. Profile snapshot versus patch-driven rendering using identical applications:
   a counter, 1,000-row list with one-row updates, and a scrolling 10,000-row
   list. Separate JUIR evaluation, adapter allocation/conversion, layout,
   presentation and capability processing. Do not claim virtualization
   eliminated evaluation unless the measurements demonstrate that.
5. Compare against the current DOM host and an equivalent minimal handwritten
   GPUI app; optionally repeat the counter/list in Iced. Report time to first
   interactive frame, idle/loaded memory (including helper processes), binary
   size, CPU/GPU usage, input-to-present latency (p50/p95/p99), frame pacing,
   allocations and JUIR reuse. Use release builds, the same data and viewport,
   pinned dependencies, stated OS/hardware and repeatable runs.

Adopt the adapter only when portable scenarios agree, keyboard and accessibility
behavior work, unsupported features fail clearly, the default Jisp build stays
GUI-free, and profiling shows adequate performance and maintainability.
If native input or dependencies dominate the maintenance cost, reconsider
Iced or the existing DOM host instead of turning Jisp into a widget toolkit.

Native Rust UI code generation is a separate later optimization. The current
[native compiler](../reference/native-rust.md) supports a subset of Jisp;
do not imply it compiles `ui.app` or GPUI today. Generate typed UI builders
only after the interpreter-backed contract is proven and conformance tests
cover every compiled operation.

## Sources

- [GPUI repository](https://github.com/zed-industries/gpui) and
  [independent repository announcement](https://zed.dev/blog/gpui-own-repository).
- [GPUI API reference](https://docs.rs/gpui/latest/gpui/),
  [list state](https://docs.rs/gpui/latest/gpui/struct.ListState.html) and
  [uniform list](https://docs.rs/gpui/latest/gpui/struct.UniformList.html).
- [GPUI macOS setup](https://gpui.rs/docs/platforms/macos/) and
  [web platform guide](https://gpui.rs/docs/platforms/web/).
- [GPUI Kit] and [GPUI Mobile].
- [Project Phoenix presentation], [PC Gamer] and [patch notes];
  [Discord early-access support article](https://support.discord.com/hc/en-us/articles/45653406599575-How-to-Try-Discord-Phoenix-with-Nitro-Early-Access).
- Alternative implementation sources are linked in the comparison above.

[views and elements]: https://gpui.rs/docs/concepts/views-elements/
[entities]: https://gpui.rs/docs/concepts/entities/
[contexts]: https://gpui.rs/docs/concepts/contexts/
[accessibility]: https://gpui.rs/docs/app/accessibility/
[testing]: https://gpui.rs/docs/concepts/testing/
[GPUI pipeline report]: https://zed.dev/blog/this-month-in-gpui-2026-11
[GPUI Kit]: https://github.com/longbridge/gpui-kit
[GPUI Mobile]: https://github.com/itsbalamurali/gpui-mobile
[Project Phoenix presentation]: https://www.youtube.com/watch?v=y1PDr15raAA
[PC Gamer]: https://www.pcgamer.com/hardware/discord-is-cutting-memory-usage-and-speeding-up-boot-times-joins-xbox-epic-steam-and-more-for-similar-upgrades-just-this-year/
[patch notes]: https://discord.com/blog/discord-patch-notes-december-14-2026
