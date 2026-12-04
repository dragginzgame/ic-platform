# Testkit and qualification server ownership

The [qualification manifest](../../qualification/Cargo.toml) declares compatible
requirements for Host Process, Testkit, registry Types, WAT and the
`published-platform` registry verifier. The
[qualification lockfile](../../qualification/Cargo.lock) records the exact
selections and archive checksums. Platform qualification runs with that lock.
Each archived consumer fixture has its own manifest and lock. The
[Auth runner](../../qualification/auth-consumer.mjs) archives the pinned source
and uses Cargo patch configuration in that archive to select local Platform
candidates. It updates the archived lock for those candidates and leaves the
sibling checkout and archived manifests intact.

Testkit is selected with defaults disabled. The pinned PocketIC client and
admitted server are both 16.1.0. The installed Runtime driver connects to
`POCKET_IC_SERVER_URL`, sets a 30-second request deadline, and deletes its
instances after successful execution.

The private `platform-qualification-server` binary supervises
one server and one qualification command. Host Process owns group signalling,
unreaped leader custody and reaping. No process
implementation or unsafe code is copied. Command failure, startup refusal and
normal completion all close the server; cleanup errors fail qualification.
The 30-second readiness deadline remains. A 600-second server hard TTL and
570-second command deadline allow the actual Auth source build before installation.
The outer process supervisor has a 610-second bound. These are qualification
limits, not Runtime scheduling or application retry policies. Forced supervisor
termination has the server hard TTL as a fallback, not a successful cleanup claim.

`qualification/server.mjs` admits the prepared archive and executable before
running the supervisor. It checks the pinned upstream gzip SHA-256, bounded
archive/decompression sizes, exact decompressed executable digest and version.
Symlink asset files and directories are refused. Setup prepares a private sibling
directory and publishes the completed bundle; existing valid bundles are reused,
never silently replaced. It does not claim protection against a concurrent
malicious writer with access to the checkout. Test execution never downloads.

Only the three official 16.1.0 artifact digests/platform labels were retained from
published Testkit 0.106.0's `pic/server_assets` manifest, whose original license
notice remains in that supplier. No lifecycle, artifact or process implementation
was copied. The data identifies DFINITY PocketIC release artifacts, not executable
Rust. Native Linux observations do not establish macOS execution qualification.

## Historical qualification

The initial move from the `pic` helpers to upstream PocketIC selected Testkit
0.107.4 (archive SHA-256
`8629db43fa7a3e3655184c6173a5ccdecf67a87d29f0c929228bec7f8a1c392b`).

On 2026-11-17, local and registry Platform 0.34.11 independently verified the
same original installed Runtime certificate bytes. Each used separately
constructed identities and explicit root, time and resource policies. The
registry archive SHA-256 was
`6269645258c22c1cccbaaf62ec710b7a30fbbcfe879aff6a53ba53b8526c9c84`.

The 2026-11-17 Linux run passed `make qualify-runtime-installed`,
including supervisor and asset checks, strict native/Wasm Clippy, installed
certificate observations, rollback/cleanup and stopped-upgrade scenarios, and
the Runtime singleton dependency graph check.

The earlier supervisor record identified Host Process 0.80.3 with archive
SHA-256 `2b473c407b5d0e39597559bb9b506637849c6e7ad540ef45ab3b566b97244f82`.
The 2026-11-30 Testkit adoption selected 0.111.0 with archive SHA-256
`5ff89efd9284a1408db549e53ae1068c5dbc6a79f753d953ea20c670508f6176`.
