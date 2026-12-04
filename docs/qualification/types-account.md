# Types Account and Subaccount

An `Account` contains a canonical Types `Principal` and an optional 32-byte
subaccount. Equality, ordering and hashing treat absence as the zero subaccount.
Serde preserves the difference and represents an explicit subaccount as bytes.

Canonical text omits the effective zero subaccount. A nonzero subaccount uses
the owner, a checksum and minimal hexadecimal. Admission is bounded at 136
bytes. The checksum frames the owner bytes followed by all 32 subaccount bytes.
Types uses `crc32fast` for CRC32 and shares its bounded Base32 codec with
Principal. `Account::write_text` renders into caller-owned storage and shares
the rendering path with `Display`. [Principal contract](types-principal.md)

`make qualify-types` checks the text and Serde contracts. The fixtures cover
hexadecimal length and case, checksum and grouping refusals, the text limit,
and binary subaccount length. `make qualify-types-consumer` exercises the
public identity natively and in standalone Wasm. Protocol and Runtime use the
local Types identity at their shared public boundary. [Types consumer qualification](types-consumer.md)

The Account admission and identity code was originally adapted from Types
0.20.4. The Principal record identifies the source archive and licence.
[Source provenance](types-principal.md#source-provenance)
