# Registry subnet settings projection

The opt-in `registry-settings` feature implements a selected protobuf decoder in
`ic-platform-protocol`. It accepts an already extracted SubnetRecord. Registry
transport, envelope decoding, authentication and Query reporting remain outside
this slice. Supplier acceptance for [replacement #3](https://github.com/dragginzgame/ic-platform/issues/3),
migrated from [Platform #169](https://github.com/dragginzgame/ic-platform-legacy/issues/169),
is complete in the published-cohort follow-up below. Earlier evidence and its
original limits are retained; production migration remains separate.

## Contract and provenance

Field selection follows the replica's
[subnet.proto at 00e4d8e3ee6081c1862e6119d63cffa76bd4af3d](https://github.com/dfinity/ic/blob/00e4d8e3ee6081c1862e6119d63cffa76bd4af3d/rs/protobuf/def/registry/subnet/v1/subnet.proto).
This is a new implementation from the wire contract; no upstream implementation,
generated source or old Platform tests are copied. The independent test fixtures
spell out protobuf bytes directly without a production encoder.

| Message | Selected field numbers |
| --- | --- |
| SubnetRecord | 23 features, 24 max_number_of_canisters, 34 resource_limits |
| SubnetFeatures | 3 http_requests, 9 optional sev_enabled |
| ResourceLimits | 1 maximum_state_size, 2 maximum_state_delta, 3 maximum_query_instructions, 4 maximum_query_walltime_seconds |

Absent nested messages differ from present empty messages. Optional scalars
retain absent versus explicit false/zero. HTTP defaults to protobuf false within
a present feature message, irrespective of the replica's
[Rust Default implementation](https://github.com/dfinity/ic/blob/00e4d8e3ee6081c1862e6119d63cffa76bd4af3d/rs/registry/subnet_features/src/lib.rs).
Raw default-selection sentinels are not resolved into effective limits. SEV is a
configured value, not attestation.

## Resource and refusal semantics

Callers supply complete input bytes and a shared field-occurrence allowance.
Every selected nested and unknown field consumes that allowance; entering a
nested message does not reset it. Input bytes are checked once, including skipped
content. The fixed selected graph has only the root and one nested-message level.
All outputs are inline values. There are no collection allocations, so this
projection needs neither an allocation allowance nor a collection-item allowance.
This does not replace the broader Registry envelope decoder's limits.

Unknown varint, fixed64, length-delimited and fixed32 fields are skipped after
validating their framing. Unknown length-delimited content remains opaque.
Groups and wire types 6/7 refuse. Field numbers must be nonzero and fit protobuf's
29-bit range. Varints must fit u64 within ten bytes; bounded non-minimal varints
are accepted. Selected booleans accept only zero or one. Duplicate selected
singular fields refuse even when empty, false or zero; repeated unknown fields
are permitted. Selected fields with the wrong wire type refuse.

## Qualification

Run `make qualify-registry-settings` for the local projection and public consumer
checks, and `make check-protocol-graphs` for the selected dependency boundaries.
The [current Query fixture](query-hard-cut.md#current-query-qualification)
exercises the pinned application.

## Original projection qualification

`make qualify-registry-settings` passes seven literal-fixture tests, strict Clippy,
Rustdoc and wasm32 compilation locally on Linux x86-64 with Rust 1.100.0. Tests
cover presence, order, all selected duplicates, strict booleans/types, varint and
tag bounds, truncation, unknown framing, exact byte bounds and shared nested field
bounds. `make check-protocol-graphs` admits only Protocol and Serde's closure for
this feature; it admits no Types, Runtime, Platform or cryptographic supplier.
These results describe the original Linux run.

Four independent public consumer tests now run in the existing qualification
consumer under an opt-in `registry-settings` feature. They check literal
protobuf-to-JSON presence, exact u64::MAX tokens in all five integer slots,
omitted/null/unknown JSON fields, mistyped and overflowing values, and duplicate
selected JSON fields (including null). JSON requires nonoptional scalar fields;
protobuf absence supplies their defaults. These formats intentionally have
different omission rules. The public consumer tests, Clippy and Wasm compilation
pass locally through `make qualify-registry-settings`. The combined consumer
graph is also checked without widening the existing supplier allowlist.

In the original qualification, four native-only tests composed published Platform 0.33.7's Registry
envelope decoder with this settings decoder. The published `nns-registry-types`
feature was enabled only through the qualification consumer's native development
dependency; no published Platform edge enters the product or Wasm graph. The
qualification lock adds its existing thiserror edge without changing versions.
The fixture retains mutation version/timestamp and borrowed application-error
code/reason/key, rejects application errors before interpreting inline settings,
distinguishes missing content from present empty bytes, and keeps envelope and
payload refusals distinct. Chunked values remain unsupported, including responses
containing both inline and chunked content. Literal frames cover duplicate and
malformed envelope/payload fields and exact/exceeded field allowances.

This models the existing Query configuration caller's two decoder stages. Each
stage has a separate 64 KiB byte / 4,096-field allowance; nested selected settings
share the payload stage's allowance. Neither public API exposes remaining budget
to the other, so composition does **not** establish a single 4,096-field budget
over the envelope plus payload. Envelope allocation/item allowances remain with
the published owner; this settings projection allocates no collections. A future
combined-budget contract would require an explicit API and qualification change.

The earlier read-only review of Query found `subnet::settings::fetch` and its CLI still at the
design stage. The composition helper exists only under qualification tests; it
does not implement that report, verify a query signature, select an endpoint,
bind a subnet key or create authenticated evidence. It imports no Query source
or tests and makes no sibling changes or network requests.

`make qualify-registry-runtime` now executes independent Registry Wasm admission
and a separate native heap-test process. Both pass locally on Linux x86-64 with
Rust 1.100.0. The heap test uses DHAT 0.3.3 in release mode and constructs inputs
before profiling. Seven workloads each record zero total allocation blocks and
bytes: empty input, all selected fields, a 65,536-byte opaque unknown field,
duplicate and malformed fields after selected values, and field/byte exhaustion.
This is measured evidence for those workloads, not a universal allocation proof
or a performance comparison. No Serde operation is included in heap measurement.

The standalone Wasm corpus verifies absence/presence, explicit false/zero,
u64::MAX, root-boundary versus mid-field truncations, shared field and byte bounds,
duplicates, invalid booleans, unsupported groups and overflowing varints. A
length of 2^32 must refuse on Wasm rather than truncate to zero. The Node runner
requires an import-free module and successful main completion. Node 24.21.0 /
V8 13.6.233.17-node.53 executed artifact SHA-256
`0ea28e6e1a300fdf72615c6b53fc5a0c647ce3036cbd3ac460f7c84fd0c692d0`.
The probe reuses the existing qualification package and therefore selects its
EngineView/Types dependency closure; the Registry-only product graph remains
separately restricted to Serde. This is standalone Wasm evidence, not installed
IC execution, a size acceptance decision or an authenticated Registry response.

The initial checks did not qualify actual Query reporting or hosted execution.
The later source-bound consumer evidence below supersedes that reporting gap.
At that earlier observation publication was disabled and Protocol was 0.2.0.

## Source-bound Query settings acceptance — 2026-11-16

A new read-only review for [replacement #3](https://github.com/dragginzgame/ic-platform/issues/3)
found the actual settings report and CLI implemented in Query's working tree.
This supersedes the earlier design-only observation above. The supplying decoder
was already adopted from immutable Git revision
`8ee1e58ce6577054d58fba729546989e8b6fc041` as Protocol 0.1.0. Query still selects
registry Platform 0.33.7 for Agent/Registry envelopes and registry Types 0.20.4.

The reviewed Query HEAD is `0a3eca919f05d777798406087049cc51ab7ae2a8`, with
uncommitted tracked changes and untracked settings implementation files. HEAD
alone therefore does not identify the tested source. A frozen copy of all 159
tracked/nonignored untracked files was tested under `/tmp`; no sibling source,
lock, Git state or build directory was changed. SHA-256 of the sorted JSON
path/content-hash inventory is
`40f849785199ca42a4a6c6ce3a6c37486ac941b2c6bebbce3f54e397ec6020af`.
All captured source hashes were compared with the sibling again after testing.

Selected source identities (SHA-256):

| Input | SHA-256 |
| --- | --- |
| Query Cargo.lock | f1b5418e0998d38a2db06d4f429b51631123721cb1ec384a277cf491daca203a |
| topology subnet/settings/mod.rs | 7b1420bef67b919a927e702be6929747341d8956a5a7898e2816b8d7c3e1dbe8 |
| topology subnet/settings/tests.rs | ae18449e4772171e5fa2ce329736c3bf2321dc30956b4efeabc853f79888adcf |
| CLI presentation/settings.rs | baa06c7cbb27ef010a861764901bd4599cb02ca8514eeab6dc933b3b48d2596e |
| Protocol registry_settings/mod.rs | c43577fac3257a724548b491c57d8039678e9a5b9cebae86e51aa135b7b95cd8 |
| Protocol registry_settings/wire.rs | ac65c01e8e589f0221c0a9ac016137a79c6cf24e605a37479cf5e346c1fbea65 |

The two Protocol implementation files match the adopted Git checkout and current
local Protocol 0.2.0 byte for byte. This is settings implementation equivalence,
not whole-package or source/type-identity compatibility.

Focused commands against the frozen snapshot, using an external temporary target
folder, passed on Linux x86-64 with Rust 1.100.0:

```sh
cargo test --offline --locked --manifest-path "$QUERY_SNAPSHOT/Cargo.toml" --target-dir "$QUERY_TARGET" -p ic-topology subnet::settings::
cargo test --offline --locked --manifest-path "$QUERY_SNAPSHOT/Cargo.toml" --target-dir "$QUERY_TARGET" -p ic-topology settings_comparison
cargo test --offline --locked --manifest-path "$QUERY_SNAPSHOT/Cargo.toml" --target-dir "$QUERY_TARGET" -p ic-query-cli settings
cargo clippy --offline --locked --manifest-path "$QUERY_SNAPSHOT/Cargo.toml" --target-dir "$QUERY_TARGET" -p ic-topology -p ic-query-cli --all-targets -- -D warnings
```

Five settings-library tests cover raw presence, source evidence, envelope/payload
refusals, nested field bounds, inclusive envelope bytes, rejection precedence and
safe failure JSON. Two comparison tests cover acquisition order, independent
versions, partial outcomes, admission and cancellation. One presentation test
covers text/JSON raw values and default-selected labels, including comparison
output. Two CLI tests cover help, invalid IDs and duplicate selections without
network reads. No live endpoint, query-signature, mainnet or deployment test ran.

The reviewed caller keeps separate envelope/payload budgets, fixed endpoint and
query verification, and does not reinterpret configured SEV as attestation or
raw defaults as spare capacity. Consumer delivery, hosted host coverage and the
Protocol 0.2.0/Types cohort migration remain open. This does not close issue #3
or claim that Query's dirty working tree has been committed or pushed.

The captured consumer lock was also audited with `--no-fetch --no-yanked` against
the prepared RustSec checkout at
`02e2517f457a359fc6d3440ea4560c8ea188fee8`. It reports RUSTSEC-2026-0387 for
crypto-bigint 0.5.5, introduced through elliptic-curve 0.13.8 and Agent 0.49.3
(K256/P256/identity paths), via registry Platform 0.33.7 into topology 0.106.1.
It also reports unmaintained paste/serde_cbor warnings. This is lock/graph evidence,
not an exploitability assessment; no exemption or consumer acceptance follows
from the settings tests. [Issue #4](https://github.com/dragginzgame/ic-platform/issues/4)
remains the remediation owner. No advisory setting or dependency was changed.

## Published cohort and delivered consumer — 16 November 2026

The settings implementation is now delivered in Query source
`12844b628d96bfd203ffbd900f10d02c4a896988`, independently verified on GitHub.
The relevant settings and comparison source files are unchanged from that commit.
Query's working tree additionally selects registry Protocol 0.2.3 and Types
0.21.1; that dependency migration is still dirty and is not claimed as delivered.

The historical settings run recorded the full source inventory at
`707c7688551f16f60a91643efa055017bc2f7dcb15e1c50e90a03f1e9afb6216`.
Current settings checks are part of the
[Query candidate and archive qualification](query-hard-cut.md#current-query-qualification).
Evidence: `target/query-settings/1794848337307/verified.json`.

All ten focused settings/library/comparison/CLI tests and topology/CLI Clippy
pass with that published cohort. The original absence/empty/false/zero, shared
budgets, malformed-field refusals, raw defaults and configured-SEV boundaries
are unchanged. Protocol 0.2.3 publication and registry/archive provenance are
already recorded in the [publication evidence](2026-11-16-runtime-protocol-publication.md).

This completes the supplier's source-bound consumer and delivery evidence for
#3. Query production adoption remains separate. No live network, additional
hosted matrix or macOS run was performed. Legacy Agent remains isolated to the
consumer's existing native transport graph with unresolved advisory #4; this
settings qualification does not waive that finding. No sibling source was edited.
