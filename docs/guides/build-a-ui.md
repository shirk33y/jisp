[Jisp](../../README.md) / [Documentation](../README.md) / Guides

# Build a UI

Use `ui.html` to produce a string of escaped HTML. To handle clicks and
change state, jump to the [interactive counter](#update-driven-applications).

## Render a task list

This program turns two titles into an unordered list. `for` creates one
`todo-row` per title. The `text` form escapes each title before rendering.

```lisp test=ui.component-syntax mode=run
(component todo-row (title)
  (li
    (attr "data-id" title)
    (class "rounded" "px-2")
    (span (text title))))

(component todo-list (titles)
  (ul
    (attr "aria-label" "Tasks")
    (for title titles
      (todo-row title))))

(export main
  (fn ()
    (ui.html (todo-list (list "Plan" "Ship")))))
```

After the [quick start](../../README.md#quick-start), run the
[complete file](../../examples/ui_components.lisp) from the repository root.

```sh
(cd demo && ../target/debug/jisp run ../examples/ui_components.lisp)
```

Look for two list items, `Plan` and `Ship`. The static renderer ignores
events and keys. Use the `on` directive in an interactive app.

## Components and elements

`(component name (parameters...) root)` defines a private function whose body
is one UI root. A call such as `(todo-row title)` is an ordinary function call
and, when placed in an element body, is a child. Component calls never imply a
property, attribute, or CSS class.

Host element names are intentionally finite and explicit. The current registry
contains `a`, `article`, `aside`, `button`, `div`, `footer`, `form`, `h1`,
`h2`, `h3`, `header`, `img`, `input`, `label`, `li`, `main`, `nav`, `ol`,
`option`, `p`, `section`, `select`, `span`, `strong`, `textarea`, and `ul`.
Those names are reserved as component names. Extending the registry is a core
language change, so every parser and host observes the same element set.

`(text expression)` creates an escaped text child. Any other expression in an
element body is a child expression; use a component call or a standard Jisp
expression that evaluates to a node. `(for ...)` is the list-producing child
form. `(if condition then-node else-node)` is valid both as a component root
and as a child expression; each branch is lowered as UI, so it may contain an
explicit host element or component call.

```lisp
(component status (visible)
  (if visible
    (div (class "status-ok") (text "Connected"))
    (div (class "status-warn") (text "Offline"))))
```

## Explicit directives

Metadata is never inferred from spelling. In particular, a hyphen does not
turn a name into a class: `aria-label`, `data-id`, and `http-equiv` belong in
`attr` when they are HTML attributes.

| Form | Meaning |
| --- | --- |
| `(attr name value)` | HTML attribute. `name` is a symbol or string; static HTML renders scalar values and omits `null`/`false`. |
| `(prop name value)` | Renderer property. The static HTML renderer currently serializes scalar props as attributes. |
| `(class name...)` | Enables each named utility class. |
| `(class-if name condition)` | Enables the named utility class only when the boolean condition is true. |
| `(on event (emit action))` | Creates a delayed handler. The interactive host supplies `event`, evaluates `action`, then passes that value to the app update function. Static HTML deliberately does not serialize it. |
| `(on event modifier... handler)` | Adds zero or more synchronous host policies before a delayed or explicit handler. `prevent-default`, `stop-propagation`, and `capture` are the supported modifiers. |
| `(on event handler)` | Stores an explicit function handler for an interactive host. Use this when the handler needs more than one expression. |
| `(key value)` | Stores a scalar (`str`, number, or `bool`) identity key for reconciliation. Static HTML deliberately ignores it. |
| `(for binding collection child)` | Maps `child` over `collection`; nested result lists are flattened as children. |

Each directive belongs directly inside a host element. Names must be unique
within their own directive category; a duplicate `attr`, `prop`, `class`, or
`on` name is a lowering error. There can be only one `key` directive. Keys are
unique among rendered sibling children in an interactive host; duplicate keys
are rejected before a tree is sent to that host. Use a stable domain identifier,
not a list index, whenever list items may be inserted, removed, or reordered.

`emit` is only valid as the handler argument of `on`. It introduces an implicit
single `event` argument, so input values can be turned into actions without
browser state leaking into the update function:

```lisp
(input
  (prop value (. state "draft"))
  (on input (emit (Draft (. event "value")))))
```

Event modifiers are evaluated by the host **before** Jisp receives its portable
event snapshot. They are not reducer effects, because a reducer cannot cancel
a browser default action after dispatch has completed. Use them only for the
corresponding host-event behavior:

```lisp
(form
  (on submit (prevent-default) (emit (Save draft)))
  (button (prop type "submit") (text "Save")))

(button
  (on click (stop-propagation) (emit (MenuToggle menu.id)))
  (text menu.title))
```

`capture` installs the listener during the capture phase; it is mainly for
router or analytics boundaries. The browser playground applies these policies
synchronously and then sends only `type`, `value`, `checked`, and `key` to
Jisp. It never passes a DOM event object or exposes arbitrary DOM methods.

## Update-driven applications

Open the [playground](https://shirk33y.github.io/jisp/), select Lisp and
replace the source with the example below. Click the button to change
`Count: 0` to `Count: 1`. The final `ui.app` form connects three definitions.

`init` is the initial state. `update` takes the state and an action and returns
the next state or a [`ui.result`](../reference/ui-effects.md#reducer-outcome) with commands
and subscriptions. `app` is a component of type `(state) -> ui.node`. Name the
component directly in the declaration.

```lisp test=ui.update-example mode=check
(type Action (Increment))

(def init (obj "count" 0))

(defn update (state action)
  (case action
    ((Increment) (obj.set state "count" (+ (. state "count") 1)))))

(component counter (state)
  (button
    (on click (emit Increment))
    (text (str "Count: " ,(str.from (. state "count"))))))

(ui.app init update counter)
```

## Portable UI tests

In the playground, append this scenario to the [counter above](#update-driven-applications) to
exercise the declared `ui.app`. Click **Run tests** to verify the result.

```lisp
(ui.test "counter updates"
  (assert (= "<button>Count: 0</button>" (ui.test.html)))
  (dispatch Increment)
  (assert (= (obj "count" 1) (ui.test.state))))
```

`dispatch` sends a plain Jisp action to `update`. Compare an expected value
with exactly one accessor in each equality assertion. Accessors expose the next
state, static HTML, renderer-neutral `ui.test.tree`, or the commands and
subscriptions declared by the most recent dispatch through
`ui.test.commands` and `ui.test.subscriptions`. Resource assertions do not
execute capabilities. A test can instead configure a deterministic fake host
with `(supports "capability" version)`, then use `deliver` or `deliver-error`
to materialize the declared completion action and run the normal reducer. Each
observation also verifies that the reference component value and JUIR agree.
These forms are removed before an app is rendered, and the same runner is
available from the playground's **Run tests** button. See
[Testing](../internals/testing.md) for fixture locations and cross-syntax generation.

Next, try [local state](../reference/ui-effects.md#local-component-state) or [a timer](../../playground/examples/effects.lisp). For host implementation details, see [the UI runtime](../internals/ui-runtime.md).
