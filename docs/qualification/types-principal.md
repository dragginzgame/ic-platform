# Principal byte and text admission

`ic-platform-types` owns the Principal representation. It admits at most 29
opaque significant bytes, zero-fills the tail and preserves length-first
ordering and hash identity. Human-readable Serde uses text and binary Serde
uses significant bytes. String and byte callbacks are accepted. Numeric
sequences are refused.

Types uses a bounded, unpadded Base32 codec for Principal text and Account
checksums, with `crc32fast` supplying CRC32. Principal text is canonical in
five-character groups. Parsing accepts ASCII case differences, rejects text
longer than 63 bytes before decoding, and checks dash positions after checksum
validation. Malformed text, checksum failure and bad grouping have distinct
errors. `Principal::write_text` renders into caller-owned storage without
allocating a String. Principal validity grants no authority.

Use one Cargo package source at public type boundaries. The production checks
exercise the shared local identity. Native comparisons with registry Types and
DFINITY's `ic_principal` use bytes and text.
[Types consumer qualification](types-consumer.md) · [Account contract](types-account.md)

## Source provenance

The original Principal admission slice reused byte and text admission,
comparisons, conversion traits and Serde adapters from the published Types
0.20.4 archive. The archive SHA-256 is
`a8df2753db752bd0c29fa87353b98613465a5f0c5269b6fb8dd0e45ea5c12a22`.
Its VCS identity is `343e3ae5a42fd8274330fa2171f5a9d53beab1dc`, path
`crates/ic-platform-types`. The reviewed source uses the Toko Studios Network
Licence 1.0. The Principal slice did not reuse tests or other product modules.

## Focused validation — 2026-11-15

On Linux x86-64 with Rust 1.100.0, `make qualify-types` passed four independent
unit tests, strict Clippy, strict Rustdoc and compilation of the tests for
`wasm32-unknown-unknown`. The fixtures cover literal management/anonymous/canister
identities, all admitted byte lengths, zero-filled tails, length-first ordering,
distinct malformed-text refusals, borrowed rendering storage, JSON and binary
Serde tokens. Wasm execution and full published-contract equivalence are not
established by these checks.

## Runtime text size and compatibility — 2026-11-26

The published Types 0.21.5 comparison covered all 30 admitted byte lengths and
all 32 substitutions for the final symbol at each length, alongside mixed
grouping, ASCII case and length refusals. The all-features product Wasm graph
contains no `data-encoding`. The optional native transport still brings it in
via `ic-transport-types`, `candid` and `ic_principal`. Native qualification
oracles also retain their published dependencies.

The native consumer test also compares formatting and parsing directly with
DFINITY's `ic_principal` 0.1.5 for four byte patterns at every length, uppercase
forms, every final-symbol substitution and representative malformed text.
Types retains its existing early 63-byte cap and checks exact error variants
against published Types. Account tests exercise the accepted and refused text
examples in the [ICRC-1 specification](https://github.com/dfinity/ICRC-1/blob/main/standards/ICRC-1/TextualEncoding.md#examples).

The same private `runtime-exports` query was built against the Types source at
`4e64ee076be68e98ddd5dd297acc99d04e698cf5` and against the candidate. Node
24.21.0 supplied runtime IC argument bytes to both queries and checked canonical
replies for minimum and maximum lengths, uppercase text and a canister ID. Both
modules refused malformed grouping, trailing bits, checksum and oversized text.

| Build | Module bytes | Code section payload bytes | SHA-256 |
| --- | ---: | ---: | --- |
| Before | 110,118 | 87,921 | `c1904eac891707064537be551b04e3530979751c901c880227f6c2e1e923cbc2` |
| After | 46,215 | 26,102 | `48b7b778c4688c420714556f071f91392ba87652113089b0bdb66767a439bc3e` |

To reproduce the paired measurement, build the fixture with Rust 1.100.0 in
each source state. Carry the fixture and its qualification lock entry into the
baseline. Set `selection` to `before` or `after` before invoking Cargo.

```sh
CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=fat \
CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 CARGO_PROFILE_RELEASE_STRIP=symbols \
cargo build --locked --manifest-path qualification/Cargo.toml -p runtime-exports \
  --no-default-features --features principal-text --target wasm32-unknown-unknown \
  --release --target-dir "target/principal-text-$selection"

node qualification/principal-text-wasm.mjs \
  target/principal-text-before/wasm32-unknown-unknown/release/runtime_exports.wasm \
  target/principal-text-after/wasm32-unknown-unknown/release/runtime_exports.wasm
```
