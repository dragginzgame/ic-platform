# Independent Types release qualification

The maintainer selected independent Types release after retained-contract,
packaged-crate and real-consumer qualification. Production consumer migration
remains a separate gate. The existing [Principal](types-principal.md),
[Account](types-account.md) and [consumer](types-consumer.md) obligations remain.

## Real consumer boundary

`make qualify-types-auth-archive` archives the unchanged Auth workspace at
[Auth commit 5c242bd](https://github.com/dragginzgame/ic-auth/tree/5c242bdda39e4b4a6acef560ab6b479ba7b615d2/crates/ic-auth-protocol-types)
and selects its passive protocol-types crate 0.45.0. CI checks out the same
revision under `target/auth-source`.
[Platform #53 — Use current Auth protocol types for the packaged Types check](https://github.com/dragginzgame/ic-platform/issues/53)

The runner prepares and extracts the Cargo Types archive, then selects the
extracted package through a Cargo patch in the disposable Auth checkout. A
separate witness links Auth's original crate against that same extracted
package. The extraction adds a `[workspace]` marker for Cargo discovery.
Auth's manifests and source and the original archive bytes stay intact.

Independent assertions construct Auth's real PortableClaims using Types Principal
and Account.owner, cross public boundaries without byte conversion, and check
literal identity bytes and opt-in SHA-224 self-authentication. Both default and
self-authentication configurations run native and import-free standalone Wasm.
Metadata admits exactly one Types identity. Archive all-feature Clippy runs native
and Wasm, and archive tests run native. Each attempt records source/tree identity,
archive and lock SHA-256, compiler, Node and Wasm hashes under `target/types-auth/`.

The published-oracle consumer additionally checks every Principal length against
every one-bit Subaccount (7,680 cases), rendering, parsing, case handling and typed
Principal refusals. Earlier literal and Serde token fixtures remain independent
expected-value evidence. Upstream cryptography is reused, not reimplemented.

This qualifies the passive model's canonical identity crossing. It does not
qualify Auth's whole application, credentials policy, ECDSA integration or deployed
migration. Runtime crossing tests similarly establish only the local exact-source
identity boundary, not release readiness of Runtime.

## Release evidence

The executable [profile catalog](../../ci/types-release-profiles.json) retains
Types' obligations. The complete release collector now runs these with the other
product obligations in one serial Make graph; see the
[current flow](../development.md#qualification-and-publication-flow--platform-26).

The obsolete Types-only publisher assumed every other product was unpublished
and reran its catalog. It has been retired. `types-publication-admission` now
selects Types through the same receipt/registry/archive admission as every other
group, requiring an explicit complete `RELEASE_RECEIPT`. The supported publisher
is `make publish RELEASE_GROUP=types PACKAGE=ic-platform-types RELEASE_RECEIPT=…`.

Main CI runs `check-release-evidence` on Linux x86-64 and Apple Silicon,
retaining admission refusal coverage without a duplicate Types workflow or
`check-types-publication` alias. Affected tooling changes run the same target.
The regression target is
excluded from the Types release catalog; fresh real audit and publication
admission still execute for every release. The tests preserve dirty source,
repository, annotated/remote tag, package eligibility, registry, audit and failed
qualification refusals. The retired prohibition on other publishable products
is superseded by exact one-package selection and release-group ownership.
Shared still owns dispatch and uncertain-upload custody. Final registry bytes
must match the admitted archive and selected clean VCS source. Simulated effects
qualify wiring only; live host/archive/registry evidence remains separate.
