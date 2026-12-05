# Query hard-cut qualification

For the supported command, source selection and archive replay, see
[current Query qualification](#current-query-qualification).

## Actual Query delivery reconciled — 17 November 2026

[Platform #4 — Complete Query’s hard cut from legacy Platform](https://github.com/dragginzgame/ic-platform/issues/4)
is satisfied by the delivered supplier and actual consumer evidence. Read-only
inspection of Query commit `d3d9ab97ef70e91c1a8c14adebbc94580fbdaf8e` confirms one
registry Platform 0.34.13 / Protocol 0.3.5 / Types 0.21.2 cohort, without Agent,
legacy Platform, legacy Types or private schema fixtures. Query has no direct
Candid dependency; Platform’s upstream `ic-transport-types` retains its transitive
Candid dependency. This distinction preserves the actual transport boundary.

Published topology 0.110.1 and CLI 0.105.17 archives identify source commits
`c6a50b70720dc5c04fea62a5e957017ae9a9567e` and
`54f60a9b99e506b0fa1c59e9a5df988db259e88c`, respectively. Query’s
[committed migration notes](https://github.com/dragginzgame/ic-query/blob/d3d9ab97ef70e91c1a8c14adebbc94580fbdaf8e/releases/topology/CHANGELOG.md)
record the incompatible 0.108.0 identity/error migration, Canic rebuild/match
updates, unchanged schema-1 reports and no retained-evidence reset.

[Query CI run 44111256614](https://github.com/dragginzgame/ic-query/actions/runs/44111256614)
passed at that inspected commit on Linux x86-64, macOS ARM64 and macOS Intel.
Its native jobs execute strict Clippy, Rustdoc, tests and umbrella qualification.
The [committed setup evidence](https://github.com/dragginzgame/ic-query/blob/d3d9ab97ef70e91c1a8c14adebbc94580fbdaf8e/docs/development/setup.md)
also records registry-only package qualification and bounded live authenticated
placement/progress observations. Offline CI does not constitute new live reads.

A fresh audit of that committed Query lock found zero known vulnerabilities
against RustSec `233155b4025b854c68a4b199c0e32d7fd53291a2`.
Lock SHA-256: `1edfe39a9b5ddf46e77ded4dc15d7d41c62c4b19c008c3d4da34ce52b3910c6f`.
Retained audit and downloaded archives: `target/query-issue-4/`.
The previous Runtime release’s complete supplier catalog also passed at
`4ed20435b632c108b21a08d3a4855b9c540b751a`; see [release evidence](https://github.com/dragginzgame/ic-platform/blob/2765be25c8063ceda761e210fadeb9e6fcc97bfe/docs/releases.md#runtime-test-layout-release).

Query’s unrelated working-tree tooling changes were excluded from this review;
no sibling files changed. The historical limitations below describe their dated
runs and are superseded for actual Query delivery by this section. Retained Agent
identity/derivation remediation belongs to [#27](https://github.com/dragginzgame/ic-platform/issues/27);
IC DB’s signed-query request belongs to [#28](https://github.com/dragginzgame/ic-platform/issues/28).

## Portable registry-backed fixtures — 16 November 2026

The [v1 corpus](../../qualification/query-hard-cut/portable/README.md) replaces the
private sibling fixture dependency for #10. All 313 frames regenerate from the
independent native schemas; Query only replays data. The retained tests still
exercise large collections, all node classes, large naturals, floating-point
bits, partial outcomes, request arguments and all valid Principal byte lengths.
Missing corpus inputs fail rather than silently generating expected data with
the implementation under test.

`make qualify-query-hard-cut` historically checked both the local candidate cohort and published
Platform 0.34.6, Protocol 0.2.5 and Types 0.21.2, with no Agent, legacy Platform, private fixture dependency or
direct Query Candid dependency. Linux run
`target/query-hard-cut/1794859108582/verified.json` passed all 184 topology/CLI
tests and strict all-target Clippy. Cargo packaged topology 0.108.0 and CLI
0.105.10 together through its supported multi-package command. Both normalized
archives have no outside path requirement. The extracted topology archive passed
all 136 tests and Clippy independently, including its embedded replay corpus.
An empty `[workspace]` only isolates the extraction from the enclosing validation
workspace; no dependency was replaced for those checks.

Source revision: `4a7305c4c804dcd0a0ce3e3433c6a8662d81fd75`, with the complete
dirty-source inventory SHA-256
`e6afbae2caa9cd813812fb076d0b1def3404cd67eaff32bedc8ac9a296da37d2`.
Only the reviewed dependency pins differed from the previous patch inputs.
Corpus SHA-256: `7613ee62431c7208dfa32ceff52ef6f52f0933b60b1f5f3211e013388692135b`;
helper: `2988961f71c159ca6166b6c4509b4793f98abcf97817446b1db5714f1fdf3249`;
patch: `3be1910d15165651ce159f57a4443f9855832deed80eec7dd234cc073c4af717`;
resolved lock: `cfb5bdc79c8527d12d2e3c8d1d5292c80eb5adf982383af31e5a70c6dccc78ef`.
Topology archive: `7a1803057c248eec3eae96fb7c54bfadc27db1e91d8a73028da1205d54e9745d`;
CLI archive: `fc8f630870fd5ef6835501feeb0854fb9cbcc16ae9c648e188c5f47b44b18661`.

This is supplier qualification of the actual consumer patch. Query's checkout
was read-only; adoption, publication and macOS execution are not claimed.
The candidate-cohort run at `target/query-hard-cut/1794859015974/verified.json`
also passed 184 tests and Clippy; its lock SHA-256 is
`9cb02bd0e14d54716f16a8546cdf5ff4af31cf6fefb1d177260d393aa52d1c41`.
The earlier local-path evidence below remains historical, not the current route.

This candidate supplies the Query read boundary from issue #4 without selecting
legacy Platform, Agent or signing identities. Defaults remain empty. Platform
owns native HTTP and authenticated evidence; Protocol owns service bytes and
projections. Neither product depends on the other. Query owns observation,
placement policy, pagination and whole-operation deadlines.

## Native contract and provenance

The opt-in native `ReadClient` requires an admitted endpoint, trusted root,
independently trusted root-subnet identity, byte ceiling, HTTP timeout and
certificate traversal limits. Every operation requires explicit ingress expiry
and signing/delegation time windows. Redirects, proxies and transport retries
are disabled. Dropping its future cancels the operation; callers retain the
whole-operation deadline. The byte ceiling is an input/output bound, not a claim
of exact heap allocation or total execution work.

Anonymous query responses require node signatures. Request IDs and response
signable bytes come from the original `ic-transport-types` 0.49.3 implementation;
HTTP/TLS comes from original `reqwest` 0.13.5 with Rustls and empty defaults.
These registry sources and checksums are pinned in Cargo.lock (Apache-2.0 and
MIT/Apache-2.0 respectively). No Agent code or cryptographic algorithm is copied.
Node identity, exact Ed25519 key framing, weak-key refusal, strict signatures,
request-ID binding, timestamp bounds and duplicate signatures are checked.
An authenticated canister-scoped certificate establishes routing authority;
a separately authenticated selected-subnet certificate supplies node keys.
A node-authenticated query is not a consensus-certified response.

Selected-subnet reads preserve exact certificate bytes, selected subnet, certified
time, raw optional type (including unknown strings), all four optional metrics
and node key bytes. Direct certificates require the explicit root-subnet binding;
delegated certificates must authorize that exact subnet. Missing/pruned/mistyped
paths refuse where proof is required. Self-reported ranges never supply routing
or effective-canister authority. Existing strict certificate decoding, range,
delegation, signature and time admission remain the verifier.

## Protocol contract

`registry` supplies bounded get_value requests/responses, latest-version decoding
and borrowed subnet-list, subnet-record, node, node-operator and data-center
projections. Presence, empty values, version and timestamp remain distinct;
application error code/reason/key are retained. Chunked values explicitly refuse.
Repeated selected values charge item and logical allocation budgets; unknown
fields still charge framing work, nested errors share the field budget and
selected singular duplicates refuse. Separate decoding operations have separate
budgets; no end-to-end heap quota is claimed.

`registry-placement` supplies exact target argument encoding and bounded
Ok/Err/optional-subnet decoding through the existing Candid parser. CloudEngine
also supplies bounded empty arguments. The owned projection macro was moved into
the shared private Candid module; no legacy decoder or encoder is selected.

Independent literals follow the public DFINITY declarations observed 2026-11-16:
[Registry transport](https://github.com/dfinity/ic/blob/master/rs/registry/transport/proto/ic_registry_transport/pb/v1/transport.proto),
[subnet](https://github.com/dfinity/ic/blob/master/rs/protobuf/def/registry/subnet/v1/subnet.proto),
[node](https://github.com/dfinity/ic/blob/master/rs/protobuf/def/registry/node/v1/node.proto),
[node operator](https://github.com/dfinity/ic/blob/master/rs/protobuf/def/registry/node_operator/v1/node_operator.proto),
and [data center](https://github.com/dfinity/ic/blob/master/rs/protobuf/def/registry/dc/v1/dc.proto).
Tests use independent upstream Candid schemas for placement and existing
CloudEngine responses. No implementation or generated schema code is copied.

## Current Query qualification

`make qualify-query-hard-cut` archives unchanged Query source from
[`ff68988`](https://github.com/dragginzgame/ic-query/tree/ff68988c36bf7624a4cb70ecaa1cd7e49ff10af0).
The candidate run selects local Platform, Protocol and Types through Cargo and
tests and lints `ic-query-topology` and `ic-query-cli`. The registry run uses
Query's original lockfile, packages both crates, and tests and lints the extracted
topology archive independently with its embedded replay corpus.
[Platform #51 — Replace the pinned Query adapter with current qualification](https://github.com/dragginzgame/ic-platform/issues/51)

## Historical consumer evidence

The native Linux run at `target/query-hard-cut/1794852912499/verified.json` passed
184 tests (22 + 26 CLI tests and 136 topology tests) and all-target Clippy. It
selects exactly one local Platform 0.34.5, Protocol 0.2.4 and Types 0.21.1, with
no Agent or legacy Platform. Source inventory SHA-256:
`67eda7081598869d43aebfb02a5c614cdd1dc64f420258f99a58674dab91798d`;
patch SHA-256: `a223ec379dedc14faa13046a6d4f35ef80eb042f53aa01437bb647cc242d1c8c`;
lock SHA-256: `fc7a65fa39fc1eba0529e9ed105c06f362a88310ad76c1cbe8a66bacf7901e3d`.
The private independent schema package is a dev-only fixture dependency. This
is local consumer qualification, not a registry-only consumer delivery.

Product synthetic tests use real independently constructed BLS/Ed25519 proofs
and reject changed requests/replies, absent/duplicate/unknown/bad signatures,
wrong subnet, stale time and corrupted certificates. Local HTTP tests reject
both declared and streamed oversize bodies and malformed CBOR. An explicit live
v3 probe authenticated mainnet root-subnet type `system`, 40 node keys and all
four metrics, Registry latest version and CloudEngine fee 0.25. Its root and
root-subnet binding are supplied independently by qualification. Run it with:

```sh
cargo run --locked --manifest-path qualification/Cargo.toml \
  -p platform-certificates --features native-read --bin native-read -- --live
```

## Remaining gates

No macOS execution or production sibling migration is claimed. Siblings remain
unchanged. The published cohort subsequently passed the registry-only product
checks recorded below. Auth installed proof is recorded separately
in [Auth qualification](auth-crypto.md). These local results are not issue closure
or evidence that every design gate is complete.

Fresh RustSec review used revision
`02e2517f457a359fc6d3440ea4560c8ea188fee8`. Root, qualification and migrated Query
locks had no known vulnerabilities. Existing unmaintained-package warnings are
not suppressed. At that review, separate Agent signing and derivation paths
still resolved the old elliptic-curve family through `ic-agent` 0.49.3 and
`ic-secp256k1` 0.3.0. Platform later closed the issue after removing both paths
from its current graph. [Platform #27 resolution](https://github.com/dragginzgame/ic-platform/issues/27)

## Focused final checks

Platform all-feature tests passed 45 unit, eight integration and 12 compile-fail
contract cases. Protocol passed 41 unit cases; the independent consumer passed
25 library, two HTTP and one placement schema cases. Product and consumer Clippy,
product Rustdoc with denied warnings, both product all-feature Wasm checks and
workspace formatting checks passed. Registry settings heap admission and the
extended standalone Wasm Registry envelope corpus passed; its Wasm SHA-256 is
`c737a1b853348fe890fa42bf98b02f0cc785df59eaec2a8dce8a9cfe9546ff8a`.

Cargo dependency lints passed in these selected builds. The supplemental
cargo-machete scan reported `serde_bytes` in Platform and Types; both are used
by `#[serde(with = "serde_bytes")]` (certificate construction and account
serialization respectively). These are inspected attribute-use false positives,
not removed edges or added lint exemptions.

## Published cohort verification

Platform 0.34.5 and Protocol 0.2.4 are now published; the
[publication record](https://github.com/dragginzgame/ic-platform/blob/2765be25c8063ceda761e210fadeb9e6fcc97bfe/docs/releases.md#native-read-and-consumer-publication) binds
source, tags, archives and registry checksums. An isolated actual Query run
resolved all product edges from crates.io and passed the same 184 tests plus
Clippy. Its independent schema fixture remained private. Actual Auth also
passed all five installed tests with registry Platform, Types and Runtime.
Metadata confirms one canonical registry Platform 0.34.5 and Types 0.21.1,
with no Agent or legacy Platform. The retained reproduction and results are at
`target/registry-cohort/1794853809864/verified.json`. This proves the published
cohort, not production sibling adoption or macOS qualification.
