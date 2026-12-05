# Qualification handoff

The [consumer requirements](../requirements.md) map each contract to its proof.
The [group changelogs](../../CHANGELOG.md) record delivered versions. For current checks, start with the
[development guide](../development.md).

## Consumer evidence

Auth's fixture passed native and installed qualification. Query's
registry-backed caller and packaged corpus passed their independent checks.
The records identify the tested source, dependency selections, and hosts.
[Auth qualification](auth-crypto.md#current-auth-callers) ·
[Query qualification](query-hard-cut.md#current-query-qualification)

Backup reports a complete local production port, including 20-MiB capture/restore,
interrupted transfers and offline recovery. Its remaining direct test-only
Candid/SDK dependencies are a separate fixture-ownership obligation. [Backup #2 — Fixture ownership](https://github.com/dragginzgame/ic-backup/issues/2)
· [Platform #11 — Backup consumer qualification](https://github.com/dragginzgame/ic-platform/issues/11)
Blob reports actual adoption of the selected codecs and signed transport.
Canic also records local adoption and installed anonymous deployment/recovery/upgrade
acceptance, closing [Platform #25 — Canic installed qualification](https://github.com/dragginzgame/ic-platform/issues/25).
Its retained runs do not establish delivery or qualify subsequent working-tree changes.
The Platform hard cut removed the Agent and derivation dependencies from the
current graph. The remaining older selection belongs to legacy `ic-crates`.
[Platform #27](https://github.com/dragginzgame/ic-platform/issues/27)

## Historical publication receipts

Use the dated records for archive checksums, source commits and recovery paths
for a specific delivery. To qualify today’s source, follow the
[release procedure](../releases.md#current-release-procedure).

- [Types 0.21.1](types-0.21.1-publication.md)
- [Runtime 0.23.9, Protocol 0.2.2 and Platform 0.34.3](2026-11-16-publication.md)
- [Runtime 0.23.11 and Protocol 0.2.3](2026-11-16-runtime-protocol-publication.md)
- [Runtime 0.23.12 and Platform 0.34.4](2026-11-16-timer-crypto-publication.md)
- [Types 0.21.2, Runtime 0.23.13, Protocol 0.2.5 and Platform 0.34.6](2026-11-16-supplier-publication.md)
- [Runtime 0.23.14, Protocol 0.2.6 and Platform 0.34.7](2026-11-16-signed-supplier-publication.md)

## Historical comparisons

The source-review baseline is legacy commit
`c24e3a59583eabcf5b6bb87987269c13a209a51f`. Historical
[EngineView heap comparisons](engine-view-heap.md) showed one
fewer allocation per selected workload, saving 32–72 requested bytes. The
[paired Wasm probe](engine-view-wasm.md) showed a 1,693-byte
code-section increase. These are bounded historical measurements, not a current
whole-product speed or deployed-size comparison. Size acceptance is undecided;
contribution analysis remains deferred. Required correctness checks stay intact.
