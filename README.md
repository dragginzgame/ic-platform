# IC Platform

IC Platform provides Rust crates for Internet Computer identities, canister
execution, bounded protocol codecs, and authenticated reads.

[Architecture and design](docs/DESIGN.md) ·
[Consumer contracts](docs/requirements.md) ·
[Qualification handoff](docs/qualification/README.md)

## Choose a published crate

| Crate | Use it for | Contract |
| --- | --- | --- |
| `ic-platform-types` 0.21.6 | Canonical `Principal`, `Account`, and `Subaccount` values and byte/text conversions | [Types qualification](docs/qualification/types-consumer.md) |
| `ic-platform-runtime` 0.23.32 | Canister entrypoints, system calls, timers, and inter-canister calls | [Installed Runtime qualification](docs/qualification/runtime-installed.md) |
| `ic-platform-protocol` 0.3.14 | Bounded management, ledger, Registry, and other supported wire codecs | [Consumer contracts](docs/requirements.md) |
| `ic-platform` 0.35.4 | Certificate and signature verification, offline replicated-call replies, authenticated native reads, and signed or anonymous ingress | [Certificate qualification](docs/qualification/platform-certificate.md) |

Enable features for the capabilities you use. Default features are empty.
Runtime's `entrypoint-macros` feature selects `ic-platform-macros` 0.23.32. The
coordinated Runtime group also includes `ic-platform-runtime-guard` 0.23.32.
Use one Cargo source identity for Types and one Runtime executor across public
type and execution boundaries. Protocol is independent of Runtime, and Platform
is independent of Protocol and Runtime. Qualification packages are private.

## Development

The Rust toolchain file selects the compiler. The [snapshot receipt](.toko-tooling.snapshot)
records the installed Toko Tooling release. Run
`make install-tools tools-check`, then use the focused checks for the surface
you changed. CI covers Linux x86-64 and Apple Silicon.

[Development guide](docs/development.md) · [Contributing](CONTRIBUTING.md)

## Releases

Types, Protocol, Platform, and the coordinated Runtime group release
independently. The release guide covers group selection, clean-source
qualification, publication, and registry verification.

[Release procedure](docs/releases.md#current-release-procedure) ·
[Group changelogs](CHANGELOG.md)

## Security and execution contracts

Certificate decoding returns unverified data. Authentication requires explicit
trusted root, target/subnet binding, signing/delegation time windows and resource
limits. Nested delegation refuses; successful decoding alone establishes no
trust. Fresh PocketIC observations and frozen mainnet direct/delegated evidence
replay through native and Wasm public APIs. Broader interoperability remains a
separate acceptance obligation.

Native transport retains exact original request bytes, IDs and expiries. Signed
admission never falls back to anonymous. Explicit anonymous admission requires
an anonymous sender and absent authentication fields. Bounded dispatch and
certified status reads do not infer retry safety, renew expiry or supply
application approval. Query authentication is distinct from consensus
certification; consumers retain endpoint/root and whole-operation policy.

Runtime's awaited executor remains an experimental, bounded contract. Installed
checks cover callbacks, traps/cleanup, refunds, resource refusals, stale wakes,
uncertain remote outcomes and stopped upgrades. After a callback trap, successful
cleanup reclaimed both the callback entry and the executor task in the installed
fixture. When cleanup itself trapped twice, two tasks and two entries remained
until a stopped upgrade. Repeated failures can retain application data on the
heap. The installed fixtures also cover a stable timer dispatch record and late
peer completion overlapping a live call. See the
[measurements and consumer destructor review](docs/qualification/runtime-installed.md#callback-reclamation-timer-dispatch-and-late-completion).
Local handle termination does not establish remote rollback or cancellation.

The supported upgrade workflow is **stop → wait for Stopped → upgrade → start**.
Callbacks drain before installation; suspended futures and callback IDs remain
heap-local. Runtime adds no live-call reconstruction or automatic retry.
Use the checkout-local ICP CLI 1.9.0. See the [operator workflow](docs/development.md#canister-upgrades).
