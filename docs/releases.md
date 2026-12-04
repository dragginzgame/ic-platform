# Releases

[Published packages](../README.md#choose-a-published-crate) ·
[Group changelogs](../CHANGELOG.md) ·
[Earlier release and registry evidence](https://github.com/dragginzgame/ic-platform/blob/2765be25c8063ceda761e210fadeb9e6fcc97bfe/docs/releases.md#release-history)

## Release qualification prerequisites

Prepare the [repository tools](development.md#setup-and-dependencies), the
checkout-local ICP tools, and the admitted PocketIC server. Fetch the locked
dependencies for both workspaces before running the full qualification catalog.

```sh
make install-tools tools-check
make install-ic-tools ic-tools-check
cargo fetch --locked
cargo fetch --locked --manifest-path qualification/Cargo.toml
make install-runtime-server runtime-server-check
```

Source-qualified consumers run from archives of pinned commits. Each source
checkout must contain the commits selected by its runners. The checked-out
branch can differ. Set these environment variables before qualification when
the checkouts are outside the default sibling paths.

| Source | Default checkout | Commit selection |
| --- | --- | --- |
| `AUTH_SOURCE` | `../ic-auth` | Both pinned commits. [Passive Types archive](../qualification/types-auth/qualify.mjs) · [Crypto and installed Runtime](../qualification/auth-consumer.mjs) |
| `QUERY_SOURCE` | `../ic-query` | [Query qualification runner](../qualification/query-hard-cut.mjs) |
| `STORAGE_SOURCE` | `../ic-storage` | [Storage Runtime qualification runner](../qualification/storage-runtime/check.mjs) |

## Current release procedure

1. Select the affected group in [the release catalog](../ci/cargo-release-groups.json).
   Give Types, Protocol, Platform, and the coordinated Runtime group their own
   versions and changelog entries. For documentation or tooling changes whose
   package contents and public dependency requirements are unaffected, run the
   focused checks and deliver the source to GitHub.
2. Use the selected group's prepared version for both GitHub delivery and
   registry publication. Prepare its changelog, manifests and locks together
   during development. Complete the prerequisites above. From the exact clean release commit,
   run `make qualify-release` once. Use the `RELEASE_RECEIPT` path it prints.
   The receipt binds both fresh lockfile audits and the complete qualification
   catalog to the source, compiler, and host.
3. Deliver the qualified commit and its annotated group tag to GitHub. Use
   `make publish RELEASE_GROUP=… PACKAGE=… RELEASE_RECEIPT=…` once per package.
   In a Runtime release, publish the guard and macros before Runtime. The
   optional `make publish-check` performs a separate dry run.
4. Independently compare the registry index checksum and downloaded archive
   against the admitted package and tagged source. If upload status is uncertain,
   reconcile the retained attempt with the registry before retrying. Start the
   next version with the next development batch.

See [qualification and publication details](development.md#qualification-and-publication-flow--platform-26)
for prerequisites, evidence, and recovery. Hosted CI reports its results separately.
