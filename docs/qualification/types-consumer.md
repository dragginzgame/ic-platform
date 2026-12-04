# Types self-authentication and public consumer

The opt-in `principal-self-authenticating` feature uses upstream SHA-224.
Types appends byte `0x02` to the digest of the exact caller-supplied bytes.
Key validation, proof of possession and authorization belong to the caller.

## Independent consumer

`qualification/types-consumer` is a private package outside product release
groups. Its normal dependency, `candidate-types`, selects the local Types path
with a compatible version requirement. A native-only development dependency
pins the published Types comparator to an exact release. Check the
[qualification manifest](../../qualification/Cargo.toml) for the requirements
and the [lockfile](../../qualification/Cargo.lock) for resolved source identities.

The consumer assigns the local `Account::owner` value directly to the local
`Principal` type. Registry comparisons cross sources through bytes, text and
JSON. Native comparison covers all 30 Principal lengths, four subaccount states,
every single-position `!` mutation of the resulting account text, and twelve
self-authentication input lengths. This is focused compatibility evidence, not
an exhaustive proof of equivalent malformed-input handling.

Literal SHA-224 answers for empty input, `abc`, and 55/56/64/65/1024 bytes of
`0xa5` were calculated separately using Node/OpenSSL. They cover padding/block
boundaries and the final identity tag. The same independent consumer corpus
executes natively and in standalone Wasm, in separate default and
self-authentication artifacts. It also exercises all Principal lengths and
Account Serde presence. The Wasm runner requires no imports and reports each
artifact SHA-256; these results do not establish installed IC execution.

## Reproduction and boundaries

Run `make qualify-types qualify-types-consumer check-types-graphs` after preparing
locked sources. The first target checks product tests, strict Clippy/Rustdoc and
Wasm test compilation under both feature selections. The consumer target runs
native comparison tests, Clippy and both standalone Wasm artifacts under Node.
The graph target checks normal/build closures with exactly one Types identity,
no hash supplier in the default selection, and one SHA-2 supplier when enabled.
Override `GRAPH_TARGET` for a native triple. CI runs these on each supported host.

## Protocol and Runtime crossings

The independent EngineView consumer assigns a decoded subnet directly to local
`Principal` and passes it into Runtime's `Call::new`. The test runs natively and
compiles for Wasm. Normal/build graph checks require one Types package identity
in each Protocol consumer closure and keep Runtime out of Protocol's own graph.
The delivered Query cohort has its own evidence. [Query qualification](query-hard-cut.md)

## Executed evidence — 2026-11-15

Local Linux x86-64, Rust 1.100.0 and Node 24.21.0 passed both product feature
selections, both native consumer selections, strict Clippy/Rustdoc, formatting,
workflow lint and default/enabled normal/build graph checks on Linux and Wasm.
The native consumer runs two default tests and three enabled tests. Both
standalone Wasm corpora execute successfully with these artifact hashes:

| Selection | SHA-256 |
| --- | --- |
| Default | `9c24cc15a0022110f399698d044ef7ec92ace2e58986ba0f0a7693fe5871d224` |
| Self-authentication | `dbcd1df49eb0ee40b747aa0a825ac908319cf562bd075e92815e3abfb8bd0a0f` |

These artifact hashes describe the recorded Linux run.
