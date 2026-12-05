# Storage synchronous system boundary — issue #6

The Runtime feature `system-raw` exposes `ic_platform_runtime::raw` on
`wasm32`. This is a dependency-free synchronous surface for caller-owned IC
exports. It selects neither Types, the Runtime singleton guard, macros, nor the
executor. Default features stay empty. Combining it with other Runtime features
adds their independently declared dependencies; raw operations never initialize
an executor or callback registry.

## Using the raw API

Enable `system-raw` with default features disabled on the Runtime dependency
selected by your workspace. See the [published crates](../../README.md#choose-a-published-crate)
for the coordinated Runtime version.

Build canisters for `wasm32-unknown-unknown`. Replace `use ic_platform_runtime::ic0`
with `use ic_platform_runtime::raw as ic0`. Existing synchronous argument/caller
size and copy, controller checks, append/reply and byte-trap calls keep their
signatures. Replace `ic0::performance_counter(0)` with
`ic0::instruction_counter()`. The API intentionally selects only counter zero.

For example, in a caller-owned update export:

```rust,ignore
use ic_platform_runtime::raw as ic0;

fn respond() {
    let size = ic0::msg_caller_size();
    assert!(size <= 29);
    let mut caller = [0; 29];
    ic0::msg_caller_copy(&mut caller[..size], 0);
    if ic0::is_controller(&caller[..size]) != 1 {
        ic0::trap(b"controller required");
    }
    let mut input = [0; 8];
    assert_eq!(ic0::msg_arg_data_size(), input.len());
    ic0::msg_arg_data_copy(&mut input, 0);
    ic0::msg_reply_data_append(&input);
    ic0::msg_reply();
}
```

Raw reply calls do not participate in executor reply ownership. Choose one reply
owner per call; do not mix them with automatic endpoints or managed replies.
The consumer owns authorization, buffers, offsets, exports and upgrade hooks.
No codecs, futures, persistent state, allocation or callbacks are introduced.

## Context and memory contract

The [IC system API specification](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/)
is the authority for valid execution contexts. Copies write only the supplied
initialized mutable slice; pointers are not retained. Wasm32 offsets and lengths
are forwarded without narrowing. The IC checks source bounds, including
zero-length copies, and traps rather than returning truncated or partial data.
Caller bytes must form a valid Principal for `is_controller`; membership is
queried anew on each invocation. No Rust Principal type crosses this API.

Arguments are available only in argument-bearing contexts, excluding pre-upgrade;
caller observations are available in caller-bearing contexts, including the
qualified init/pre/post-upgrade hooks. Replies require a reply-capable context
and no previous reply/rejection. Empty replies need no append. A trap after
appending or completing a reply still rolls back the current message's reply
and state. Earlier committed messages and external effects are not rolled back.
Diagnostic bytes are forwarded unchanged. Performance counter zero reports IC
instructions for the current execution, not time or a stable cross-version cost.

Imports and scoped unsafe expectations remain in the approved `call/ic0`
boundary. The public functions themselves expose safe slices/scalars. Existing
executor system APIs keep their task-authority semantics unchanged.

## Qualifying the selected source

Run `make install-runtime-server` to prepare PocketIC. Use
`make qualify-runtime-raw` for installed behavior of this checkout and
`make qualify-storage-runtime` for compilation of the pinned Storage callers.
Set `STORAGE_SOURCE` if the Storage checkout is outside the
[default location](../releases.md#release-qualification-prerequisites).

`make qualify-runtime-raw` runs Wasm Clippy/docs, the caller-owned export fixture,
the [independent ABI harness](../../qualification/runtime-raw.mjs) and installed
PocketIC checks. The harness checks the fixture’s complete IC import list and verifies nonzero offsets, empty
copies/appends/replies, unsigned maximum offsets, caller lengths 0/1/29,
unchanged diagnostic bytes and fixed counter selector zero. Installed cases prove:

- Exact concatenated reply bytes and an empty reply without a task.
- Argument/caller out-of-range refusal, including empty copies with invalid offsets.
- Duplicate replies and appends after completion refuse.
- A deliberate byte trap after mutation and completed reply leaves the prior value.
- Query/update caller bytes, controller membership and advancing instruction counts.
- Live controller replacement revokes the previous caller and admits the new one.
- Init/pre/post-upgrade observations under stop → Stopped → upgrade → start.

Production graph checks admit only Runtime; the raw Wasm fixture adds only itself.
All-features Runtime Wasm Clippy separately checks feature composition.

`make qualify-storage-runtime` archives unchanged Storage 0.80.7 from
[`a3ed789`](https://github.com/dragginzgame/ic-storage/tree/a3ed78906b4bc290965244c5b0e88ce8a41e73bc).
It selects candidate Runtime through Cargo and records the source and both
lockfile hashes. The product and qualification Wasm graphs each contain one
Runtime source. Wasm Clippy covers the product stable-memory adapter, the
qualification canister and all its examples. A default-feature check also
compiles the canister and examples.

The qualification canister now supplies the startup/export, caller and reply
boundary. The product adapter covers stable-memory access, and the engine matrix,
read-path and lookahead examples cover benchmark callers and the instruction
counter. These are compile checks. Platform's own installed raw Runtime cases
retain the separate IC context and rollback proof.
[Platform #52 — Retire the pinned Storage runtime source migration](https://github.com/dragginzgame/ic-platform/issues/52)

## Historical registry evidence

The [16 November 2026 publication record](2026-11-16-runtime-protocol-publication.md)
binds Runtime 0.23.11, its macros and guard, and Protocol 0.2.3 to the tagged
source. It retains the archive checksums and publication attempt paths for recovery.
