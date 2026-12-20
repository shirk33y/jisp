[Jisp](../../README.md) / [Documentation](../README.md) / Reference

# UI commands, subscriptions, and ownership

A [counter](../guides/build-a-ui.md#update-driven-applications) only needs
to update its state. To save that state or start a timer, return `ui.result`
from the reducer. The host performs the work and sends back an action.

| Need | Use | Playground example |
| --- | --- | --- |
| Save a draft once | `ui.command` | [Storage write](../../playground/examples/effects.lisp) |
| Receive repeated ticks | `ui.subscription` | [Timer](../../playground/examples/effects.lisp) |
| Keep state inside one mounted component | `ui.local` | [Local state](../../playground/examples/local-state.lisp) |
| Own commands in a component | `ui.local.result` | [Local effects](../../playground/examples/local-effects.lisp) |

See [browser capabilities](#playground-browser-provider) for request formats
and [testing](#capability-negotiation-and-testing) for simulated completions.
Event modifiers such as `prevent-default` take effect synchronously.

[Reducer](#reducer-outcome) · [Ownership](#subscriptions-and-local-ownership) ·
[Wasm API](#wasm-host-api) · [WIT prototype](#wit-boundary-prototype)

## Reducer outcome

Returning plain state clears the reducer's resource lists. To declare the
next set of resources, return the following form.

```lisp
(ui.result next-state commands subscriptions)
```

The two resource lists are nominal: only `ui.command` values may appear in
`commands`, and only `ui.subscription` values may appear in `subscriptions`.
Create those values with the canonical constructors:

```lisp
(ui.command "save:42" "storage.write" 1
  (obj "key" "draft:42" "value" (obj "title" "Plan"))
  true
  (ui.action-result "Saved" (list 42))
  (ui.action-error "SaveFailed" (list 42)))

(ui.subscription "clock" "timer.tick" 1
  (obj "every-ms" 1000)
  false
  (ui.action-result "Tick" (list))
  (ui.action-error "ClockFailed" (list)))
```

Their arguments are
`(id capability-name capability-version request replace on-ok on-error)`.
`id` and `capability-name` are nonempty strings, version is a positive `u32`,
`replace` is a boolean, and request is JSON-shaped portable data. The resulting
descriptor has exactly `kind`, `id`, `capability {name, version}`, `request`,
`replace`, `on-ok`, and `on-error`; callers cannot forge a partially valid
object through the typed `ui.result` surface. `ui.action` creates a tagged
variant template with static fields. `ui.action-result` and `ui.action-error`
append a reserved portable placeholder for the host result or `{code, message}`
error, respectively. They are data templates, never callbacks. `ui.result`
only declares work. It neither runs a capability nor lets a view register work.

Type checking connects all three `ui.app` bindings: `update` receives the init
state as its first argument and returns either that state or
`ui.update-result(state)`; `app` receives that state and must return `ui.node`.
This makes `(ui.result ...)` invalid as a component result and preserves a pure
view boundary.

## Command identity

The application chooses a stable `id` for each command or subscription.
The runtime adds its `owner`. The combination `(kind, owner, id)` identifies
the resource. Two components can both use `"save"`, and a single owner can
use the same id for a command and a subscription.

The [constructor](#reducer-outcome) specifies the capability name and version,
request, replacement flag and completion templates. The host validates the
request and controls permissions. See the [app](../../playground/examples/effects.lisp)
and [local component](../../playground/examples/local-effects.lisp) examples.

## Reconciliation and cancellation

After a reducer produces state and UI patches, the host normalizes desired
commands by `(owner, id)`, diagnoses duplicates, retains an active command only
when capability and normalized request match, cancels removed work, replaces
changed work when allowed, and starts new work.

Each start receives an opaque `generation`. Completion reaches `update` only if
`(owner, id, generation)` is still active. A late completion after cancellation
or replacement is deterministically ignored, even when an external system could
not cancel underlying work.

## Subscriptions and local ownership

A subscription is a desired long-lived event source, not a command that runs
forever. It uses the same identity/reconciliation rules and yields many actions
until removed. The app and every mounted local scope may own resources through
a complete, not leaf-only, instance path:

```text
OwnerPath = app | app / Component(template-id, key) / ...
```

The entire ancestry is part of the key, so two `todo-row` instances with key
`"42"` below different parent components cannot collide. Unkeyed dynamic rows
lose their local state when the collection changes. A keyed `for` retains an
instance on moves, disposes its resources once on removal, and replaces it when
component type changes. This avoids hook-order semantics.

### Local component state

`ui.local` is an opt-in, executor-owned state cell for interaction that does
not belong in the application model. Its deliberately explicit callback shape
keeps the value and setter lexical, rather than assigning identity by call
order:

```lisp
(component disclosure (title body)
  (ui.local false (fn (open set-open)
    (section
      (button (on click (emit (set-open (not open))))
        (text title))
      (if open (p (text body)) (span (text ""))))))
```

The setter produces private, portable data. The JUIR/browser executor accepts
it only when the invoking event handler carries the identical opaque local
instance id; otherwise an event result remains an ordinary action for the app
reducer. A local update rerenders without calling `(update app-state action)`.
The cell is initialized once, retained while its component path remains
mounted, and discarded on unmount, so remounting starts from `initial`.

The executor also derives an instance path from a keyed `for` row's evaluated
root `key`, including through a component call and `ui.local` wrapper. Moving a
valid keyed row therefore retains its local cell; removing it discards the
cell. An unkeyed dynamic row is deliberately reset whenever the collection
changes rather than risking state moving to a different item by index. Each
mounted local scope also carries an opaque `OwnerPath` with complete component
ancestry plus a synthetic local-scope segment. The JUIR-to-host event boundary
checks that identity before accepting a setter result.

### Local commands and subscriptions

An event inside `ui.local` can atomically update its local state and replace
that scope's complete desired resource snapshot:

```lisp
(ui.local false (fn (saving set-saving)
  (button
    (on click
      (emit
        (ui.local.result true
          (list
            (ui.command "save" "storage.write" 1
              (obj "key" "draft" "value" draft) false
              (ui.action-result "Saved" (list))
              (ui.action-error "SaveFailed" (list))))
          (list))))
    (text "Save"))))
```

`ui.local.result` is accepted only from the event handler's mounted local
scope. It receives `(next-state commands subscriptions)`, uses the handler's
opaque complete owner path, and makes `commands`/`subscriptions` the whole next
snapshot for that one scope. `(set-state next-state)` is the shorthand that
changes only the local state and retains that scope's existing declarations.
This keeps effect declarations out of `view` while allowing two sibling rows to
use the same resource id without collision.

`desired_resources` includes an opaque `owner` for every app or local resource.
Use [`deliverOwnedEffect`](#wasm-host-api) for local completions. A current completion
materializes its declared action and runs the ordinary application `update`.
If the local scope unmounts, its resources are reconciled away and a late
completion is ignored. Local completion actions do not mutate local state
directly; use the app reducer for durable result handling.

## Capability negotiation and testing

Applications declare required capability names and minimum versions. A missing
required capability is a diagnostic, never silent browser-only behavior.
Failures are JSON-shaped `result` data with stable codes; raw exceptions and
host objects cannot enter Jisp.

Every test host supplies a deterministic fake trace:

```text
start(owner, id, generation, request)
cancel(owner, id, generation)
deliver(owner, id, generation, result)
dispose(owner)
```

`FakeHost` implements `start`, `cancel`, and delivery/late-delivery
classification for commands and subscriptions. It preserves explicit
JSON-shaped success/failure deliveries, validates versioned capabilities,
rejects duplicate `(kind, owner, id)` triples atomically, preserves equal active
requests, requires explicit replacement permission, and ignores a completion
whose generation is no longer active. `reconcile_resources` validates both
desired lists before changing either one. `dispose(owner)` cancels every command
and subscription in that full keyed component/app ownership subtree and is
idempotent. Disposing an ancestor therefore also disposes its descendants, but
not a sibling with the same terminal `(template, key)`. It is an in-memory
reference implementation, not a browser or native capability provider.

Tests cover success/failure, duplicate id, replacement, late completion,
owner disposal, subscription removal, cross-kind atomic validation, and
unsupported capability. Portable `ui.test` scenarios configure a fixture host
with `(supports "name" version)`, then use `(deliver command|subscription id
result)` or `(deliver-error command|subscription id code message)` to feed a
completion action through the ordinary reducer. Each capability provider
handles timeouts and cancellation for its own operations.

## Wasm host API

The [playground host](../../playground/app.js) uses the following sequence with
[`PlaygroundSession`](../../crates/jisp-wasm/src/lib.rs).

1. Load a `ui.app` program. Call
   `session.configure_effect_host(JSON.stringify(capabilities))` once.
   Each capability has a `name` and positive integer `version`. The runtime
   rejects a second configuration to preserve active generations.
2. Parse `session.desired_resources()` as JSON. The `jisp-ui-resources/1`
   envelope contains `commands` and `subscriptions`. Each active descriptor
   includes an opaque `owner` and a `generation`.
3. Start or cancel work as declarations change. Return completions for the
   current generation with `session.deliverOwnedEffect(kind, JSON.stringify(owner), id, BigInt(generation), JSON.stringify(completion))`.
   For app-owned work, `deliverEffect` omits the owner argument.
4. Parse the returned tree and read the desired resources again. A stale
   delivery fails at the Wasm boundary without calling the reducer.

A completion is either `{"ok": value}` or an error such as
`{"error": {"code": "permission-denied", "message": "Access denied"}}`.
The Wasm session reconciles declarations. The embedding host performs I/O,
while `run_tests` uses deterministic simulation.

## Playground browser provider

The playground opts in to the Wasm effect-host boundary and implements exactly
two capabilities. They are useful executable examples of the lifecycle, not a
permission model for arbitrary browser APIs:

| Capability | Resource kind | Exact request | Completion |
| --- | --- | --- | --- |
| `storage.write@1` | command | `{ "key": nonempty-string, "value": json }` | `{ "ok": { "key": string } }` after writing the JSON-encoded value to the playground page's `localStorage` |
| `timer.tick@1` | subscription | `{ "every-ms": integer, 10..86400000 }` | `{ "ok": 1 }`, `{ "ok": 2 }`, … at that interval |

Unknown fields, a wrong kind, a wrong version, or an invalid request complete
with a stable JSON-shaped error. A `localStorage` exception becomes
`host-failure`. Removing or replacing a timer clears its interval. The host
keys active work by `(kind, owner, id)` and only delivers a completion when the Wasm
runtime still reports the same opaque generation; this is defense in depth on
top of the runtime's own stale-delivery check.

The provider deliberately does **not** expose network, navigation, arbitrary
storage reads, DOM handles, or an evaluator. Add each future capability with a
versioned schema, explicit permission and cancellation policy, deterministic
fake-host tests, and a browser integration test.

## WIT boundary prototype

[`../wit/jisp-ui-capabilities.wit`](../../wit/jisp-ui-capabilities.wit) declares
the first Component Model boundary: version negotiation plus coarse
`storage-write`, `timer-sleep`, and `navigate` operations. It intentionally
does not expose the structural UI tree, DOM nodes, CSS tokens, event objects,
or individual patch writes. Each request is typed by its named capability; the
storage payload is canonical JSON selected and validated by that capability,
not a universal evaluator `Value` ABI.

`jisp-wit-check` is the local/CI conformance gate for this package. Its build
script generates independent Rust and C bindings for the exported
`jisp-ui-host` world into Cargo's `OUT_DIR`; its test verifies that both carry
the three operations and stable unsupported/permission error codes. CI also
asks the configured C compiler to syntax-check the generated C source. The
generated sources are deliberately ephemeral: WIT, not a checked-in binding,
is the source of truth. `FakeHost` exercises the same capability/version
discipline at runtime, but is not itself a generated WIT binding.

The separate `jisp-ui-capability-component` crate compiles a deterministic
`wasm32-wasip2` implementation of that exported host world. It supports only
request validation for `storage.write@1` and `timer.sleep@1`; navigation
returns `unsupported-capability`, and it intentionally does no I/O. CI builds
the component and invokes that exact artifact through two independent Component
Model hosts: the pinned Wasmtime CLI and JCO-transpiled JavaScript on Node.
[`scripts/verify-ui-capability-component-hosts.sh`](../../scripts/verify-ui-capability-component-hosts.sh)
checks the advertised capability list, successful storage/timer calls, invalid
requests, and the stable unsupported-navigation error in both hosts. The script
uses temporary generated JavaScript and npm dependencies only; WIT remains the
single checked-in ABI contract.

## Deferred decisions

- Portable `ui.test` steps for dispatching a local handler and asserting local
  resource ownership/lifecycle without a browser.
- Concrete browser/native capability schemas, permissions, timeout policies,
  and providers beyond the two narrow playground capabilities.
- Capability serialization choices for SSR/resume beyond the current
  JSON-shaped descriptors and completion templates.
- Optional AOT lowering of stable JUIR templates into host-language UI code.
  WIT describes this coarse capability boundary, never DOM patch operations.

See also [UI components](../guides/build-a-ui.md) and [deferred FFI design](../research/ffi.md).
