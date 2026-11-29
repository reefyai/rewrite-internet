# Component direction

The initial inventory is [catalog/components.json](../catalog/components.json).
It records what RI retains initially, uses as supporting tooling, targets for a
rewrite, or has explicitly not adopted. These are scope decisions, not claims
that replacements exist or have passed release gates. Example project names are
capability baselines, not a list of installed or approved dependencies.

## Read the catalog

Use the existing Rust CLI locally, without network access, GitHub credentials or
another service:

```sh
cargo run --locked -- components
cargo run --locked -- components --json
cargo run --locked -- check
```

The JSON output can feed a component directory or website-map build. This PR adds
the offline catalog and checks; it does not change the current website or connect
its map to this file. `ri components [--json] [path]` reads an explicit checkout.

The format uses the existing serde/serde_json dependencies. `schema_version` is
1. Each component has a stable `id`, `name`, `domain`, `disposition`, `scope`,
`examples` and optional `implementation_repository`. Unknown fields, versions,
dispositions, duplicate/invalid IDs, malformed repository links, symlinked catalog
inputs and oversized documents are rejected. `ri check` validates the catalog
when present; older fixtures without a catalog remain supported.

The four disposition values are:

- `retain-initially`: hardware-dependent foundations and Reefy's initial delivery
  system. Retention is not a promise never to revisit them.
- `supporting-tool`: build, source hosting, coordination, verification and website
  infrastructure used during the transition. Tooling can later become a bounded
  rewrite target; do not remove an independent verifier before a substitute exists.
- `rewrite-target`: intended replacement scope above the retained foundation.
  Work still needs a bounded task, specification, baseline and evidence.
- `not-adopted`: an explicit current exclusion. Backstage's platform and descriptor
  format are both excluded; use the existing Rust CLI and JSON files instead.

A component can have more than one role over time. This inventory gives its
current primary direction; record overlapping roles, shipped dependencies and
approved exceptions in its specification or reuse assessment. A null implementation
repository means no implementation repository has been assigned in this inventory;
it must not be rendered as an implemented component.

## Boundaries that remain explicit

Keep the Linux kernel, drivers, firmware and vendor accelerator support initially.
Use Reefy's immutable host and A/B update model to deliver and recover incremental
userspace replacements. A rewrite must preserve user data and test upgrades,
skipped versions, interrupted migrations, restore and defined downgrade behavior.

The rewrite targets include system services; isolation and orchestration; networking
and observability; databases; AI/backends and application frameworks; desktop and
browser software; business applications; messaging/social; media, streaming and
camera/NVR software; scientific software; and cybersecurity products/tooling.

Container, native-process and Wasm boundaries are not settled by this catalog.
Kernel retention does not mean arbitrary existing userspace must stay forever.
The Rust direction does not remove browser compatibility requirements or existing
native/vendor dependencies. New implementations need an explicit compatibility
boundary and a measured comparison, not only a language change.

GitHub stores live task assignment state. The catalog is not a competing claim
system, package manager, dependency lockfile or release manifest. Cargo continues
to manage Rust package dependencies. Future system releases must pin exact code,
artifacts and data-compatibility contracts separately from this direction list.

As actual components gain reviewed boundaries, assign their implementation repos
here. Keep source, canonical component specs and tests together in those repos;
keep large generated artifacts in retained artifact storage with manifests/hashes.
Do not create placeholder repositories or fetch/run remote code while listing the
catalog. For tradeoffs and escalation, see [the policy](reuse.md).

## Reproduce the catalog CLI comparison

The pre-catalog revision is `d062f36c6ec7a58b0ac458dbd674a0a2492e9c39`.
The same committed `catalog_cli_exports_offline` test must fail there because the
old CLI emits help instead of JSON, and pass on this catalog implementation.
Copy the test into an exported baseline and keep its build directory separate:

```sh
baseline_dir=$(mktemp -d /tmp/ri-catalog-baseline.XXXXXX)
git archive d062f36c6ec7a58b0ac458dbd674a0a2492e9c39 | tar -x -C "$baseline_dir"
cp tests/components.rs "$baseline_dir/tests/components.rs"
CARGO_TARGET_DIR="$PWD/target/catalog-baseline-build" cargo test --locked --manifest-path "$baseline_dir/Cargo.toml" --test components catalog_cli_exports_offline
```

The last command must return a failing test with `ri components must emit catalog
JSON`. Then run `cargo test --locked` in the current checkout. The test suite also
checks invalid entries and preserved foundation/Backstage decisions. Record the
exact PR revision and CI run alongside results; local logs can remain under the
ignored `target/` directory. Build artifacts must not be shared between baseline
and candidate packages with the same binary names.
