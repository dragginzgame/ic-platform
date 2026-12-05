# Protocol changelog

## [0.3.15] - 2026-12-05

### ➕ Added

- Read full neuron records from NNS Governance with a bounded, single-ID
  `list_neurons` request and explicit response limits.
  [Platform #62 — Supply a bounded NNS Governance public neuron reader](https://github.com/dragginzgame/ic-platform/issues/62)

## [0.3.14] - 2026-12-05

### ➕ Added

- Encode general ICRC-1 transfers with caller-supplied memo bytes for escrow
  payouts and refunds. Replay preserves optional fields and the original memo.
  [Platform #60 — Expose bounded ICRC-1 transfers for escrow payouts and refunds](https://github.com/dragginzgame/ic-platform/issues/60)

## [0.3.13] - 2026-12-05

### ➕ Added

- Encode bounded ICRC-2 approved debits and decode ledger replies, preserving
  arbitrary-precision block indices, duplicate payments and typed refusals.
  [Platform #59 — Expose bounded ICRC-2 transfer_from codecs for approved wallet payments](https://github.com/dragginzgame/ic-platform/issues/59)

### 🧪 Testing

- Qualify current Query callers through the local candidate cohort and verify
  the replay corpus from Query's standalone topology archive.
  [Platform #51 — Replace the pinned Query adapter with current qualification](https://github.com/dragginzgame/ic-platform/issues/51)
- Retire the legacy management-vector generator. Keep the original management
  and CMC request bytes with pinned provenance for native and Wasm replay.
  [Platform #50 — Retire the legacy Platform 0.33.7 management-vector generator](https://github.com/dragginzgame/ic-platform/issues/50)

## [0.3.12] - 2026-11-30

### ➕ Added

- Add bounded management Candid codecs for Ed25519 public key derivation and
  threshold signatures. [Canic #156 — Mount browser credential issuance on an existing Root-managed service](https://github.com/dragginzgame/canic/issues/156)

## [0.3.11] - 2026-11-26

### ➕ Added

- Encode reproducible ICP top-up transfers and CMC notifications. Bounded
  decoders preserve the original duplicate block, credits, refunds, other
  refusals and unknown variant labels.
  [Platform #43 — Expose bounded ICP transfer and NNS CMC notify_top_up codecs](https://github.com/dragginzgame/ic-platform/issues/43)

## [0.3.9] - 2026-11-25

### 🔧 Maintenance

- Use the same encoded pricing field for HTTP request sizing and output.
- Derive the `raw_rand` frame size and seed offset from its canonical header and seed length.

## 0.3.8

The management projection reads cycle balance and snapshot memory usage from the
same bounded canister status response. Both are required arbitrary naturals.

Release group: `protocol`. Covered package: `ic-platform-protocol`.
Return to the [group index](../../CHANGELOG.md).

## [0.3.7] - 2026-11-19

Use the canonical Types dependency name across protocol codecs. The wire formats
and public feature names are unchanged.

## [0.3.6] - 2026-11-18

### 🔧 Maintenance

- Group wire codec imports and organize projection macros and test declarations across the protocol modules.

## [0.3.5] - 2026-11-17

### ✨ Added

- Add bounded management execution-cycle charge decoding, outer optional top-up
  argument decoding, and opaque-success/typed-error top-up result classification
  for [Platform #24](https://github.com/dragginzgame/ic-platform/issues/24). Preserve
  arbitrary naturals, option distinctions, canonical Principal identity and
  resource budgets for selected and discarded payloads. These formats establish
  no authorization, credit or settlement outcome.

## [0.3.4] - 2026-11-17

### 🔧 Changed

- Allow compatible Types patches through `0.21.2` instead of `=0.21.2` in the
  published dependency requirement. The qualified lock and canonical public
  Principal/Account identity remain unchanged.

## [0.3.3] - 2026-11-17

### 🐛 Fixed

- Preserve known bare-byte module-hash promotion in `decode_capture_status` for
  [Platform #11](https://github.com/dragginzgame/ic-platform/issues/11), retaining
  the 32-byte limit and refusal of incompatible present values. Missing,
  null and reserved remain absent; callers still admit exact hashes and
  controllers. Required-version `decode_canister_status` is unchanged.

## [0.3.2] - 2026-11-17

### 🔧 Changed

- Move modules with child directories to `mod.rs`, following the installed Toko
  layout rule. Public module paths and implementation bytes are unchanged.

## [0.3.1] - 2026-11-17

### ➕ Added

- Resolve the supplier gaps reported in
  [Platform #11](https://github.com/dragginzgame/ic-platform/issues/11): add
  `CaptureStatus`/`decode_capture_status` for Backup's minimal lifecycle,
  controller and module-hash projection while retaining required-version
  admission in `decode_canister_status`.
- Add opt-in `management-snapshot-fixtures` bounded response construction for
  status, list/take, metadata, data, allocation and empty replies. Deliberately
  invalid policy values remain encodable for consumer refusal tests; no generic
  codec or authentication API is exposed. Retain independent malformed-schema
  tests and replay Backup's original status goldens on native and Wasm targets.

## [0.3.0] - 2026-11-16

### ➕ Added

- Supply ordinary creation and chunked-install arguments for
  [#23](https://github.com/dragginzgame/ic-platform/issues/23), with native/Wasm
  retained-byte fixtures and installed status-version checks.

### 🔧 Changed

- Use the complete management CanisterSettings in provisional creation and
  update_settings, preserving legacy request bytes and keeping CMC's nine-field
  CreationSettings separate. Require version in the shared status projection.
  These Rust/decode contract changes require the minor version bump; see
  [migration and qualification](../../docs/qualification/canic-management.md).

## [0.2.8] - 2026-11-16

### ➕ Added

- Add bounded SNS neuron get/list codecs and independent ICRC symbol/decimals
  metadata for [Platform #21](https://github.com/dragginzgame/ic-platform/issues/21).
  Preserve raw neuron evidence, unknown signed codes and optional presence;
  retain canonical Accounts and arbitrary-Nat balances. Independent native
  schemas and standalone Wasm replay cover the
  [supplier contract](../../docs/qualification/sns-neurons.md).

### 🔧 Changed

- Refresh qualification to published Platform 0.34.9 and Testkit 0.107.4,
  including materialized Auth and Blob fixtures.

## [0.2.7] - 2026-11-16

### ➕ Added

- Supply bounded management creation/settings/install and cycles-ledger creation,
  complete success/error decoding, canonical ICRC accounts, Nat balances/fees and
  ICP identifiers for [Platform #20](https://github.com/dragginzgame/ic-platform/issues/20).
  Preserve duplicate outcomes, optional fields and exact Wasm/argument bytes.
  Reuse the existing status projection for
  [Platform #11](https://github.com/dragginzgame/ic-platform/issues/11).
  Independent native schemas, resource refusals and standalone Wasm replay pass;
  see [supplier qualification](../../docs/qualification/management-ledger.md).

## [0.2.6] - 2026-11-16

### ➕ Added

- Add bounded Caffeine callback/certificate/Cashier formats, arbitrary signed
  balances and natural targets, and exact optional enrollment arguments. Keep
  application checks and settlement outside decoding. See the
  [supplier qualification](../../docs/qualification/blob-suppliers.md).

- Add bounded management snapshot/status requests and projections for Backup,
  preserving exact global float bits, optional provenance and per-field caps
  before allocation. Native independent schemas, twenty-MiB chunk sequencing and
  standalone Wasm replay pass; actual Backup qualification and delivery remain
  pending. See [the contract](../../docs/qualification/management-snapshots.md).

### 🧪 Testing

- Supply Query's independent portable replay corpus and registry-backed package
  qualification without the private sibling fixture dependency.

## [0.2.5] - 2026-11-16

### ➕ Added

- Supply allocation-free bounded `raw_rand` request/response framing and explicit
  version-one HTTP GET pricing for Entropy. Preserve caller-owned source custody
  and transport policy. See the [contract](../../docs/qualification/raw-rand.md).
- Supply bounded management chunk-cache requests and hash-record projections for
  Wasm Store, with independent schema and Wasm proof. Installed consumer adoption
  remains separate; see the [contract](../../docs/qualification/management-chunks.md).
- Track the remaining consumer/delivery gates under
  [#13 — Entropy raw_rand](https://github.com/dragginzgame/ic-platform/issues/13)
  and [#16 — Wasm Store chunk cache](https://github.com/dragginzgame/ic-platform/issues/16).

### 🔧 Tooling

- Adopt published Toko Tooling 0.44.9 through its supported installer. The
  fleet-wide thiserror hold is removed. Product behavior is unchanged by
  this contributor-tooling update.

## [0.2.4] - 2026-11-16

### ➕ Added

- Remove legacy decoder dependencies from qualification. Use independent upstream
  schemas and literal expectations; retain historical heap bounds and Wasm
  measurements for
  [#9 — Remove legacy qualification decoders](https://github.com/dragginzgame/ic-platform/issues/9).
- Supply bounded Registry envelopes and borrowed record projections, placement
  arguments/results and CloudEngine empty arguments. Qualify actual Query
  against the current local cohort for
  [#4 — Query and crypto boundary](https://github.com/dragginzgame/ic-platform/issues/4);
  retain separate delivery and native-host gates.

### 🔧 Tooling

- Adopt Toko Tooling 0.44.7 in both workspaces and use its flat qualification
  package layout. Retain the approved thiserror 2.0.18 compatibility selection.

### 🧪 Testing

- Complete source-bound Query settings qualification against registry Protocol
  0.2.3 and Types 0.21.1 for
  [#3 — Registry subnet settings qualification](https://github.com/dragginzgame/ic-platform/issues/3).
  Record delivered consumer code separately from its local dependency migration.
  That earlier settings-only run used unchanged Protocol 0.2.3.

## [0.2.3] - 2026-11-16

### 📦 Publication

- Publish the qualified encoder and verify its schema/limit tests from a
  registry-only consumer. Testkit adoption remains separate; see the
  [release evidence](../../docs/qualification/2026-11-16-runtime-protocol-publication.md).

### ✨ Added

- Add the dependency-free opt-in `http-request` capability for bounded management
  GET argument encoding. Preserve URL/body bytes, explicit response/replication
  values, empty headers and absent transform/pricing version.
- Qualify whole-message limits and LEB128 boundaries with independent upstream
  Candid and legacy consumer schema decoders. Testkit installed adoption remains
  downstream work; this change supplies its missing Protocol capability
  ([#5 — Bounded management http_request encoding for Testkit](https://github.com/dragginzgame/ic-platform/issues/5)).

## [0.2.2] - 2026-11-16

### 📦 Publication

- Publish the implemented scope independently, with explicit repository and
  package documentation. Keep production migration and the broader design gates
  separate; preserve existing experimental limits and all correctness checks.
- Advance package metadata after source delivery; Runtime support packages remain
  coordinated. Types stays at registry 0.21.1.

## [0.2.1] - Unreleased

### 🔧 Dependencies

- Align exact local Types dependency with the 0.21.1 release candidate. Advance
  the group after its delivered source snapshot; registry publication remains
  disabled. Runtime support packages advance together.

## [0.2.0] - 2026-11-16 (GitHub source snapshot)

### ⚠️ Breaking changes

- Select local Types 0.21.0 instead of registry Types 0.20.4. Protocol's public
  Principal-bearing records and arguments now share Runtime's canonical type.
  Consumers must adopt the same local cohort; matching bytes do not make the
  previous registry type interchangeable. Query's earlier adoption evidence
  does not qualify this new boundary.

### 🧪 Tests

- Exercise direct Protocol-to-Types-to-Runtime use without conversion. Keep
  native registry oracles separate and compare their bytes/JSON explicitly.
- Retain existing wire, Serde, resource, allocation and Wasm admission checks;
  no encoding policy, decoder limits or Runtime dependency is added to Protocol.

## [0.1.1] - 2026-11-16 (GitHub source snapshot)

- Correct Protocol snapshot versioning after multiple GitHub deliveries reused
  0.1.0 while adding Registry settings, marketplace and available-node support.
  This increment identifies the accumulated implementation; it introduces no
  additional API or behavior change relative to the latest 0.1.0 snapshot.
- Apply the same post-delivery version rule as other product groups. Future
  changed crate contents receive a new version even before registry publication.

## [0.1.0] - Historical GitHub source snapshots

Initial Protocol version, reused across successive deliveries in error. The
cumulative notes below describe those snapshots; no retroactive versions are
assigned. Publication remains disabled pending publisher selection.

### 🔧 Tooling

- Adopt published Toko 0.44.4 through the authenticated installer in both
  workspace selections. Review the package-directory and shell-example rules;
  current package directories already match their package identities.

### ➕ Added

- Decode available-node pages and all nine application errors using the shared
  variant declaration, preserving unready/empty distinctions, canonical cursors
  and bounded skipped IP fields. Add exact bounded page-argument encoding from
  one field declaration, with published-byte comparisons and preallocation heap
  admission checks.

- Add opt-in marketplace price decoding with six node classes, arbitrary naturals,
  signed timestamps and strict optional scopes. Reuse the record declaration and
  bounded reader; keep the bigint supplier outside other feature closures.

- Decode raw Cloud Engine network fees and Registry-copy status through the
  existing bounded response reader, with literal and published-oracle tests.
  Available-node responses are supplied by the marketplace feature.

- Add an opt-in Registry settings protobuf projection with raw presence semantics,
  shared byte/field bounds and duplicate selected-field refusal, plus focused
  Make/CI checks and literal malformed-wire fixtures. Consumer adoption is pending.

- Introduce an unpublished Protocol package with a bounded Cloud Engine request
  encoder and selected response decoder. Preserve opaque IDs, exact arity,
  strict optional payload admission and canonical Principal identity. Decode-only
  records declare fields, schema and dispatch together.
- Add a separate qualification workspace exercising the public decoder,
  shared Principal type, Serde shape and portable consumer compilation.
- Adopt Toko 0.44.3 and Rust 1.100.0 for local development, including the shared
  `deps-list` and `deps-update` commands and focused encoder checks.
- Add CI definitions for Linux and both macOS architectures, with one repository
  secret-scan/workflow-lint owner and pinned tool/action selections. The initial
  focused suite passed on all three hosted native runners at `08c7221`.
- Enforce the current Protocol and consumer dependency closures using Toko's
  canonical graph checker on native and Wasm selections, including one Types
  identity and dependency-free default/request profiles.

### 🧪 Testing

- Execute marketplace, availability, page requests and fee/status fixtures on
  standalone Wasm, including 2^140 naturals and 32-bit row-count overflow.
  Add the artifact admission target and dependency selection to CI.

- Qualify Registry settings through the public consumer with literal JSON
  presence, exact integer, omission and duplicate/malformed-value fixtures.
- Test composition with the published Registry envelope decoder, retaining
  mutation evidence, application-error priority and distinct envelope/payload
  refusals. Record the independent per-stage budget boundary.
- Execute Registry Wasm admission, including 32-bit length overflow, and measure
  zero heap allocation across seven successful/refused native decode workloads.
  Wire both checks into the focused Make interface and native CI matrix.

- Validate the pinned Query EngineView caller in a disposable snapshot: its seven
  existing tests pass before and after adaptation, along with topology Clippy,
  CLI compilation and a single Types identity. Actual consumer adoption remains
  separate. The maintainer subsequently authorized applying the six-file adapter
  to the actual Query working tree; its focused checks passed without committing
  or pushing that sibling.

- Characterize published empty-vector/None admission independently from present
  incompatible payload refusal; do not claim full declared-schema compatibility.
- Execute separate old/new Wasm admission probes for signed numeric boundaries,
  Principal bytes, truncation, trailing data, arity and resource refusals without
  changing the fixed size-comparison workload.

- Add independent literal request frames and exact output-limit cases covering
  empty vectors, text preservation and multi-byte lengths/counts.
- Cover response numeric extremes, truncation, malformed selected/skipped values,
  cumulative budgets, reference values and the constructed-wire depth ceiling.
- Compare independently declared responses, request bytes and malformed frames
  against published Platform in native-only qualification; keep the oracle out
  of product and Wasm dependency graphs.
- Measure fixed-workload logical work, allocation and skip charges against
  Query's existing budgets; reject oversized zero-sized discarded vectors.
- Add isolated native heap profiling against published Platform, enforcing
  no total/peak allocation regression and no allocation growth for discarded text.
- Prove allocation cleanup on truncated/trailing responses and resource-budget
  refusals after partial construction, retaining the expected typed errors.
- Qualify nested JSON numeric boundaries, Principal text, optional presence and
  malformed/duplicate selected fields against published Platform independently
  of the Candid mapping.
- Add separate old/new Wasm probes with matching compiler settings and Node
  execution; report size differences with acceptance undecided pending a
  launch-derived budget and deferred contribution analysis.

### 🧹 Cleanup

- Establish the Protocol group policy and move its existing pending notes into
  this ledger. Other product groups gain their own ledgers when implemented;
  qualification packages retain independent private versions.

- Validate generated static projection schemas at compilation instead of
  traversing them again for each response. Incoming schemas remain fully checked.
