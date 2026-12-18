[Jisp](../../README.md) / [Documentation](../README.md) / Reference

# Packages and registry policy

Create a package with [`jisp init`](cli.md#run-a-program). The generated
`jisp.toml` names the entry file. Add a `[dependencies]` section to use
other modules outside the package.

```toml
[package]
name = "app"
version = "0.1.0"
entry = "main.lisp"

[dependencies]
math = { path = "../math" }
```

Run `jisp run` from the package directory. The CLI reads `[package].entry`
even when an explicit source path overrides it. `jisp lock` resolves the
entry and writes the source paths and registry entries used by its import
graph to `jisp.lock`.

## Manifest schema

- `[package].name`: package name for humans and future registry identity.
- `[package].version`: package version string. `jisp init` writes this value.
  Local path resolution ignores it.
- `[package].entry`: source file to run or lock when no explicit file is given.
- `[dependencies].name = "../path"`: shorthand local path dependency.
- `[dependencies].name = { path = "../path" }`: explicit local path dependency.

## Local imports

For `(import math "math")` the resolver first checks the importing file's
directory for `math`, then tries `.lisp`, `.jisp`, `.ws`, `.json`, `.yaml` and
`.yml` in order. If no local module matches a single name, it looks for a
dependency in `jisp.toml` in that directory and its ancestors. Dependency
paths are relative to the manifest. Use [`jisp check --deps`](cli.md#check-and-format)
to see the resolved paths.

## Offline registry

To use a local registry instead of the path dependency above, replace its
`[dependencies]` section with the following and supply the actual SHA-256
digest of the source file.

```toml
[dependencies]
math = { registry = "../registry", package = "math", version = "1.2.3", checksum = "sha256:<hex-encoded digest>" }
```

`jisp lock` can populate the cache from a local index or reuse a matching
lock entry. For the example above, the registry portion of `jisp.lock` looks
like this.

```toml
version = 1

[registry.math]
registry = "../registry"
package = "math"
version = "1.2.3"
source = ".jisp/cache/math-1.2.3.lisp"
checksum = "sha256:<hex-encoded digest>"
```

The resolver matches `[registry.math].version` against the manifest requirement,
reads `source`, verifies `checksum`, and then treats the cached file as the
imported module. Missing lock entries, version mismatches, and checksum
mismatches are hard errors. `registry` and `package` are recorded for
auditability and future index/fetch tooling; current resolution is intentionally
driven by the locked source and checksum.

A locked `source` must resolve inside the package directory. Absolute paths,
parent-directory escapes, and symlink targets outside that directory are
rejected before the cache is read.

`jisp lock` preserves and normalizes registry entries that are already present,
valid, and used by the import graph. If `registry` points to a local directory,
`jisp lock` can also populate `.jisp/cache` from a file registry index:

```text
registry/
  math/
    1.2.3.toml
  math-1.2.3.lisp
```

```toml
# registry/math/1.2.3.toml
source = "math-1.2.3.lisp"
checksum = "sha256:<hex-encoded digest>"
```

The copied cache file is recorded in `jisp.lock` as a deterministic
`.jisp/cache/<package>-<version>.<ext>` name. Unsafe package/version spelling
is normalized and receives a short stable digest suffix, so distinct registry
coordinates cannot collide in the cache.

The index maps a package and version to a source file relative to the registry
root. A checksum must appear in the index or manifest. If both specify one,
they must agree and match the source bytes.

## Checksum policy

Every locked registry entry records a SHA-256 checksum. The resolver verifies
the cached bytes on use. A mismatch fails resolution. Local path imports
can resolve directly from disk without a registry lock.

`jisp lock` rejects HTTP and HTTPS registry lookups when it needs a new
entry. The CLI and proc macros never download registry sources. See the
[offline tests](../internals/testing.md#offline-package-determinism) and
[roadmap](../roadmap.md#intentionally-deferred) for the current boundary.
