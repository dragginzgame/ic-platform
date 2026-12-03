# Releases

[Published packages](../README.md#choose-a-published-crate) ·
[Group changelogs](../CHANGELOG.md) ·
[Release history](#release-history)

## Current release procedure

1. Select the affected group in [the release catalog](../ci/cargo-release-groups.json).
   Give Types, Protocol, Platform, and the coordinated Runtime group their own
   versions and changelog entries. For documentation or tooling changes whose
   package contents and public dependency requirements are unaffected, run the
   focused checks and deliver the source to GitHub.
2. Prepare the selected release versions and changelogs together with the
   corresponding manifests and locks. From the exact clean release commit,
   run `make qualify-release` once. Use the `RELEASE_RECEIPT` path it prints.
   The receipt binds both fresh lockfile audits and the complete qualification
   catalog to the source, compiler, and host.
3. Deliver the qualified commit and its annotated group tag to GitHub. Use
   `make publish RELEASE_GROUP=… PACKAGE=… RELEASE_RECEIPT=…` once per package.
   In a Runtime release, publish the guard and macros before Runtime. The
   optional `make publish-check` performs a separate dry run.
4. Independently compare the registry index checksum and downloaded archive
   against the admitted package and tagged source. If upload status is uncertain,
   reconcile the retained attempt with the registry before retrying.

See [qualification and publication details](development.md#qualification-and-publication-flow--platform-26)
for prerequisites, evidence, and recovery. Hosted CI reports its results separately.

## Release history

These entries record completed releases and maintenance batches with their
original qualification, publication, and readback evidence.

### Toko Tooling 0.47.3 and qualification cleanup

**2 December 2026**

This source-only delivery installs Toko Tooling 0.47.3 in both workspaces.
The publication adapter supplies verification hooks with the mode and the
exact selection and attempt paths. The five consumer checks now run with the
unused staged-manifest tooling-pin helper removed.
[Toko Tooling #409 — Publication verification context](https://github.com/dragginzgame/toko-tooling/issues/409)
· [Platform #54 — Delete the unused qualification tooling-selection helper](https://github.com/dragginzgame/ic-platform/issues/54)

### Consumer qualification and Toko Tooling 0.47.2

**2 December 2026**

The maintenance batch installs Toko Tooling 0.47.2 and exercises unchanged
Query, Storage and Auth source in the affected qualification gates. Query
retains independent package and corpus replay. Storage retains the current
Wasm callers and Platform's installed raw Runtime boundary. Auth retains the
native and Wasm identity witness through the extracted Types archive.
[Platform #51 — Qualify current Query callers](https://github.com/dragginzgame/ic-platform/issues/51)
· [Platform #52 — Qualify current Storage callers](https://github.com/dragginzgame/ic-platform/issues/52)
· [Platform #53 — Qualify current Auth protocol types](https://github.com/dragginzgame/ic-platform/issues/53)

The six package comparisons against the published archives found matching
payload files and public dependency requirements. The packaged locks differ
only in the Toko Tooling dev pin and the compatible `sha2` lock selection
already delivered to the workspace with Platform 0.35.2. The batch is GitHub
source delivery. Product versions stay at their published values.

### Platform 0.35.2

**1 December 2026**

Published Platform from `79c2e7038e1ddff345d1aac34e6b4c52f8222a66`. The
normalized manifest requires Types 0.21.6 or a compatible later version. The
package lock selects `curve25519-dalek` 5.1.0 and `sha2` 0.11.3. All 59 Linux
release targets passed with Rust 1.100.0 and Toko Tooling 0.47.1. Fresh audits
of both locks reported zero known vulnerabilities and zero yanked packages.

The final source passed 42 crypto and five installed PocketIC cases through
unchanged Auth callers. The management and ledger replays passed with the
original frozen bytes. Package inventory and normalized manifest comparisons
showed only dev-tooling changes for Types, Protocol and the Runtime group, so
those groups did not need a new release.
[Platform #49 — Exercise current Auth callers and retire the pinned adapters](https://github.com/dragginzgame/ic-platform/issues/49)
· [Platform #50 — Retire the legacy Platform 0.33.7 management-vector generator](https://github.com/dragginzgame/ic-platform/issues/50)

The downloaded archive matched the admitted package, registry checksum,
tagged Git commit and VCS package path. Registry SHA-256
`ca45a4286cadb593524125bfa78d704d1e0febc6dce25526968904916a6b28a3`.
[Platform tag](https://github.com/dragginzgame/ic-platform/tree/platform-v0.35.2)

### Runtime 0.23.31

**1 December 2026**

Published compile-time `usize` expressions for query and update `max_bytes`
limits from `8281576d66401c1d9e2b61a5dd83dc6b02bd0096`. The generated
endpoints retain one Runtime argument-size read. All 59 Linux release targets
passed with Rust 1.100.0, including the 24 Wasm export cases, compile-fail
coverage and installed Runtime lifecycle tests. Fresh audits of both lockfiles
reported zero known vulnerabilities.
[#48](https://github.com/dragginzgame/ic-platform/issues/48)

Each downloaded archive matched its local package, registry checksum, tagged
commit and VCS package path.
[Runtime tag](https://github.com/dragginzgame/ic-platform/tree/runtime-v0.23.31)

| Package | Registry SHA-256 |
|---|---|
| ic-platform-runtime-guard | `e38e286025c9b00661be04a9465bec8c36d945ab7deb90a3b06add48d3940a4d` |
| ic-platform-macros | `029340d2d1f5c6c9e879b9267024c51fbb37a4d2c27b9431a8a24aa72e962c1b` |
| ic-platform-runtime | `3bb4311fae29e97e578c1fe0fc48736f1a0439b62b2eda15ef4af16db6f8b96b` |

### Protocol 0.3.12 and Runtime 0.23.30

**30 November 2026**

Published the bounded management Candid codecs and opt-in Runtime adapter for
threshold Ed25519 from `d0f9734d30ebfbfd2c884a3f96e122141c77a99d`.
All 59 Linux release targets passed. An installed PocketIC witness verified
key derivation, fee-cap refusal, signature verification and unknown-key refusal.
Fresh audits of both lockfiles passed with `curve25519-dalek` 5.1.0.
[RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2026-0620.html)

Each published archive matched the local package, registry checksum, tag
and VCS package path. [Protocol tag](https://github.com/dragginzgame/ic-platform/tree/protocol-v0.3.12) ·
[Runtime tag](https://github.com/dragginzgame/ic-platform/tree/runtime-v0.23.30)

| Package | Registry SHA-256 |
|---|---|
| ic-platform-protocol | `ec713e7bafd9a9ab2dd100922599f8b8eac8ab47d8098274b8541a36e7015638` |
| ic-platform-runtime-guard | `fe64b5c78c4625e8a173c63ead773e9fac6bce17195acbd1f5e59764b1144de0` |
| ic-platform-macros | `0b70ad385f50365a66eaa529d7b475e226c0705c7dbe82f196222d9ab8784a5c` |
| ic-platform-runtime | `9aa06937f4b0335e35e4d0142b5964df3bc1afaafa6507990ea890f8876b5ece` |

### Runtime 0.23.29

Published the opt-in ICP ledger balance client from
`de5e2dbd3dc1414e4ba9ea55f6d32629861e86f3` with Toko Tooling 0.46.9.
All 59 Linux release qualification targets passed with Rust 1.100.0. The
installed ledger fixture checked both targets, default and non-default accounts,
and the typed reply and failure paths. Both fresh RustSec audits reported zero
known vulnerabilities. [ICP ledger qualification](qualification/icp-ledger.md)

Each downloaded archive matched the local package, registry checksum, annotated
tag and package source path. The Runtime registry entry includes the `icp-ledger`
feature. [Runtime tag](https://github.com/dragginzgame/ic-platform/tree/runtime-v0.23.29)

| Package | Registry SHA-256 |
|---|---|
| ic-platform-runtime-guard | `0ae1ae4f87f7c5aaf42ec2272cf37f2a00c037d965662a89db498a797106466a` |
| ic-platform-macros | `12d10d250b16fa9d86e04ae1d92e1ca342d7b02b1d91f42a4ef1ce813c99baec` |
| ic-platform-runtime | `c189d24f34216d93c5acf8bcd3c28dc7dc6046d704bf538b461c19569450d2f7` |

### Runtime 0.23.28

Published the automatic update wrapper cleanup from
[the Runtime 0.23.28 tag](https://github.com/dragginzgame/ic-platform/tree/runtime-v0.23.28).
All 58 Linux release qualification targets passed with Rust 1.100.0.
Fresh RustSec audits found zero known vulnerabilities in both lockfiles.
Each registry download matched its local archive, registry checksum and tagged
source commit.

| Package | Registry SHA-256 |
|---|---|
| ic-platform-runtime-guard | `36b681d1078a9cd00a34a7573a7535864acdc38cf3c956e94f6575d58f987121` |
| ic-platform-macros | `5b383f7936bcc264a763f207d3cc74ee59418417fe32e232a928870d1b5ce85d` |
| ic-platform-runtime | `551f3e159be2a705e5582a9f16fa097b836d3537972ab310e797d633a693c47d` |

### Types 0.21.6

Published the bounded Base32 codec for Principal text and Account checksums
from `6f2b2669a068d1d3ea71afec0b551997945c4aef` with Toko Tooling 0.46.5.
All 58 Linux release qualification targets passed, including direct comparisons
with DFINITY's Principal implementation and the ICRC-1 Account examples. Fresh
RustSec audits reported zero known vulnerabilities in both lockfiles.
[#44 — Reduce the Wasm footprint of Principal text parsing and formatting](https://github.com/dragginzgame/ic-platform/issues/44)

The registry archive matched the locally packaged bytes, registry checksum,
tagged commit and `crates/ic-platform-types` source path. The registry entry has
no `data-encoding` dependency. Its SHA-256 is
`4f6c4c1f4cd93bf0143623ad199f705151a9508c746ad9dbed3eda4972f5d14f`.
[Types tag](https://github.com/dragginzgame/ic-platform/tree/types-v0.21.6)

The release qualification compared against Types 0.21.5 to exercise the
original codec.

The Principal query rebuilt from the release commit measured 46,215 module
bytes and 26,102 code section payload bytes. Its SHA-256 is
`e80869588b94cbcec34ad409e199e418e91cf5c048c2378568377260977098be`.
[Runtime text size and compatibility](qualification/types-principal.md#runtime-text-size-and-compatibility--2026-11-26)

### Protocol 0.3.11

Published the bounded ICP transfer and CMC notification codecs for
[Platform #43](https://github.com/dragginzgame/ic-platform/issues/43) from
`00c209d679667c9c16b8427ce3ffa075a60e3278` with Toko Tooling 0.46.5.
All 58 Linux qualification targets passed, including the native Candid and
Wasm codec checks and installed verification against registry Platform 0.35.1.
Fresh RustSec audits found zero known vulnerabilities in both lockfiles.
The downloaded archive matched the local package, registry checksum, tagged
source and package path. Registry SHA-256 was
`fbbc0ec85800bfaeb3d2483433c4d26d02d46702573b9b71e0a5ba05cec1ccdb`.
[Protocol tag](https://github.com/dragginzgame/ic-platform/tree/protocol-v0.3.11)

### Types 0.21.5, Protocol 0.3.10, Runtime 0.23.27 and Platform 0.35.1

**25 November 2026**

Published the six crates from commit `02f3f9d42ad6e191523eb4ae947e129f5b564450`
with Toko Tooling 0.46.4. All 58 Linux qualification targets passed. Fresh
RustSec audits found zero known vulnerabilities in both lockfiles. Each download
matched the local archive, registry checksum, tagged commit and package path.
[Types tag](https://github.com/dragginzgame/ic-platform/tree/types-v0.21.5) ·
[Protocol tag](https://github.com/dragginzgame/ic-platform/tree/protocol-v0.3.10) ·
[Runtime tag](https://github.com/dragginzgame/ic-platform/tree/runtime-v0.23.27) ·
[Platform tag](https://github.com/dragginzgame/ic-platform/tree/platform-v0.35.1)

| Package | Version | Registry SHA-256 |
| --- | --- | --- |
| ic-platform-types | 0.21.5 | `81810d3daa26f7ee13ed687d3f093f18bda2127bba5210a81fabae7a075e1b3f` |
| ic-platform-protocol | 0.3.10 | `6d88dd91d78fd1ad65f86f5becfa44f996df85fbfd32c7368de4f99c1736555a` |
| ic-platform-runtime-guard | 0.23.27 | `26753889d6a2849a9844bef6064dbccfda89e8d76b4fbd7cc5eb6a34c4c79268` |
| ic-platform-macros | 0.23.27 | `3f481b3acededb6eddaa46d7780983123e1fff15d2f5b2931658a88cd74ac758` |
| ic-platform-runtime | 0.23.27 | `54d94d66be307c67deb2063d1e735e781e614a26d8ec0f13ba97092a03ebb788` |
| ic-platform | 0.35.1 | `897a2b545078b7ca4cb3432819afa35161864647537b049f31fc70e5b6dcd61d` |

### Platform 0.35.0 and Runtime 0.23.26

**25 November 2026**

Published both groups from commit `473711acb7fc7c2e63681d7ee4ecf49983ba4f02`
with Toko Tooling 0.46.3. Platform removes its stable-structures export.
Runtime adds the [ingress inspection hook](qualification/runtime-inspection.md)
for [Platform #42](https://github.com/dragginzgame/ic-platform/issues/42).
[Platform tag](https://github.com/dragginzgame/ic-platform/tree/platform-v0.35.0) ·
[Runtime tag](https://github.com/dragginzgame/ic-platform/tree/runtime-v0.23.26)

All 58 Linux qualification targets passed. Fresh RustSec audits found zero known
vulnerabilities in both lockfiles. The installed ingress probe admitted a
controller call, refused three ingress messages at submission, and received an
inter-canister reply from the same method refused for ingress. All four
downloads matched the local archives, registry checksums and tagged source.
The Platform registry entry has no stable-structures feature or dependency.

| Package | Version | Registry SHA-256 |
| --- | --- | --- |
| ic-platform-runtime-guard | 0.23.26 | `756ea3b8e5fcdbe314217689484bbfa01efaef453575d2ec41995aa4327e1a4c` |
| ic-platform-macros | 0.23.26 | `fb105486a41e3433f26e033575db4c99a0893ac7986b56cb9a80e0f56c1092bb` |
| ic-platform-runtime | 0.23.26 | `79d2ead82503ba05e1267836ca0c00440abe01351c188918d3c8aa605d0d7f2e` |
| ic-platform | 0.35.0 | `431a2f96f8214218d7a91e5f62c37d262fd1669be2fcc159decf4d931bb8ca7b` |

### Protocol 0.3.9

Published `ic-platform-protocol` from
[tag `protocol-v0.3.9`](https://github.com/dragginzgame/ic-platform/tree/protocol-v0.3.9)
at `dc32cfa401f844df76ec75f60347b42102362a5a` with Toko Tooling 0.46.3.
All 59 Linux qualification targets passed. Fresh RustSec audits of both
lockfiles found zero known vulnerabilities. The downloaded crate matched the
local package byte for byte, and its VCS record identified the tagged commit
and `crates/ic-platform-protocol`. The crates.io index and downloaded archive
agreed on SHA-256 `dcee9139af57d3c82c5f25016e89dd79a30d5701c82a400ef22add04b9193b41`.

### Runtime 0.23.25

Published the same-subnet creation fee and incoming cycle APIs from
[tag `runtime-v0.23.25`](https://github.com/dragginzgame/ic-platform/tree/runtime-v0.23.25)
at `4eb8002987d90030851efa49cd1a9194804e1106` with Toko Tooling 0.46.1.
All 59 Linux release targets passed, including the installed payment, refund,
replay and rollback checks. Fresh RustSec audits of both lockfiles found zero
known vulnerabilities. Each downloaded archive matched its local package,
registry checksum, tagged commit and package path.

| Package | Registry SHA-256 |
| --- | --- |
| ic-platform-runtime-guard | `bb6f6ef72ea4f7db0eb9dd5484d385ec21654103e852cecaaffd8acaad24f872` |
| ic-platform-macros | `44735718678dc109c06671ac4036a62053f6190c6010dd608d5c1e7a197014fa` |
| ic-platform-runtime | `186742997b9845806c447b095aa4358231ad2daf6963736a5767b005c17ccf5e` |

### Protocol 0.3.8

Published `ic-platform-protocol` from tag `protocol-v0.3.8` at
`4ac08dd8ddd502e6a5a90410f00af9e3ea0dc5cd`. All 59 Linux qualification
targets passed. The downloaded registry archive matched the admitted package
and identified the tagged commit and `crates/ic-platform-protocol` in its VCS
record. Registry SHA-256 was
`ac5afafd05512480789ef66466bf5c6e9b63d84e47760bed5fa8ead8c59b7cd3`.

### Runtime 0.23.24

Published the IC clock helpers for [#38](https://github.com/dragginzgame/ic-platform/issues/38)
from tag `runtime-v0.23.24` at `2161df497774d1d0d2d30b60027c7357c4a8c63b`.
All 59 Linux qualification targets passed. Fresh RustSec audits of both lockfiles
found zero known vulnerabilities. Each downloaded archive matched its admitted
bytes, registry checksum, tagged commit and package path.

| Package | Registry SHA-256 |
| --- | --- |
| ic-platform-runtime-guard | `e3c30cb68abdd77889c2273094f3c5e9b1c343fd3fbfed97fad2e2d9aa8568f0` |
| ic-platform-macros | `6d56705faf76bf52f293449e2d31306f55b5be8f88fad3468e388fef52c64a80` |
| ic-platform-runtime | `b8538fe1bdaff5b5ae6196118a29bb42859aa16858485a7cf4b66b7c958561e6` |

### Platform 0.34.19

Published `ic-platform` from tag `platform-v0.34.19` at
`7d9c3616ceb3e2d752ba44ff9b1abb3db2176273` with Toko Tooling 0.45.23.
All 59 Linux qualification targets passed and fresh RustSec audits found zero
known vulnerabilities in both lockfiles. The downloaded crate matched the
admitted archive byte for byte. Its registry SHA-256 was
`6372d2e30ba4e84ff47824dd1a4542e88215a18890afd9804fed99525bc35962`,
and its VCS record identified the tagged commit and `crates/ic-platform`.

### Runtime 0.23.23

Published the native management and Entropy APIs for
[issue #34](https://github.com/dragginzgame/ic-platform/issues/34) at tag
`runtime-v0.23.23`, commit `da089aa4caa13672dd15fb4e2ad08d1cd8c139d8`.
All 59 Linux qualification targets passed. Fresh audits of both lockfiles
found zero known vulnerabilities. Each downloaded crate matched its admitted
archive, registry checksum, source commit and package path.

| Package | Registry SHA-256 |
| --- | --- |
| ic-platform-runtime-guard | `618ab93ebd31bc39ead315250d0983925898f96b0525c7f895722e43d6c576dd` |
| ic-platform-macros | `cdb5bb90ce8e9bfb8896cca41bda386799bfd5b189f0373027728f5a0e31b810` |
| ic-platform-runtime | `882feebba07b8aa72b36e16b097e7cf974237848c93716516c8927c85e601b7e` |

### Types 0.21.4

Published `ic-platform-types` from tag `types-v0.21.4` at
`dd4d65a9b82374993a23d277d546ac55144b7209` with Toko Tooling 0.45.21.
All 59 Linux qualification targets and 58 release-tooling regression tests passed.
Fresh audits covered both lockfiles. The downloaded crate matched its admitted
archive, registry checksum, source commit and package path. Its SHA-256 is
`986979a988616a18e4e4e85bebe838a3142192e54290fcdabbffa1e5c441953b`.

### Runtime 0.23.22 and Toko Tooling 0.45.19

Published the Runtime group from tag `runtime-v0.23.22` at
`4d48989b24bb36edda12af1f46f6d8eb1e0861de`. All 59 Linux qualification
targets and 58 release-tooling regression tests passed. Fresh audits of both
lockfiles found zero known vulnerabilities. The downloaded packages matched
their admitted archives, registry checksums, source commit and package paths.

| Package | Registry SHA-256 |
| --- | --- |
| ic-platform-runtime-guard | `18ad17c256b4079de3ea347710e6ee222a8481754641a748142c2c3a62b3ab12` |
| ic-platform-macros | `8b3b45edad46665abedb5cead2c9ff983de108e6e1faab588e8906f655d32167` |
| ic-platform-runtime | `49ac0af0e78945df40f85dc34a65e47b2a9acd9716354169ecfc1911c6923f2a` |

### Native Runtime and Protocol maintenance release

Published Runtime 0.23.21 and Protocol 0.3.7 from
`757ab85f83d6f9b3b2df93eb2394a40ae3dc856f` with Toko Tooling 0.45.18.
All 59 Linux qualification targets and 58 release-tooling regression tests
passed. Fresh audits of both lockfiles found zero known vulnerabilities.
Each downloaded crate matched its admitted archive, registry checksum,
source commit and package path.

| Package | Version | Registry SHA-256 |
| --- | --- | --- |
| ic-platform-protocol | 0.3.7 | `0d8b8e67643b3107f060b90f85d7e51ea136d4e498e791e090c4810434bab545` |
| ic-platform-runtime-guard | 0.23.21 | `2af39e5414cf5bd599774d7e8e072bc7a773ce4ece50f9e29fc9a9e56d520162` |
| ic-platform-macros | 0.23.21 | `0809c6a90943bd695a56928c383308a39c21da0445518f4e0a3789f39f82f0fe` |
| ic-platform-runtime | 0.23.21 | `e9b373427677f7e0077cf0b80dc13121d9abda8fd2fbf17cbe638c25b4fc22f7` |

### Platform 0.34.18

Published `ic-platform` with canonical Types imports from tag `platform-v0.34.18`
at `6927d99b5d586e54d2711ad9d1f34d0043ffcd02`. All 59 Linux qualification
targets passed. Fresh audits of both lockfiles reported zero known vulnerabilities.
The extracted crate passed native and Wasm Clippy and native tests. The downloaded
archive matched the locally admitted archive, registry checksum, source commit
and package path. Its SHA-256 is
`b59c6bf641d9d87b4c7cac1012398998b1f4a6217b81bd580b3c84d421b43a2d`.

### Runtime bounded raw_rand release

Runtime 0.23.20 is the first published version with the opt-in bounded
`raw-rand` operation for [issue #33](https://github.com/dragginzgame/ic-platform/issues/33).
All 59 Linux qualification targets passed for tag `runtime-v0.23.20`
at `b0e87d3ef76cffad6e317e3bbf60e25531b8a474`. Fresh audits covered
both lockfiles. Each downloaded registry archive matched its admitted
archive, sparse-index checksum, source commit and package path.

| Package | Registry SHA-256 |
| --- | --- |
| ic-platform-runtime-guard | `817a7f408c0e9fe93df0b6bbb35a95be169d0dda2c4f1cf8434175d1379530a1` |
| ic-platform-macros | `dc1dcbf39f447214602a6bad4c55b06e4e4641edc75164b2e6de8a66ceb71721` |
| ic-platform-runtime | `fff03d6d6cb64dc07512368345b31afdbe78da3653762db594df4b0359b0ec5f` |

### Toko Tooling 0.45.8 and Rust hygiene release

Published all six packages on 18 November 2026 from commit
`2856344360e15e0bf8f7781842dbbe6e5c7cd8ef`. The four annotated group tags
and main were pushed atomically. All 59 qualification targets passed in the
full Linux run. Fresh audits of both lockfiles reported zero vulnerabilities.
The 58 release-tooling regression tests also passed.

Each registry archive matched the locally admitted archive, sparse-index
checksum, tagged source commit and package path. Local evidence is in
`target/release-qualification/1795033001411-4064011/receipt.json` and
`target/hygiene-release/published.json`.

| Package | Version | Registry SHA-256 |
| --- | --- | --- |
| ic-platform | 0.34.17 | `866eba5d2c1bf18457a3c2a5c1a306dab075626efbe9c83acf1eeb952d58a023` |
| ic-platform-macros | 0.23.18 | `3255bda21deaeaf1998bf8fd8b187740f68bb1f20865ba2c9613f023e26ef7b2` |
| ic-platform-protocol | 0.3.6 | `34a9e427266040f66a8a1734942cb8adecfeee30ad84e186bbe155ed5eafcae6` |
| ic-platform-runtime | 0.23.18 | `b7381b5315043417fe9c309223c516f0c43a4c1c5dc5620726b72f1a4785746e` |
| ic-platform-runtime-guard | 0.23.18 | `d55a56b4aa7dd39d2217d73481899f3b28bb00ca78670b3095917531dd316502` |
| ic-platform-types | 0.21.3 | `1ebaae959b3a485c68803aa242a967568ed15411208670de5a858da84324dba0` |

### Stable structures export release

Select Platform 0.34.16 for [Platform #30](https://github.com/dragginzgame/ic-platform/issues/30).
The optional `stable-structures` feature directly re-exports upstream 0.7.2 with
unchanged collection/memory/iterator/error identities and persisted formats.
The unmodified upstream crate uses Apache-2.0. Its archive SHA-256 was
`8ee3372ddc0cf2a747fc26ce2d075a240ed6bfab151e63bc70109e8967f7ce6f`.
Defaults remain empty; allocation, migration and installed consumer lifecycle
acceptance remain with Storage. Other product groups retain their versions.

Fresh registry review confirms Platform 0.34.15 as the published baseline,
Stable Structures 0.7.2, Testkit 0.110.0, Host Process 0.81.0, Host Artifacts/FS
0.80.3, Build 0.87.4 and Toko Tooling 0.45.0. Wire 0.24.4 is newer than the pinned
Auth fixture's 0.24.2; defer that optional upgrade to Wire consumer maintenance,
retaining the actual installed Auth checks for this release. No supplier upgrade
is inferred from this bounded re-export request.

Use the full clean-source qualification catalog with the pinned disposable
Query/Blob sources, then main and annotated `platform-v0.34.16`, one supported
publication attempt and independent registry archive/source readback. The
focused host/Wasm and extracted-archive checks already pass. CI stays
asynchronous; this supplier release does not establish Storage adoption.

The focused Linux run checked upstream type identity, host memory reopen, Wasm
Clippy, documentation and dependency graphs. All 75 Platform feature tests,
12 doctests and 56 release-tooling regressions passed alongside workflow lint.
An extracted archive passed the integration test and Wasm compilation.
Focused logs were recorded under `target/stable-structures/`.

Platform 0.34.16 is published from clean source
`a8cd1b8218175a1f345740a0b2e110d06ebdbd0c`, with main and annotated
`platform-v0.34.16` pushed atomically. The complete local gate passed in 259.40
seconds, including fresh zero-vulnerability audits of both locks at RustSec
`233155b4025b854c68a4b199c0e32d7fd53291a2`. Receipt:
`target/release-qualification/1794957987645-3181219/receipt.json`.

The single supported upload is retained at
`target/publication/publish.selection.lPkCa0`. Archive native/Wasm all-feature
Clippy, native tests and independently fetched source provenance passed.
The independently downloaded registry archive matches the admitted archive,
sparse index and clean tagged VCS source, SHA-256:
`370a236d0cc0e5a7328b344d8493cf367dd83178257ee809a48716fdb7301c4c`.
Readback: `target/deploy-platform-03416/published.json`.

Post-push review of the direct optional re-export, empty defaults, upstream type
identity tests, candidate version callers and CI/release wiring found no further
actionable issue. [CI](https://github.com/dragginzgame/ic-platform/actions/runs/44200053776)
and [Types qualification](https://github.com/dragginzgame/ic-platform/actions/runs/44200053718)
were observed in progress, not awaited or claimed passing. Platform #30 is closed
on verified supplier publication. Next: Storage selects 0.34.16 with defaults
disabled and `stable-structures` enabled, verifies a single upstream 0.7.2 and
runs its installed upgrade/rollback acceptance. No sibling migration is claimed.

### Tooling-only release-flow follow-up — 17 November 2026

Remove `check-release-evidence` and the Types `publication-refusals` profile
from routine release qualification. CI and affected-tooling work retain the
regression suite. Fresh real audit collection and publication admission remain
unchanged; changed catalog hashes invalidate older qualification receipts.
The focused suite passes all 55 tests, and formatting passes.

This delivery also records the fresh [Platform #27](https://github.com/dragginzgame/ic-platform/issues/27)
upstream review. The issue remains open awaiting compatible supplying releases.
No public package source, manifest, dependency contract or version changes in
this maintenance commit; package inventories were inspected. Therefore this is
GitHub source delivery only, with no tag or crates.io upload. Platform 0.34.15
remains the current release. Pre-existing bytes 1.12.2 lock updates and the
qualification registry Platform refresh remain local and outside this delivery.
Focused evidence: `target/deploy-flow-followup/checks.log`.

### Independent status admission and qualification-flow release

Select Platform 0.34.15 for [Platform #29](https://github.com/dragginzgame/ic-platform/issues/29)'s
independent direct-signature status-envelope admission. The parent supplies only
returned bytes and approved public binding; exact expiry comparison and routing
policy remain explicit. [Platform #26](https://github.com/dragginzgame/ic-platform/issues/26)'s
qualified single-Make-graph collector and shared publication admission are included.
Other product versions remain unchanged; qualification retains Testkit 0.109.0
and its pre-existing registry Platform 0.34.14 lock selection.

Registry review on 17 November 2026 confirmed 0.34.14 current and 0.34.15 absent.
Run final clean-source qualification with pinned Query/Blob copies, deliver main
and annotated `platform-v0.34.15`, then invoke the supported publisher once.
No separate dry run is required. Independently verify registry checksum and VCS
source after upload; hosted CI remains asynchronous. External-signer publication
and Tooling/Canic/Backup adoption remain separate consumer gates.

Platform 0.34.15 is published from clean source
`bede5a80a6968d3d6c780ebe418704b35c78f080`; main and annotated
`platform-v0.34.15` were pushed atomically. Schema-2 receipt:
`target/release-qualification/1794945604681-156039/receipt.json`.
All 60 distinct catalog targets passed in one serial Make graph; fresh audit
preparation plus qualification took 196.20 seconds (194.81 seconds qualification).
Both locks report zero known vulnerabilities against freshly prepared RustSec
`233155b4025b854c68a4b199c0e32d7fd53291a2`. Informational maintenance warnings
and the retained Agent/derivation obligation remain separate from this release.

The supported adapter performed one upload with no preceding dry run:
`target/publication/publish.selection.XVfwZW`. Extracted-archive all-feature
native/Wasm Clippy, native tests and independently fetched source provenance
passed. The downloaded registry archive matches the sparse index, admitted
archive and tagged VCS source; SHA-256:
`70d95425a6f387880d21e9ce37e83ff6aea3fde380685f25573720231e71c30c`.
Independent readback: `target/deploy-platform-03415/published.json`.

Post-push review confirmed the narrow direct-signature admission constructor,
explicit caller expiry/routing policy, unchanged other product versions and
retained full release obligations. Hosted
[CI](https://github.com/dragginzgame/ic-platform/actions/runs/44165222271) and
[Types qualification](https://github.com/dragginzgame/ic-platform/actions/runs/44165222267)
were observed once in progress, not awaited or claimed passing. Native execution
is Linux evidence; consumer migration and new macOS evidence remain separate.

Next, [Tooling #12](https://github.com/dragginzgame/ic-tooling/issues/12) can adopt
0.34.15 for independent parent-side status admission and qualify/publish the
external signer, followed by [Canic #5](https://github.com/dragginzgame/canic/issues/5)
and Backup integration. [Platform #27](https://github.com/dragginzgame/ic-platform/issues/27)
retains the separate upstream RustSec obligation.

### Exact offline signing and secp256k1 query release

Select Platform 0.34.14 for issues #28 and #29: explicit secp256k1 signed queries
and exact offline update/status signing for both Ed25519 and secp256k1. Defaults
remain empty; caller trust, expiry, approval and provider custody remain explicit.
Testkit 0.109.0 is selected throughout qualification and materialized Auth/Blob
fixtures. Existing locked Host Process 0.80.5, registry Platform 0.34.13 and
zeroize 1.9.2 selections are included in the qualified source. Other product
groups retain their versions.

Registry review confirmed 0.34.13 current and 0.34.14 absent on 2026-11-17.
Run the complete clean-source catalog with pinned Query/Blob qualification
copies, then deliver main and annotated `platform-v0.34.14`. Publish only Platform
through the supported adapter and independently verify its registry archive.
Hosted CI remains asynchronous; Tooling/IC DB/Canic adoption stays separate.

Platform 0.34.14 is published from clean source
`e186c72c7c61bea42451cc515c54626ce96c3505`; main and annotated
`platform-v0.34.14` were pushed atomically. The complete local catalog passed:
`target/release-qualification/1794942693709-3663456/receipt.json`.
Both lockfile audits found zero known vulnerabilities with freshly prepared
RustSec `233155b4025b854c68a4b199c0e32d7fd53291a2`; informational maintenance
advisories remain separate obligations in #27. Pinned Query/Blob copies were
used, and no sibling checkout changed.

Archive admission passed extracted-package all-feature native/Wasm Clippy,
native tests and independently fetched source provenance. The dry run and single
upload are retained under `target/publication/check.selection.MV9b3o` and
`target/publication/publish.selection.ZZYW7l`. Independent registry readback
matches the sparse index, admitted archive and tagged VCS source:
`2dcba0aa65357edaf6b76560212fb1fa62355767e46af172ffb0d233d37f99b2`.
Readback record: `target/deploy-platform-03414/published.json`.

Post-push review confirmed exact caller-supplied expiry and arguments, a single
request-status path, shared signature admission, empty defaults and unchanged
other product versions. Hosted [CI](https://github.com/dragginzgame/ic-platform/actions/runs/44156804385)
and [Types qualification](https://github.com/dragginzgame/ic-platform/actions/runs/44156804396)
were observed once in progress; neither was awaited or claimed passing.
Native execution is Linux evidence; new macOS and production-consumer proof
remain separate.

Next: Tooling #12 can adopt the published exact signer APIs and qualify provider
selection/unlocking, followed by Canic #5 integration for Backup. IC DB can
adopt secp256k1 signed queries and qualify removal of its direct Agent dependency.
Platform #26 remains the release-flow review; upstream RustSec work stays in #27.

### Runtime test layout release

Select coordinated Runtime/macros/guard 0.23.17 after registry review confirmed
0.23.16 current and 0.23.17 absent on 2026-11-17. The final inline Runtime test
and reentrancy helper move into a separate test module; implementation and test
bodies remain unchanged. The patch identifies changed package contents, with no
public API or execution-semantic change. Other product groups remain unchanged.

Run the complete local catalog at clean source, deliver main and annotated
`runtime-v0.23.17`, then publish guard and macros before Runtime. Each package
requires archive/source admission and independent registry checksum readback.
Hosted CI remains asynchronous; siblings remain read-only. Existing unrelated
lockfile supplier updates are preserved separately and excluded from this release.

All three packages are published from clean source
`4ed20435b632c108b21a08d3a4855b9c540b751a`; main and annotated
`runtime-v0.23.17` were pushed atomically. Complete local catalog receipt:
`target/release-qualification/1794928467194-400764/receipt.json`.
Both lockfile audits found no known vulnerabilities using freshly prepared RustSec
`233155b4025b854c68a4b199c0e32d7fd53291a2`. The pinned actual Auth installed
fixture passed all five cases with Runtime 0.23.17.

| Package | Independent registry archive SHA-256 | Dry run / single upload under target/publication |
| --- | --- | --- |
| ic-platform-runtime-guard 0.23.17 | `32124ec3fa34eb2a21a2818a8578757057d9fb2eb57f6355f73d925bc46e2258` | `check.selection.YPxT2X` / `publish.selection.ecvy89` |
| ic-platform-macros 0.23.17 | `8b291d0610822352f1b69e21ec5669b2f2a56b5629c09fd719374b3b5ea9a74e` | `check.selection.4BImwS` / `publish.selection.Z4O8O6` |
| ic-platform-runtime 0.23.17 | `dfc857c146215a6f2ae50e724c70b7afffaebeb407c54c283f6860357d5da439` | `check.selection.enqLz8` / `publish.selection.Jf60BE` |

Each archive matches the sparse index, admitted archive and tagged VCS source.
Extracted-archive all-feature native/Wasm Clippy, native tests and independent
source provenance passed before each single upload. Combined readback:
`target/deploy-runtime-02317/published.json`.

The initial catalog attempt at `1794928361073-355406` refused the advanced
sibling Query HEAD. The successful run used the existing disposable
`QUERY_SOURCE=target/deploy-query-source` and `BLOB_SOURCE=target/blob-types-source`
copies at their pinned revisions, with all required Query input hashes verified.
No sibling checkout changed. The original root and qualification lockfile supplier
updates remain outside the release and are restored with the new Runtime cohort.

Post-push review confirmed unchanged production/test bodies, ordinary module
discovery, empty defaults and exact support-package coupling. Hosted
[CI](https://github.com/dragginzgame/ic-platform/actions/runs/44112948400) and
[Types qualification](https://github.com/dragginzgame/ic-platform/actions/runs/44112948614)
were observed once in progress; neither was awaited or claimed passing. Native
execution remains Linux evidence, and broader product/consumer gates remain separate.

### Compatible dependency requirements release

Select Platform 0.34.12, Protocol 0.3.4 and coordinated Runtime/macros/guard
0.23.16. Product Types requirements now admit compatible `0.21.2` patches;
Runtime macros and guard retain exact implementation coupling. Ordinary
qualification uses compatible Host Process, Testkit, Types and WAT requirements
with unchanged supplier lock selections. Explicit frozen comparisons stay pinned.
Types 0.21.2 is unchanged and is not republished. Registry review on 2026-11-17
confirmed the selected versions absent and their predecessors current.

Run the complete local catalog at clean source, then deliver main with annotated
`platform-v0.34.12`, `protocol-v0.3.4` and `runtime-v0.23.16` tags. Publish guard
and macros before Runtime, followed by Protocol and Platform; independently
verify every registry archive and its source. Keep CI asynchronous and sibling
checkouts read-only.

All five packages are published from clean source
`69ba457c282167ebac271ae35a3e8339b4d24e54`; main and all three annotated tags
were pushed atomically. Complete local qualification passed once; receipt:
`target/release-qualification/1794909927485-1025311/receipt.json`.
The refreshed RustSec database was `1ca85dba53f83451679549b7d6cc8c73796a3b74`;
the root-lock audit found no known vulnerabilities.

| Package | Independent registry archive SHA-256 | Dry run / single upload under target/publication |
| --- | --- | --- |
| ic-platform-runtime-guard 0.23.16 | `153f322c800d2bb8e428bd597305834e5750d1f52d357b68aadc73fc2a9690a7` | `check.selection.1og2Vw` / `publish.selection.wBHaV4` |
| ic-platform-macros 0.23.16 | `affde65d589d002a963eaaac97538eee39021c805125223076c65f55593cac2b` | `check.selection.ZoN8Iz` / `publish.selection.oBDYw9` |
| ic-platform-runtime 0.23.16 | `0724826cb1344a689458e60d0e3ddcc92331ae5b82264ecdaff887923645018d` | `check.selection.VX3g6S` / `publish.selection.QKw0FG` |
| ic-platform-protocol 0.3.4 | `f9263bb1cc99bf3eb81f6c23144873561ea7e52caa1e420a1cd58d3d2e1c5f85` | `check.selection.h9gtM8` / `publish.selection.yM7Jg2` |
| ic-platform 0.34.12 | `22210d3951d67ea8f10e997ab05535e71c3106f4813b97832d4feac4ec1f732a` | `check.selection.pPRNx5` / `publish.selection.0Z7YGJ` |

Each archive matches the sparse index, admitted archive and tagged VCS source.
Extracted-archive all-feature native/Wasm Clippy, native tests and independent
source provenance passed. Registry dependency records confirm Types `^0.21.2`
in Platform, Protocol and Runtime and exact `=0.23.16` guard/macros in Runtime.
Combined readback: `target/deploy-compatible-deps/published.json`.

After guard/macros publication, the source gate refused Runtime before upload
because a concurrent edit changed qualification's Host Process lock selection
from 0.80.3 to 0.80.4. With explicit maintainer approval, that edit was saved,
the tagged lock restored, and only the unpublished crates resumed. Every crate
was uploaded once. The 0.80.4 lockfile was restored byte-for-byte afterward and
remains a separate uncommitted change, outside this release receipt. The refused
selection is `target/publication/selection.DumnDJ`; original and resumed logs
are retained under `target/deploy-compatible-deps/`.

Post-push review confirmed compatible Types requirements, exact Runtime support
coupling, unchanged resolved supplier versions and one canonical Types identity.
Hosted [CI](https://github.com/dragginzgame/ic-platform/actions/runs/44062398383)
and [Types qualification](https://github.com/dragginzgame/ic-platform/actions/runs/44062398587)
were observed in progress once; neither was awaited or claimed passing. Native
execution remains Linux evidence; Types itself and siblings were not delivered.

### Capture hash promotion release

Protocol 0.3.3 fixes the capture-status module-hash promotion incompatibility in
[Platform #11](https://github.com/dragginzgame/ic-platform/issues/11).
Known bare byte hashes retain their original bytes and 32-byte cap; incompatible
present shapes refuse, including empty non-byte vectors. Required-version
upgrade status admission is unchanged. Registry review on 2026-11-17 confirmed
Protocol 0.3.2 current and 0.3.3 absent. Other product crates are unchanged.

Qualification adopts registry Platform 0.34.11 and centralizes the unchanged
Host Process/tempfile selections in its workspace catalog. Use the complete
local release catalog, clean source and annotated `protocol-v0.3.3` tag, then
the supported publication adapter and independent archive/source readback.
Hosted CI remains asynchronous. Backup migration and installed acceptance stay
separate from supplier publication; siblings remain read-only.

Protocol 0.3.3 is now published from clean source
`64897c9c522ab6730620985b6d58607d9c593903`. Main and annotated
`protocol-v0.3.3` were pushed atomically. Complete local qualification passed
once; receipt: `target/release-qualification/1794908767625-441680/receipt.json`.
The refreshed RustSec database was
`f1ef79c9372c776559b4d7e8fc4d413af5f807dc`; the root-lock audit found no known
vulnerabilities. Existing informational unmaintained warnings remain recorded.

Independent registry archive SHA-256:
`4676f2fabfff6a9aab9d6cccdf2a5870059e88b21345bc1913818be621dc1f34`.
It matches the sparse index, admitted local archive and exact clean tagged VCS
source. Extracted-archive all-feature native/Wasm Clippy, native tests and fetched
source provenance passed before the single upload. Retained dry run:
`target/publication/check.selection.joMLmr`; upload:
`target/publication/publish.selection.1UVe6f`; independent readback:
`target/registry-readback/ic-platform-protocol-0.3.3/verified.json`.

Post-push review confirmed capture-only promotion, pre-allocation byte-shape and
size admission, unchanged upgrade-status semantics and original-byte regression
evidence. Hosted [CI](https://github.com/dragginzgame/ic-platform/actions/runs/44059271760)
and [Types qualification](https://github.com/dragginzgame/ic-platform/actions/runs/44059271726)
were observed in progress once; neither was awaited or claimed passing. Native
execution remains Linux evidence; Backup adoption remains separate.

### Module layout release

Select Platform 0.34.11, Protocol 0.3.2 and coordinated Runtime/macros/guard
0.23.15 for the installed Toko Tooling module-layout rule. Thirteen source modules move
to `mod.rs` with byte-identical contents and unchanged public paths. Candidate
qualification pins and locks follow the new versions; registry comparison
suppliers stay pinned. Types 0.21.2 is unchanged and is not republished.
Registry review on 2026-11-17 confirmed all selected versions absent and the
preceding published versions current.

Run the complete local catalog at clean source, then push annotated
`platform-v0.34.11`, `protocol-v0.3.2` and `runtime-v0.23.15` tags with main.
Publish guard and macros before Runtime, followed by Protocol and Platform,
using the supported publication adapter and independent archive/source readback
for each package. Hosted CI remains asynchronous; siblings stay read-only.

All five packages are now published from clean source
`80a5b488666629dd28152f6bcb6d489091d55994`. Main and all three annotated
tags were pushed atomically. The complete local catalog passed once at this
source; receipt: `target/release-qualification/1794907293508-4193179/receipt.json`.
The root-lock audit found no known vulnerabilities against current RustSec
`02e2517f457a359fc6d3440ea4560c8ea188fee8`.

| Package | Independent registry archive SHA-256 | Dry run / single upload under target/publication |
| --- | --- | --- |
| ic-platform-runtime-guard 0.23.15 | `4fa857e5bba51d6b57286fa6b09f2bbe430da574bb187376c7c77adb896cfb99` | `check.selection.MDQ6VT` / `publish.selection.A0kNpB` |
| ic-platform-macros 0.23.15 | `b2d98162c6fbea8d9ea5893db8efad17fa4860c221ef4b3a3e66c5e94e6c53cd` | `check.selection.HKkjVt` / `publish.selection.9fDxZw` |
| ic-platform-runtime 0.23.15 | `654fbae9abca1d9f1ccf1aa7835ba1303b08bc828706f12c0e8a45446a206410` | `check.selection.SZZfzo` / `publish.selection.R0XHlY` |
| ic-platform-protocol 0.3.2 | `b2b1db444c839e816c1f2b6edec5ef8966a3f022a73a12819cc0db8477e5b560` | `check.selection.qzr3ST` / `publish.selection.g4bC2B` |
| ic-platform 0.34.11 | `6269645258c22c1cccbaaf62ec710b7a30fbbcfe879aff6a53ba53b8526c9c84` | `check.selection.eFMZSt` / `publish.selection.uKCB9W` |

Every archive matches the sparse index, admitted local archive and exact tagged
VCS source. Extracted-archive all-feature native/Wasm Clippy, native tests and
independently fetched provenance passed before each single upload. Combined
readback: `target/deploy-module-layout/published.json`; individual records are
under `target/registry-readback/<package>-<version>/verified.json`.

Post-push review confirmed byte-identical module moves, unchanged public paths,
coordinated exact Runtime dependencies and updated candidate qualification pins.
Hosted [CI](https://github.com/dragginzgame/ic-platform/actions/runs/44055562803)
and [Types qualification](https://github.com/dragginzgame/ic-platform/actions/runs/44055562983)
were observed in progress once; neither was awaited or claimed passing. Native
execution remains Linux evidence. Siblings and unchanged Types were not delivered.

### Backup fixture and projection release

Protocol 0.3.1 supplies the bounded response fixture constructors and separate
minimal capture-status projection requested in
[Platform #11](https://github.com/dragginzgame/ic-platform/issues/11).
Required-version upgrade status admission is unchanged. Registry review on
2026-11-17 confirmed Protocol 0.3.0 current and 0.3.1 absent. Other product crates
are unchanged and are not selected for publication. Qualification also adopts
published Platform 0.34.10 and Host Process 0.80.3.

Run the complete local catalog at clean source, retaining the explicit receipt;
deliver main and annotated `protocol-v0.3.1`, then run the supported publication
adapter and independently verify registry archive/source identity. Hosted CI
remains asynchronous. Backup migration and installed acceptance remain separate;
see the [supplier contract](qualification/management-snapshots.md).

Protocol 0.3.1 is published from clean source
`68862a50775ec692c0feb176b6b76fb845355a33`; main and annotated
`protocol-v0.3.1` were pushed atomically. Complete local catalog receipt:
`target/release-qualification/1794906541699-4021355/receipt.json`.
The root-lock audit found no known vulnerabilities using current RustSec
`02e2517f457a359fc6d3440ea4560c8ea188fee8`.

The initial attempt at `target/release-qualification/1794906427266-3965735`
refused a stale candidate Protocol pin in the private Query fixture generator.
Candidate versions now derive from product manifests; the frozen registry
comparison is unchanged. The complete catalog passed after this correction.
Pinned Query/Blob qualification copies were used; no sibling source changed.

Independent archive SHA-256:
`20790281ca3d8f457262dc008357c4a95a9fe1176c8f68a1ca674a2e916e02c8`.
It matches the sparse index, admitted local archive and exact clean tagged VCS
source. Extracted-archive all-feature native/Wasm Clippy, native tests and fetched
source provenance passed before the single upload. Evidence:
`target/publication/check.selection.T4NRWz`,
`target/publication/publish.selection.E6fSB9`, and
`target/registry-readback/ic-platform-protocol-0.3.1/verified.json`.
Native execution is Linux evidence. Hosted
[CI](https://github.com/dragginzgame/ic-platform/actions/runs/44053631968) and
[Types qualification](https://github.com/dragginzgame/ic-platform/actions/runs/44053632187)
were observed in progress once; neither was awaited or claimed passing.

The maintainer authorized crates.io deployment from public
`dragginzgame/ic-platform` and then selected **Types independently after
qualification**. Downstream production migration remains a separate gate.
This sequencing does not waive retained identity contracts, archive/real-consumer
proof, supported hosts, source provenance or registry readback. Siblings remain
read-only. All six product crates are now published; qualification packages remain private.
See the [complete publication record](qualification/2026-11-16-publication.md).

### Initial Types release selection

Types 0.21.1 follows registry 0.20.4 and delivered source 0.21.0. Its patch increment
identifies changed package metadata/documentation after source delivery. Principal,
Account/Subaccount, Serde and opt-in self-authentication retain their contracts;
caller-buffer text rendering is additive. Empty defaults remain mandatory.
Protocol 0.2.1, Platform 0.34.2 and coordinated Runtime 0.23.8 advance because
normalized exact Types dependency contents change. Those were prepublication source increments; the subsequent independent releases
are recorded below.

The repository publisher is `https://github.com/dragginzgame/ic-platform`.
Read-only `cargo owner --list` reported `borovan` on 2026-11-16. Credentials stay
with Cargo and are never recorded. The first publication selected only `ic-platform-types`, targeting `crates-io`
with all features. The later roster covers the remaining five packages.

### Qualification and execution

[The Types profile catalog](../ci/types-release-profiles.json) names the retained
contract, independent consumer, portable graph, actual archive and Runtime type
crossing checks. The [real-consumer proof](qualification/types-release.md) uses
pinned Auth passive model source in an isolated workspace; it does not migrate
Auth's working tree or claim full Auth application acceptance.

The authenticated Toko Tooling 0.44.7 installation supplies publication selection,
retained attempts, source checks, release metadata checks and archive provenance.
The generic release runner is not enabled. The first Types release uses an
explicit reviewed commit and annotated `types-v0.21.1` tag, followed by the
supported `make publish-check PACKAGE=ic-platform-types` and
`make publish PACKAGE=ic-platform-types` adapter. Its Types admission requires:

- Clean source, only Types publishable, empty defaults and the intended repository.
- An annotated tag at HEAD, independently observed at the remote.
- Record exact-commit hosted CI observations separately. The maintainer selected
  passing local qualification as the upload gate; do not wait for CI completion
  or claim uncompleted host checks passed.
- Successful registry observation showing the exact version absent; lookup failure
  and an existing version both refuse instead of triggering a blind retry.
- Security audit, the complete profile catalog and archive provenance fetched
  from the declared repository. Evidence is retained below `target/`.

The supported runner rechecks source and retains intent, dispatch, Cargo output
and completion statuses. An interrupted upload requires registry/provenance
reconciliation before any new attempt. Success still needs independent sparse
index and archive readback. Types 0.21.1 is now published; its [publication record](qualification/types-0.21.1-publication.md)
binds the upload and independent registry readback.

### Supplier review

The 2026-11-16 direct-supplier review retained crc32fast 1.5.5, data-encoding
2.11.1, serde 1.0.229, serde_bytes 0.11.19, sha2 0.11.1, serde_json 1.0.154
and serde_test 1.0.177. The existing thiserror 2.0.18 selection is retained for
PocketIC cohort alignment; optional refresh to 2.0.21 is deferred to the next
dependency-maintenance batch. No dependency upgrade is needed for this release.
RustSec database commit `02e2517f457a359fc6d3440ea4560c8ea188fee8` matched its
remote HEAD at review. Root-lock audit found no vulnerabilities. The existing
serde_cbor unmaintained warning belongs outside the Types product closure.

The initial Types release did not qualify other groups. Their subsequent local,
archive and registry evidence is recorded separately below; none of these releases
claims completion of the full rebuild. The pinned shared contracts are
[release execution](https://github.com/dragginzgame/toko-tooling/blob/626da7cd9626cc2e152594862a2d82ea82ef51da/docs/releases.md)
and [Cargo publication](https://github.com/dragginzgame/toko-tooling/blob/626da7cd9626cc2e152594862a2d82ea82ef51da/docs/cargo-publication.md).

The Types host workflow preserves repository/secret/format checks, Types and
consumer profiles, native/Wasm graph checks and Runtime identity crossing. The
full CI workflow remains unchanged in scope. Its simulator and other product
checks are separate release obligations, not Types dependencies. The preceding
source run passed Linux but failed macOS PocketIC server setup; no simulator
qualification is inferred from the focused Types workflow.

### Remaining groups: independent publication

The maintainer subsequently directed publication of every remaining implemented
product scope and confirmed updated local release rules. This extends independent
sequencing to Platform, Protocol and Runtime/support packages. It does not claim
production migration or completion of the broader design. Hosted CI is not awaited.

Select Platform 0.34.3, Protocol 0.2.2 and coordinated Runtime/macros/guard 0.23.9.
Types 0.21.1 is already published and unchanged. The new patch increments account
for publication metadata and packaged documentation after source delivery.
Registry baseline checks returned Platform 0.33.7 and Runtime/support 0.22.5;
Protocol returned an observed 404, distinguishing a new package from lookup failure.

The [local catalog](../ci/release-profiles.json) preserves all implemented group
checks, including installed Runtime and fresh observed certificates/signatures.
`make qualify-release` binds complete logs, audit and catalog to clean source.
Pass its explicit `RELEASE_RECEIPT` to `make publish-check PACKAGE=...` and
`make publish PACKAGE=...`. Admission verifies receipt/log hashes, source, annotated
remote group tag, registry absence, all-feature Cargo packaging, extracted-archive
native/Wasm Clippy and native tests, and independently fetched archive provenance.
No existing receipt is silently selected and no upload is automatically retried.

Publish guard and macros first, then Runtime, Protocol and Platform. Independently
read back each registry archive and checksum before proceeding to dependents.
The same registry Types version must be used across public identities. Keep the
experimental Runtime limits, strict Platform refusals, and selected Protocol
surface explicit; no removed legacy facade is restored or silently promised.

### Native-read and consumer publication

Platform 0.34.5 and Protocol 0.2.4 are published from clean source
`1e92703bc803b81dbe1e3d815fd1077d440d62b4`, with annotated
`platform-v0.34.5` and `protocol-v0.2.4` tags pushed atomically with main.
Both add compatible opt-in capabilities; existing defaults stay empty. Types
0.21.1 and Runtime/macros/guard 0.23.12 have unchanged product contents and are
not republished. The complete local release catalog now includes actual Query,
Registry envelope/placement and native read qualification alongside existing
installed and certificate checks. Hosted CI remains asynchronous.

Registry review on 2026-11-16 confirmed the selected versions absent and current
baselines Platform 0.34.4 / Protocol 0.2.3. Types 0.21.1 and Testkit 0.107.1 remain
current. Toko Tooling 0.44.8 is newer than the installed, reviewed 0.44.7; its optional
adoption is deferred outside this active release under the baseline's release
latency rule. The existing thiserror hold and frozen Auth supplier selections
remain unchanged. Newly added transport suppliers were reviewed at implementation
selection; their provenance and qualification are recorded in
[Query's hard-cut boundary](qualification/query-hard-cut.md).

The complete local catalog passed at that commit; its receipt is
`target/release-qualification/1794853493857-3415366/receipt.json`. Packaging caught
and corrected an accidental thiserror lock refresh before delivery: the root now
retains the documented exact 2.0.18 constraint required by published Types. Both
extracted archives passed all-feature native/Wasm Clippy, native tests and
independently fetched source provenance checks. Hosted CI was not awaited.

| Package | Registry archive SHA-256 | Dry run / upload evidence under `target/publication/` |
| --- | --- | --- |
| [ic-platform-protocol 0.2.4](https://crates.io/crates/ic-platform-protocol/0.2.4) | `0a3177e65f7005b317a0eac7f3fafc257d7aee16f72bf2be9419dd43b1fd8409` | `check.selection.aKLPRZ` / `publish.selection.Ln2b2D` |
| [ic-platform 0.34.5](https://crates.io/crates/ic-platform/0.34.5) | `acc6568e65c44808ebdf058087f24398ca165c79a17ce8ea84bbeac85608946d` | `check.selection.SAbgGR` / `publish.selection.16j0OP` |

Each upload ran once. Independent downloads matched sparse-index checksums,
locally admitted archives and exact clean-source VCS identities; reproduction and
readback are retained at `target/registry-readback/1794853805046/verified.json`.

The published product cohort passed actual consumer qualification:
184 Query topology/CLI tests plus Clippy, and all five installed Auth tests.
Product dependencies resolve from crates.io, with one Platform 0.34.5 and Types
0.21.1 identity and no Agent or legacy Platform. Protocol is 0.2.4 and Runtime
remains 0.23.12. Reproduction, full metadata and results are retained at
`target/registry-cohort/1794853809864/verified.json`. The independent schema
fixture remains private; sibling production sources are unchanged. macOS proof
and the separate Agent signing/derivation obligation remain open.

### Supplier cohort — 16 November 2026

The selected compatible releases are Types 0.21.2, Runtime/macros/guard 0.23.13,
Protocol 0.2.5 and Platform 0.34.6. Registry review confirmed their preceding
versions as current and each candidate absent before preparation. Toko Tooling
0.44.9 is adopted through its supported installer in both workspaces and in
materialized candidate consumer manifests. Original archived source and explicitly
frozen historical comparison evidence remain unchanged. Testkit 0.107.1 and Wire
0.24.2 remain current. Registry Types 0.21.1 and Platform 0.34.4 are deliberately
retained as independent qualification oracles, not candidate product suppliers.

Types removes the exact thiserror hold; the product lock selects 2.0.21 while
PocketIC qualification can retain 2.0.18. Runtime adds synchronous stable-memory,
liquid-cycle/burn and version-one HTTP cost operations. Protocol adds bounded
raw_rand, explicit version-one HTTP encoding and chunk-cache codecs. Platform
adds strict native ingress packet admission using upstream request identities.
The corresponding qualification documents retain each consumer's remaining gates.
These releases do not close the outstanding Query, Backup, Scheduling, Entropy
or Wasm Store production migrations or the separate Agent crypto obligation.

The complete local release runner now includes the existing Types profile catalog
alongside the other product groups. Both catalog hashes are receipt-bound, and
Types uses the same package/source/remote-tag/registry/archive admission as every
other selected package. Publication proceeded with Types first, followed by the Runtime guard, macros,
Runtime, Protocol and Platform. Each upload was read back independently before
its dependents. Hosted CI ran asynchronously.

This cohort is now published and independently read back. See the
[complete supplier publication evidence](qualification/2026-11-16-supplier-publication.md)
for source/tag identity, checksums, retained attempts and registry-backed Query/Auth results.

### Signed transport and selected protocol release

The 2026-11-16 deployment selects Platform 0.34.7, Protocol 0.2.6 and coordinated
Runtime/macros/guard 0.23.14, after checking current registry baselines. Types
0.21.2 is unchanged. Both workspaces and materialized candidate qualification
consumers adopt Toko Tooling 0.44.11 through its supported installer/selection. The
reviewed tooling archive checksum is
`7d16b815ae322ae3f88580ee6af1611bdafde08b77592cd886bfa0eece0f1be8`.

Platform adds explicit Ed25519 signing, exact-envelope dispatch, signed queries
and authenticated original-request observation. Protocol adds management snapshot
formats and bounded Caffeine codecs. Runtime adds the synchronous replicated
execution observation. Query's portable schema corpus removes its private fixture
dependency. Full consumer migration and the CLI custody/management acceptance
journeys remain separate from independently qualified supplier publication; see
[the Blob contract](qualification/blob-suppliers.md) and
[management snapshot scope](qualification/management-snapshots.md).

Run the complete local release catalog at the clean release commit, then publish
guard, macros, Runtime, Protocol and Platform in that order with independent
registry readback between dependency layers. Hosted CI is observed asynchronously,
not awaited. No sibling delivery or unchanged Types release is selected.

This cohort is now published and independently verified. See the
[signed supplier publication evidence](qualification/2026-11-16-signed-supplier-publication.md)
for registry checksums, source tags, complete local qualification and retained attempts.

### External signing and management/ledger release

The selected compatible releases are Platform 0.34.8 and Protocol 0.2.7.
Registry checks on 16 November confirmed baselines 0.34.7 and 0.2.6 and absence
of both candidates. Types 0.21.2 and Runtime/macros/guard 0.23.14 product contents
are unchanged. Qualification and generated Auth/Blob consumers select Testkit
0.107.3 (registry SHA-256 `f1abdecdc13e767e8f5f7f83f2c19e48a414d6a7eea2e2ffdbfe95222c56d6c2`).
Its optional managed-server capability is not selected; the existing admitted
qualification server owner remains in use.

Run the complete local catalog once at clean committed source, then retain its
explicit receipt for the existing publication adapter. Deliver main with annotated
`protocol-v0.2.7` and `platform-v0.34.8` tags, publish Protocol then Platform, and
independently verify each registry archive before proceeding. Hosted CI remains
asynchronous. Actual consumer migration and remaining advisory obligations remain
separate; see [management/ledger](qualification/management-ledger.md) and
[external signing](qualification/blob-suppliers.md).

Both packages are now published from clean source
`26834168a74cf76a4b8f93d4450c3da4f9e3f5db`. Main and both annotated tags
were pushed atomically. The complete local catalog passed; receipt:
`target/release-qualification/1794863276300-1287140/receipt.json`.
The current RustSec database was `02e2517f457a359fc6d3440ea4560c8ea188fee8`;
the release lock audit found no known vulnerabilities. Linux execution does not
establish macOS qualification or clear legacy consumer advisory obligations.

| Package | Independently downloaded archive SHA-256 |
| --- | --- |
| [Protocol 0.2.7](https://crates.io/crates/ic-platform-protocol/0.2.7) | `db4ea27c2705897b24b1c7c239db916abbb4c15eb97c1adcda896d0ca3891ff4` |
| [Platform 0.34.8](https://crates.io/crates/ic-platform/0.34.8) | `33bf34291d82ae3a1735c12aa20f1457c87e36bda3215a0a3e48c4c20efedbb1` |

Each archive passed all-feature native/Wasm Clippy, native tests and independently
fetched source provenance before its single upload. Registry readbacks matched
the sparse-index checksum, admitted local archive and clean tagged VCS identity.
Attempts under `target/publication/`: Protocol dry run `check.selection.ZYo8bV`,
upload `publish.selection.pR7uji`; Platform dry run `check.selection.SndGAJ`,
upload `publish.selection.bYoxP9`. Combined readbacks:
`target/deploy-0348/published.json`.

The first catalog attempt retained under
`target/release-qualification/1794863145331-1240725` refused the advanced sibling
Query HEAD. The successful attempt used `QUERY_SOURCE=target/deploy-query-source`
at the existing pinned revision with every recorded input hash verified, and
`BLOB_SOURCE=target/blob-types-source` at its clean pinned revision. Both are
disposable qualification-only copies; no sibling was modified. The existing
adapter lacks partial-stage resume, so a new complete receipt was executed.

Post-push review of the delivered APIs, feature/dependency wiring and directly
affected qualification callers found no new actionable issue. Hosted
[CI](https://github.com/dragginzgame/ic-platform/actions/runs/43957664273) and
[Types qualification](https://github.com/dragginzgame/ic-platform/actions/runs/43957664311)
were observed once as in progress; neither was awaited or reported as passing.

### Offline ingress construction release

Platform 0.34.9 adds bounded offline envelope construction for externally supplied
signatures. Qualification compares against published Platform 0.34.8 and tests the
local 0.34.9 candidate. Types 0.21.2, Protocol 0.2.7 and Runtime/macros/guard
0.23.14 product contents remain unchanged and are not republished. Registry review
confirmed Platform 0.34.8 as current and 0.34.9 absent before selection.

The existing complete local catalog and explicit receipt remain the admission
route. The pinned Query/Blob fixture copies are selected through QUERY_SOURCE and
BLOB_SOURCE, preserving recorded hashes and leaving siblings read-only. Deliver
main and annotated tag `platform-v0.34.9`, then use the supported publication
adapter and independent registry archive/source readback. Hosted CI is asynchronous.
Backup's actual migration/recovery acceptance remains separate from supplier
publication; see [the ingress contract](qualification/ingress-packets.md).

Platform 0.34.9 is now published from clean source
`def09efbb7a19aa8ded742af9eb851c379ef062d`. Main and annotated
`platform-v0.34.9` were pushed atomically. The complete local catalog passed
once at this source; receipt:
`target/release-qualification/1794866137708-2025997/receipt.json`.
The release lock audit found no known vulnerabilities using current RustSec
`02e2517f457a359fc6d3440ea4560c8ea188fee8`. Native execution is Linux evidence.

The independent crates.io archive SHA-256 is
`87c8d12d9b6294a3319e54cbe0ade3ac937a240ba85e3e762b4b56999055f35b`,
matching the sparse index, admitted local archive and exact tagged VCS source.
All-feature extracted-archive native/Wasm Clippy and native tests passed. Retained
dry run: `target/publication/check.selection.S09orl`; single upload:
`target/publication/publish.selection.opPmmH`; independent readback:
`target/registry-readback/ic-platform-0.34.9/verified.json`.

Post-push review of the shared serializer, public construction boundary and
qualification wiring found no new actionable issue. Hosted
[CI](https://github.com/dragginzgame/ic-platform/actions/runs/43965577962) and
[Types qualification](https://github.com/dragginzgame/ic-platform/actions/runs/43965577864)
were observed once in progress; neither was awaited or reported as passing.

### SNS/ICRC supplier and qualification refresh

Protocol 0.2.8 adds the opt-in bounded SNS neuron and independent ICRC display
metadata codecs for #21. It supports any explicitly selected deployment of the
supported contracts; Dragginz and Toko are consumer qualification examples.
Registry review found Protocol 0.2.7 current and 0.2.8 absent. Platform 0.34.9,
Types 0.21.2 and Runtime/macros/guard 0.23.14 product contents are unchanged.

Qualification now selects registry Platform 0.34.9 and Testkit 0.107.4, also in
materialized Auth/Blob fixtures. Testkit's archive checksum is
`8629db43fa7a3e3655184c6173a5ccdecf67a87d29f0c929228bec7f8a1c392b`;
its new optional CLI is outside this dependency refresh. Existing explicit
qualification-server ownership remains selected. Run the complete local catalog,
then publish Protocol alone using its clean source, annotated remote tag and
explicit receipt. Verify archive checksum and source independently after upload.
Hosted CI remains asynchronous; downstream Query/Backup adoption is separate.

Protocol 0.2.8 is published from clean source
`4e14822ca504b43e47942aeda4074ca2766da944`, with main and annotated
`protocol-v0.2.8` pushed atomically. The complete local catalog passed at that
source, including the refreshed qualification suppliers; receipt:
`target/release-qualification/1794867686137-2542022/receipt.json`.
The root-lock audit found no known vulnerabilities against current RustSec
`02e2517f457a359fc6d3440ea4560c8ea188fee8`.

Independent registry archive SHA-256:
`e6c994e205363960ac400252160967bfdec2e9574e5086232d0ccef88ffa5d77`.
It matches the sparse index, admitted archive and exact clean tagged source.
All-feature extracted-archive native/Wasm Clippy and native tests passed.
Retained dry run: `target/publication/check.selection.ZS4Z1A`; single upload:
`target/publication/publish.selection.2i7MzP`; independent readback:
`target/registry-readback/ic-platform-protocol-0.2.8/verified.json`.

Post-push review of the selected codec features, bounds, canonical Types and
qualification dependency wiring found no new actionable issue. Hosted
[CI](https://github.com/dragginzgame/ic-platform/actions/runs/43969961422) and
[Types qualification](https://github.com/dragginzgame/ic-platform/actions/runs/43969961475)
were observed in progress once; neither was awaited or claimed passing. Native
execution is Linux evidence, not new macOS qualification.

### Canic management supplier release

Select Platform 0.34.10 and Protocol 0.3.0 for #22/#23. Registry review confirmed
Platform 0.34.9 and Protocol 0.2.8 current and both candidates absent. Platform
adds certified controller/subnet observations. Protocol separates complete
management settings from unchanged CMC settings, requires status version and
adds ordinary creation/chunked installation. Its breaking Rust/decode changes
require a minor increment. See [migration and evidence](qualification/canic-management.md).
Types 0.21.2 and Runtime/macros/guard 0.23.14 are unchanged.

Use the complete local catalog, clean release source and annotated remote tags
`platform-v0.34.10` and `protocol-v0.3.0`. Publish Protocol then Platform through
the supported adapter, independently verifying each registry archive/source.
Keep CI asynchronous and downstream Canic adoption/recovery acceptance separate.

Platform 0.34.10 and Protocol 0.3.0 are now published from clean source
`efdc02936dde0319ef32825a499fa28db20cb1ff`. Main and both annotated tags were
pushed atomically. The complete local catalog passed at that source; receipt:
`target/release-qualification/1794869942834-3185288/receipt.json`.
The root-lock audit found no known vulnerabilities against current RustSec
`02e2517f457a359fc6d3440ea4560c8ea188fee8`.

| Package | Independent registry archive SHA-256 | Retained dry run / single upload under target/publication |
| --- | --- | --- |
| ic-platform-protocol 0.3.0 | `86ff8ba66bf3212d37cc5d5120f4cae5f1e968cb5c98c9d92bdfa980d53cc628` | `check.selection.cBgnRZ` / `publish.selection.kLr7Hl` |
| ic-platform 0.34.10 | `7798e7684a2e857355408f2c4252d1187589380609b5f2ef259482e6e1a34571` | `check.selection.6B0mi5` / `publish.selection.b6XrYe` |

Both archives match the sparse index, admitted local archives and exact tagged
VCS source. Extracted-archive all-feature native/Wasm Clippy and native tests
passed. Readback records are under `target/registry-readback/`, in each named
package/version directory; combined delivery evidence is
`target/deploy-canic-supplier/published.json`. Uploads completed on 16 November
UTC (17 November in Europe/Monaco).

Post-push review of the certified observation boundary, controller byte parsing,
shared management schema/writer and retained fixtures found no new actionable
issue. Hosted [CI](https://github.com/dragginzgame/ic-platform/actions/runs/43975911701)
was observed in progress and [Types qualification](https://github.com/dragginzgame/ic-platform/actions/runs/43975911516)
queued once; neither was awaited or claimed passing. Native execution remains
Linux evidence; Canic adoption, its independent root-subnet admission and its
installed recovery proof remain separate.

### Anonymous transport, Blob codecs and qualification refresh

Select Platform 0.34.13 and Protocol 0.3.5 for supplier issues #25 and #24.
Qualification adopts registry Platform 0.34.12 and Testkit 0.108.0, including
materialized Auth/Blob fixtures. Candidate Platform remains local 0.34.13.
Testkit archive SHA-256: `6fa2e6157d27d15ba1bc93923adc3221e1c09f9f28ec2f8bdde09b04b528cf80`.
Defaults remain empty; this refresh does not enable Testkit's optional server
owner or CLI. Host Process 0.80.4 remains the preserved locked selection.

Registry review on 2026-11-17 confirms Platform 0.34.12, Protocol 0.3.4,
Types 0.21.2, Runtime 0.23.16, Host Process 0.80.4 and Toko Tooling 0.44.11.
Types and Runtime product contents remain unchanged and are not republished.
The existing complete local catalog, exact-source receipt, package admission
and independent registry readback remain mandatory. Use the recorded pinned
Query/Blob fixture sources, leaving siblings read-only. ICP CLI 1.7.0 is
explicitly selected for the new installed anonymous journey. Hosted CI stays
asynchronous. Downstream adoption remains separate; see
[supplier scope and qualification](qualification/anonymous-and-blob-codecs.md).

Wire 0.24.3 is newer than the pinned Auth fixture selection 0.24.2. That
optional supplier refresh is deferred to the next Wire consumer-maintenance
boundary; this request selects Platform/Testkit, and the retained Wire cohort
still requires its installed integration checks in the complete release catalog.

Platform 0.34.13 and Protocol 0.3.5 are published from clean source
`379789a1b9db1e9348a5673ed847896e5011f81c`, with main and annotated tags
`platform-v0.34.13` / `protocol-v0.3.5` pushed atomically. The complete local
catalog passed with Testkit 0.108.0 and the refreshed qualification cohort:
`target/release-qualification/1794913066731-2706000/receipt.json`.
The first attempt retained at `1794912773738-2643991` caught fixture-only native
dependencies enabled in unrelated profiles. They are now optional under
`native-signed`; the failed profile and anonymous fixture passed before the
fresh complete catalog. The adapter has no partial-stage receipt recovery.

| Package | Verified registry archive SHA-256 | Dry run / single upload under target/publication |
| --- | --- | --- |
| Protocol 0.3.5 | `a2ae9adc784809f210d491f301a9b4549bf619dbbeac835dc7c8d49d1eb152b0` | `check.selection.0vZTtw` / `publish.selection.mJMwHS` |
| Platform 0.34.13 | `d890bfa81018e07fe2fb9f2621ee89c181bd061a2e98f4f979c599501f239dc1` | `check.selection.pitIw9` / `publish.selection.goTgUu` |

Both registry archives match the admitted packages, sparse-index checksums and
exact clean tagged VCS source. Extracted-archive all-feature native/Wasm Clippy
and native tests passed. Combined readbacks are retained at
`target/deploy-anonymous-blob/published.json`. The catalog's cached audit found
no known vulnerabilities; an independent fresh RustSec audit also found none,
using 1,527 advisories at `233155b4025b854c68a4b199c0e32d7fd53291a2`
(`target/deploy-anonymous-blob/current-audit.json`). Native execution is Linux
evidence, not new macOS qualification.

Post-push review of anonymous admission, original-request binding, bounded Blob
projections and qualification feature/dependency wiring found no further
actionable issue. Hosted [CI](https://github.com/dragginzgame/ic-platform/actions/runs/44070190504)
and [Types qualification](https://github.com/dragginzgame/ic-platform/actions/runs/44070190437)
were observed once in progress; neither was awaited or claimed passing.

### Release evidence maintenance

This maintenance introduced the collector using Toko Tooling 0.44.11's isolated RustSec preparation helper and
audits both lockfiles before the product catalog. Publication admission binds
the revision sidecar, preparation log, report bytes and lock hashes, and refuses
observations older than 24 hours. This replaces reliance on an ambient cached
audit; it does not change the historical release evidence above.

Focused maintenance checks passed on Linux: 18 receipt/tool-wiring tests,
workflow lint, formatting, signed/anonymous installed transport and native/Wasm
Blob codecs using this checkout's admitted ICP CLI 1.7.0. Both fresh lockfile
audits found no known vulnerabilities at RustSec
`233155b4025b854c68a4b199c0e32d7fd53291a2`; evidence is retained in
`target/maintenance-audit/current-O8Jsu9/audit-receipt.json`.
These checks do not establish a new full release catalog or hosted macOS result.

The initial receipt implementation incorrectly expected cargo-audit's no-fetch
JSON to contain a Git revision. The corrected implementation uses the verified
preparation sidecar and has regression coverage. The upstream documentation gap
is tracked in [Toko Tooling #388](https://github.com/dragginzgame/toko-tooling/issues/388).
The missing local ICP setup and routine CI coverage were Platform integration
omissions. Product crate contents and versions are unchanged by this maintenance.
