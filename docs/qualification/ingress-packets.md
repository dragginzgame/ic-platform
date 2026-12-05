# Original ingress packet boundary

Platform 0.34.6's native-only `ingress-packets` capability supplies strict packet
admission for [Backup #12](https://github.com/dragginzgame/ic-platform/issues/12).
It does not create an Agent, HTTP client, signer, clock, retry loop or submission
path. A decoded packet carries both owned fields and a borrowed view of the exact
original bytes, including a self-describing tag when present.

Call and read-state content are distinct. Canonical local Types owns all public
principal fields. Only CBOR byte strings are accepted for opaque fields and path
labels; strings or integer arrays are not byte-string substitutes. Public decode
functions require maps, reject duplicate/unknown fields and trailing data, and
retain the parser's recursion ceiling. Optional key, signature, nonce, sender-info,
delegation, target and permission presence is explicit: present-empty differs
from absent, and explicit null is refused. Delegation ordering is retained.

The caller supplies an inclusive complete-message byte limit, checked before
parsing. Backup's profile selects 2 MiB. This is not a logical-allocation, process
heap or traversal-work budget. No zero-copy claim is made for decoded fields.
Serde's own sequence allocation behavior remains relevant within admitted input.

Request IDs and domain-separated signable bytes call the original
`ic-transport-types` 0.49.3 implementation. Provenance and its Apache-2.0 license
are retained under the existing [native reuse boundary](query-hard-cut.md), with
exact source/checksum in Cargo.lock. No request-ID hash or cryptographic body was
copied or reimplemented. Serde serialization of selected fields is independently
compared with upstream call/read-state content, including sender-info, nonce and
nested label bytes. The feature selects no Agent, reqwest, executor or signing
implementation. Its upstream transport-types dependency retains its native
transitive schema dependencies; these do not cross public identity boundaries.

Synchronous responses distinguish accepted/pending, unreplicated rejection and
opaque replied certificate bytes. Read-state responses likewise preserve opaque
certificate bytes. Rejection codes remain raw numbers for caller policy.
Decoding produces no authenticated evidence. Backup must bind the original
request ID, sender, target, method, arguments and expiry; apply direct-key and
path policy; and authenticate certificates using the original trusted root,
target and explicit time window. A pending response authorizes no resubmission.

`make qualify-ingress-packets` checks strict Clippy/docs, upstream-produced
requests and outcomes, exact request IDs/signable bytes, original-byte retention,
empty/absent distinctions, truncation, duplicate/unknown fields, wrong byte kinds,
oversized input and nested-map refusals. The capability is native-only and is not
a standalone Wasm selection. The combined all-feature Wasm check retains the
existing portable certificate/crypto surface; it does not execute ingress packets.

Actual Backup source adaptation, interruption/offline recovery replay and registry
qualification remain open. The associated snapshot/status codec gap (#11) also
remains independent. Supplier packet tests do not qualify Backup's spending,
authentication, recovery or exact-once policy, and do not close #12.

## Bounded offline construction — 0.34.9

The additive native-only `encode_envelope(&Envelope, maximum_bytes)` API supplies
Backup's externally signed Call and ReadState construction requirement. It emits
one complete CBOR envelope without a self-describing tag. The returned bytes are
new evidence for the caller to retain before dispatch; never re-encode a retained
request in place. Construction does not authenticate signatures, bind a sender,
validate expiry/paths or authorize a submission. Invalid signatures and explicit
empty delegation lists remain constructible for consumer rejection fixtures.

A shared private serializer counts the complete output under the inclusive byte
ceiling before reserving storage, then writes to a fixed-size slice. Native
Ed25519 signing and signed queries use the same implementation. Public errors
separate byte refusal, allocation and serialization failure. This is an output
bound, not a claim about total process memory or an independent traversal quota.
No generic serializer is made public and no new supplier is selected.

Eight ingress tests, five signing tests and three HTTP/fresh-process recovery
cases pass, alongside Clippy, Rustdoc, the native dependency boundary and combined
Wasm compilation. Independent upstream envelopes cover Call/one-path ReadState,
absent/empty/nonempty delegation, invalid signatures, request IDs/signable bytes,
nonce and sender-info presence. A full 2 MiB encoded envelope passes at its exact
ceiling and refuses one byte below. Logs: `target/encoder-qualification.log`,
`target/encoder-signing-regression.log`, `target/encoder-external-regression.log`.
Platform 0.34.9 is published; see [delivery evidence](https://github.com/dragginzgame/ic-platform/blob/2765be25c8063ceda761e210fadeb9e6fcc97bfe/docs/releases.md#offline-ingress-construction-release). Actual Backup call/lookup, interrupted
allocation and offline spending-preservation acceptance remain required by #12.

## Offline replicated-call replies

Enable the Platform `replicated-call-reply` feature and call
`replicated_call::verify_reply` with two browser-carried byte strings, the
original CBOR call content and the IC certificate. The installer or receiver
supplies the prepared root key, the authenticated account sender, the Directory
principal, method name and complete argument bytes. That Directory principal
also selects the required delegated authority. Set both certificate time windows
and all input and traversal limits from receiver policy. An accepted result is
the reply leaf under the recomputed request ID. Toko decodes the result and
checks the selected Hub before registration.

The decoder shares strict ingress content admission with native. The request ID
covers the call kind, sender, canister, method, argument, ingress expiry and any
present nonce. Unknown fields, sender-info assertions, management-canister
routing and anonymous account bindings refuse. Browser session delegations live
in the original envelope. Only public call content and certificate bytes cross
into the verifier. The IC authenticates ingress before certifying execution.
Certificate freshness concerns the certified observation time. Applications
own any additional restriction on the age or reuse of the original operation.

Platform calls the upstream representation-independent hash implementation for a
map of the admitted fields. Version 4.0.1 is locked in both workspaces. The
existing native transport supplies an independent request-ID comparison. Both
verification paths authenticate certificates and interpret the same status tree.
The Wasm product graph excludes Candid, HTTP, Agent and Runtime.
[Request-hashing supplier](https://docs.rs/ic-representation-independent-hash/4.0.1/ic_representation_independent_hash/)

### Installed evidence

`make qualify-native-signed` installs an echo Directory and a verifier on
different PocketIC subnets. The verifier takes its trusted root and Directory at
installation, its account from the IC caller, and its freshness reference from
IC time. The application-subnet case submits the original call with a
canister-scoped Ed25519 session-key delegation. The native observer obtains a
replica-issued certificate for that request. The compiled verifier's eight IC
imports are checked and include no outbound-call or transport operation.

| Directory proof | Call content | Certificate | Verifier instructions |
| --- | ---: | ---: | ---: |
| Direct root | 132 bytes | 295 bytes | 197,586,663 |
| Delegated application subnet | 132 bytes | 1,145 bytes | 415,425,089 |

Both observed calls passed the fixture's one-billion-instruction ceiling. The
counter spans the offline verification itself. These measurements apply to the
two observed proofs on PocketIC 16.1.0. The installed fixture refused content
above 4,096 bytes and certificates above 16,384 bytes. Both ceilings are checked
before decoding either input. Certificate verification also caps combined tree
nodes, depth, delegation bytes and canister range count.

Native refusal tests cover wrong sender, target, method, arguments, nonce and
request ID, wrong root and delegated authority, stale time, missing or pruned
status/reply paths, received, processing, done, rejected and unrecognized status.
A bounded receiver gets reply bytes only from a revealed `replied` leaf for its
original call. [Platform #61 — Offline replicated-call verification on Wasm](https://github.com/dragginzgame/ic-platform/issues/61)
