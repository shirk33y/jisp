[Jisp](../../README.md) / [Documentation](../README.md) / Internals

# UI runtime

## Lowered contract and host status

The lowerer produces an ordinary structural node with `tag` and, when present,
`attrs`, `props`, `classes`, `events`, `key`, and `children`. This is an
implementation contract for renderers, not the recommended source syntax.
`ui.html` renders the tag, attributes, properties, classes, text, and flattened
children with HTML escaping. It ignores `events` and `key` and rejects inline
`on*` attributes. Use the `on` directive for interactive events.

The [playground](../../playground/) runs the interpreter through `jisp-wasm`.
Switching between Lisp, JSON, YAML and `ws` converts the parsed module and
reloads it through the selected reader. Conversion drops comments because
the shared syntax tree does not retain them.

## Browser updates

The playground passes a JSON-shaped event to the selected Jisp handler.
For an application action it calls `update(state, action)`, then evaluates
the typed JUIR plan for `app(next-state)` through the Jisp evaluator.
The initial client-only
mount receives a versioned static JUIR skeleton plus the current structural
values for dynamic slots/blocks; the browser creates matching static elements
directly and never evaluates a Jisp expression. Later events send a batch of
text, element-metadata, child-list, or replacement patches. The browser host
applies those patches in place: it updates changed text, attributes,
properties, classes, and handlers, and retains/moves keyed sibling nodes. It
also numbers input events so an older patch cannot overwrite a newer in-progress
controlled edit. This preserves focused controls and their selection through
ordinary updates. The structural tree remains the semantic oracle and recovery
snapshot while the compiled JUIR runtime evolves.

The host delegates ordinary bubbling events from its root. It keeps a direct
listener only for `focus`/`blur` and handlers that require capture or synchronous
`stop-propagation`; `prevent-default` remains safe at the delegated root before
the browser default action. Removing or replacing a subtree releases its
delegated records, so no handler survives an unmount.

The playground executes two deliberately narrow browser capabilities through
the generation-safe Wasm host boundary: `storage.write@1` and
`timer.tick@1`. They demonstrate command persistence and a cancellable
subscription, with exact portable request schemas; network, navigation, and
general browser APIs remain out of scope. Reducer resource declarations,
deterministic test delivery, and the capability contract live in
[UI effects](../reference/ui-effects.md).
A UI component remains a pure function of its supplied state and props.

## Render metrics and reuse

For development diagnostics, `PlaygroundSession.metrics()` reports render
counts plus the latest JUIR slot, block, keyed-item, and component reuse counts.
`execution.componentDecisions` additionally names every visited component-call
boundary and reports either `reused` or `executed` with a stable reason:
`no-previous-output`, `unknown-changes`, `opaque-dependency`, or
`input-changed`. The browser host separately records DOM mounts, replacements,
text writes, element/child patches, and forwarded events. The playground
exposes the latest decision in its status pill and both JSON payloads as that
pill's tooltip. These counters are observability data, never a part of a
component's public result.

The cached executor also retains a component call's previous immutable input
values. If a caller expression is conservatively opaque but evaluates to equal
values, an entire component can still be reused only when every expression in
its compiled plan depends solely on its inputs (and keyed loop bindings).
Components with module-level or other opaque reads remain deliberately
re-executable; reuse is an optimization and never changes the structural-tree
result.

## Host APIs and mount plans

`PlaygroundSession.dispatch_patches(handler, event_json)` exposes the same update
batch for another browser or native host. `snapshot()` returns the complete
current tree only for initial mount or host recovery; it is not the normal
event-update path.

`PlaygroundSession.source_map()` returns the versioned
`jisp-ui-source-map/1` manifest for the compiled JUIR plan. Every entry carries
the component name, a stable compiler-plan path, source id, byte start/end, and
kind (`element`, `text`, `slot`, `event`, `if`, `each`, and related expression
locations). Paths describe immutable JUIR templates such as
`root.children.1.props.value`; they are intentionally not DOM paths or dynamic
list indices. A browser, native host, or editor can attach diagnostics to the
original source without parsing/evaluating Jisp or treating transient host nodes
as source identity.

`PlaygroundSession.mount_plan()` returns `jisp-ui-mount-plan/1`: a static
skeleton of elements/text plus explicit dynamic holes for `if`, `for`, component
calls, and opaque node values. Static attributes, properties, and class tokens
are included for inspection. The plan contains no expression code, closures, or
host objects; a host combines it with the initial structural value returned by
the canonical executor and falls back to that value for every dynamic hole.

JUIR mount protocols negotiate by exact name, including their major version:
the browser host accepts only `jisp-ui-mount-plan/1`, and
`NativeRegistry::negotiate_mount_protocol` selects only an explicitly offered
match. An unknown major version is a diagnostic, never a guessed layout or
silent downgrade. Capability negotiation remains separate: its `(name,
version)` pairs are declared through the WIT/effect-host boundary.

## Native adapter prototype

`jisp-ui::native` is an in-memory reference adapter for a deliberately small
semantic widget registry. It maps the structural tree to `Container`, `Text`,
`Button`, `TextInput`, `List`, `ListItem`, `Form`, and `Label` widgets, retains
utility classes as opaque style tokens, and retains event names as declarative
bindings. It has no DOM, CSS, JavaScript event, or toolkit dependency.

The registry intentionally does not support every Jisp element yet: for
example `img`, `a`, and `select` fail with `native host does not support Jisp
element ...`. Unsupported native attributes, properties, and events fail just
as explicitly. This is a contract/prototyping host, not a GUI backend; a future
platform adapter owns retained-widget mount/update/dispose operations and maps
only supported style tokens and capabilities.

For a concrete candidate and proposed implementation sequence, see the
[GPUI native backend research](../research/gpui.md). It is not an implemented host.

## Server rendering and hydration

`render_ssr(source)` and `PlaygroundSession.ssr()` return the versioned
`jisp-ui-ssr/1` payload: escaped `html`, serializable initial `state`, and the
same structural `tree` used by the interactive host. The embedding server owns
safe document serialization and activation. SSR HTML carries generated,
reserved `data-jisp-path` markers on elements and `data-jisp-key` markers on
keyed elements. They come from the tree rather than source attributes, so an
application cannot spoof a hydration anchor.

When a matching SSR tree already exists, the playground host attaches paths,
properties, and listeners in place; it does not overwrite `innerHTML`, replace
matching nodes, or reset browser-entered `value`/`checked` control state during
that first attachment. A later reducer update still writes a changed declared
property as usual. The playground's ordinary preview is client-only and mounts
the compiled static skeleton directly; an embedding server may instead seed a
matching SSR payload before invoking the same hydration path. A mismatching
server tree is rejected and recovered through the ordinary full-tree mount
rather than silently claiming hydration succeeded.

The playground's **Hydrate SSR** control runs this same path against a fresh
`jisp-ui-ssr/1` payload. It is a local server-first verification aid: it lets a
developer type into an input, hydrate the matching tree, and confirm that the
browser value remains intact until a reducer change intentionally writes it.

This proves the hydration contract locally; a production server-delivery
adapter, block-level SSR anchors, and resumability remain future work.

[Build a UI](../guides/build-a-ui.md) · [UI effects](../reference/ui-effects.md)
