[Jisp](../../README.md) / [Documentation](../README.md) / Guides

# A tour of Jisp

Three CI jobs took 12, 35 and 45 seconds. Each job has a budget of 30 seconds.
How much time did they spend over budget in total?

From a [checkout](../getting-started.md#create-a-package) with Rust installed,
run `cargo run --locked -p jisp-cli -- repl`. Paste the code blocks in order
at the `jisp>` prompt. The block below each example shows what Jisp prints.
Keep each expression on one line.

[Calls](#call-a-function) · [Lists](#name-the-durations) ·
[Functions](#calculate-the-overrun) · [Map](#apply-it-to-every-job) ·
[Fold](#add-up-the-extra-seconds) · [Results](#look-up-a-job)

## Call a function

To subtract the budget from the longest job, put the operator first.

```lisp
(- 45 30)
```

```text
15
```

Try `(- 12 30)`. The result is `-18`. A fast job shouldn't cancel out a
slow one, so we'll need to turn negative values into zero.

## Name the durations

`def` saves a value for later. Only the second line prints anything.

```lisp
(def seconds (list 12 35 45))
(list.len seconds)
```

```text
3
```

## Calculate the overrun

`defn` gives a function a name. Read its body from the inside out.
Subtract 30, then pick the larger of zero and the difference.

```lisp
(defn overrun (t) (math.max 0 (- t 30)))
(overrun 12)
(overrun 45)
```

```text
0
15
```

What happens right at the limit? Try `(overrun 30)` before moving on.

## Apply it to every job

Pass the function itself to [`list.map`](../reference/standard-library.md#listmap).
Jisp calls it once per job. Check the original list afterwards.

```lisp
(def extra (list.map overrun seconds))
extra
seconds
```

```text
[0, 5, 15]
[12, 35, 45]
```

## Add up the extra seconds

[`list.fold`](../reference/standard-library.md#listfold) starts with `0`.
Its first argument is an anonymous function. It takes the running total
and the next item, then returns the new total.

```lisp
(list.fold (fn (total item) (+ total item)) 0 extra)
```

```text
20
```

The second job ran 5 seconds over and the third ran 15 seconds over.
Try replacing `extra` with `seconds` to find the total running time.

## Look up a job

How long did the last job take? [`list.get`](../reference/standard-library.md#listget)
counts from zero. Ask for the third job and then a fourth.

```lisp
(list.get seconds 2)
(list.get seconds 3)
```

```text
[ok, 45]
[err, list index is out of bounds]
```

Use [`case`](../reference/language.md#pattern-matching) to handle both
outcomes. The first branch passes the duration to `format-seconds`, which adds
the unit. The second ignores the error with `_` and returns a message.

```lisp
(defn format-seconds (t) (str.cat (str.from t) "s"))
(defn report (i) (case (list.get seconds i) ((ok t) (format-seconds t)) ((err _) "no job")))
(report 2)
(report 3)
```

```text
45s
no job
```

Type `:quit` to leave the [REPL](../reference/cli.md#repl-and-editor).
Next, [write a program in a file](../getting-started.md) or
[compare Jisp with Rust](jisp-for-rust-users.md).
