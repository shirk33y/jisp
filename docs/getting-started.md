[Jisp](../README.md) / [Documentation](README.md) / Getting started

# Filter HTTP responses

Given `[200, 503, 404, 500]`, find the server errors and count them.
You need Rust, Cargo and a POSIX shell. If you already ran the
[README example](../README.md#a-first-example), skip to [counting](#count-the-errors).

## Create a package

```sh
git clone https://github.com/shirk33y/jisp.git
cd jisp
cargo build --locked -p jisp-cli
./target/debug/jisp init demo
(cd demo && ../target/debug/jisp run)
```

The last command prints `Hello from Jisp`. The parentheses keep your shell
at the repository root for the rest of the tutorial.

Inside `demo/`, `jisp.toml` selects the entry file, `main.lisp`. The CLI
looks for the manifest in its working directory, even when you pass it a
source path.

## Find the server errors

Replace `demo/main.lisp` with this program. The `and` form keeps a code
only if it falls in the range from 500 through 599.

```lisp test=tutorial.filter-errors mode=run
(export main
  (fn ()
    (list.filter
      (fn (code) (and (>= code 500) (< code 600)))
      (list 200 503 404 500))))
```

Check the types and run it.

```sh
./target/debug/jisp check --types demo/main.lisp
(cd demo && ../target/debug/jisp run)
```

The result is `[503, 500]`. Read the expression from the inside out.

1. `(list 200 503 404 500)` creates a list of integers.
2. `(fn (code) ...)` takes a code and returns a boolean. Both comparisons
   must pass. `404` fails the first one.
3. `list.filter` calls that function for each item and keeps the matches in order.
4. `export` makes `main` public. `(fn () ...)` defines a function with no
   parameters, which the CLI calls to get the result.

## Count the errors

Move the predicate into a named function, `server-error`. The `let` form
binds the filtered list to `errors`. Replace the file with this version.

```lisp test=tutorial.count-errors mode=run
(defn server-error (code)
  (and (>= code 500) (< code 600)))

(export main
  (fn ()
    (let (errors (list.filter server-error (list 200 503 404 500)))
      (list.len errors))))
```

```sh
(cd demo && ../target/debug/jisp run)
```

You should see `2`. Add `599` and `600` to the list and run it again.
The count rises to `3` because `600` is outside the range.

## Catch a mistake

Change `500` in the list to `"500"`. Run the type checker again.

```sh
./target/debug/jisp check --types demo/main.lisp
```

Expect a type error. Quotes turn the code into a string, and the predicate
compares each item with integers. Remove the quotes and check again.
If you get another error, see [Troubleshooting](guides/troubleshooting.md).

## Next steps

- [Take the language tour](guides/language-tour.md) to work through a problem in the REPL.
- [List operations](reference/standard-library.md#list) include `map`, `fold` and `some`.
- [Source formats](reference/source-formats.md) shows the same program in Lisp, `ws`, JSON and YAML.
- [Task pipeline](../examples/task-pipeline/main.lisp) splits a program into two modules.
