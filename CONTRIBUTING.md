# Contributing to Jisp

Start with the [open tasks](docs/roadmap.md#next). The
[architecture guide](docs/internals/architecture.md) maps each part of the
compiler to its crate.

## Where to make a change

| Change | Update together |
| --- | --- |
| Source syntax | The relevant reader and [cross-syntax tests](docs/internals/testing.md#cross-syntax-semantic-parity) |
| Language behavior | Shared Core IR, type checker, evaluator, [language reference](docs/reference/language.md) and portable fixtures |
| Built-in function | Runtime operation, evaluator wrapper, prelude type, [library entry](docs/reference/standard-library.md) and tests |
| Native Rust support | Code generator, [support table](docs/reference/native-rust.md), inventories and [integration tests](docs/internals/testing.md#native-conformance) |
| UI behavior | [UI scenarios](docs/internals/testing.md#portable-ui-scenarios) and the relevant host checks |

Add a regression test when fixing a bug. For changes to public behavior,
follow the [compatibility policy](docs/reference/compatibility.md).
Use [Conventional Commits](https://www.conventionalcommits.org/), for example
`docs(cli): explain package lookup`.

## Run checks

Follow the [local check sequence](docs/internals/testing.md#local-checks)
from the workspace root. Run the complete workspace suite and then the
separate proc-macro suite. The [CI workflow](.github/workflows/ci.yml)
also exercises the Wasm playground and the component hosts.

## Write documentation

- Start with the reader's task. Show the code, where to put it and the
  expected result. Link to the reference for details.
- Use lowercase ASCII names with hyphens, such as `embed-in-rust.md`.
  Keep `README.md` for directory entry points, `CONTRIBUTING.md` for this
  guide and [`AGENTS.md`](AGENTS.md) for agent instructions.
- Link new pages from the [documentation index](docs/README.md) or
  [research index](docs/research/README.md). Use relative paths.
- [Tag runnable examples](docs/internals/testing.md#documentation-examples)
  and keep drafts and research separate from implemented behavior.
