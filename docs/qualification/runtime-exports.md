# Generated IC entrypoints

Enable Runtime's opt-in `entrypoint-macros` feature. The attributes generate
Wasm export wrappers with a fixed no-argument, no-result C ABI. The caller
supplies the runtime path and any application guard, codecs and error policy.
Named query and update exports require a nonempty name without NUL. Runtime
paths may refer to renamed dependencies. Conditional `cfg` attributes gate
both the handler and its wrapper.

| Attribute | Handler and reply contract |
| --- | --- |
| `update` with `manual_reply` | Safe async handler takes one decoded input and returns unit. The handler owns the reply. |
| `update` with `encode` | Safe synchronous or async handler takes one decoded input. The encoder turns its output into reply bytes. |
| `query` | Safe synchronous handler takes one decoded input. An explicit encoder produces reply bytes. Queries create no executor task or callback. |
| `inspect_message` | Safe synchronous handler receives bounded ingress metadata and returns an explicit acceptance decision. |
| `init`, `pre_upgrade`, `post_upgrade` | Safe synchronous handlers return unit and have no reply authority. The decoder receives empty bytes for `pre_upgrade`, which does not observe arguments. |

For query, update and lifecycle declarations, the explicit error handler
returns `!`. See the [macro API](../../crates/ic-platform-macros/src/lib.rs) for
the options and signatures of each kind.

## Current checks

`make qualify-runtime-exports` runs the macro tests, builds the dedicated
Wasm fixture, runs its exports, and checks accepted and rejected declarations.
The Node fixture checks seven exported functions across 24 cases, including
queries, synchronous and async updates, and ingress inspection. The UI driver
also checks lifecycle declaration refusals. Installed lifecycle, suspension,
and rollback have separate evidence.
[Wasm fixture runner](../../qualification/runtime-exports.mjs) ·
[UI driver](../../qualification/runtime-ui.mjs) ·
[Auth lifecycle fixture](runtime-auth.md) ·
[Installed Runtime suite](runtime-installed.md)

## Wasm cost of additional exports

The private `entrypoint-size` example isolates generated queries, synchronous
updates, and ready async updates in separate builds. Every method uses the
same guard, one-byte decoder, encoder, error callback, and request limit. The
handler adds a method-specific constant to the admitted byte. A separate
control uses the same constant for all 16 handlers. The runner instantiates
each optimized module in Node and verifies each export's reply and the guard,
size, copy, and reply order. [Platform #57 — Investigate generated entrypoint duplication](https://github.com/dragginzgame/ic-platform/issues/57)

Linux x86-64 measurements used Rust 1.100.0, Wasm32, release `z`, fat LTO,
one codegen unit, panic abort, and stripping. Binaryen 133 applied one
`-Oz --enable-bulk-memory-opt` pass to every Rust artifact. The zero-export
module was 25 bytes with no code section. Code bytes below measure the
section 10 payload, including its function-count encoding.

| Exports | Query module bytes | Query code bytes | Sync update module bytes | Sync update code bytes | Async update module bytes | Async update code bytes |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 12,624 | 11,509 | 24,769 | 21,213 | 24,916 | 21,299 |
| 2 | 12,916 | 11,769 | 25,065 | 21,456 | 25,276 | 21,607 |
| 4 | 12,992 | 11,790 | 25,211 | 21,509 | 25,422 | 21,660 |
| 8 | 13,129 | 11,818 | 25,480 | 21,593 | 25,691 | 21,744 |
| 16 | 13,401 | 11,874 | 26,016 | 21,761 | 26,227 | 21,912 |
| **1 → 16 delta** | **+777** | **+365** | **+1,247** | **+548** | **+1,311** | **+613** |
| **8 → 16, per added export** | **+34** | **+7** | **+67** | **+21** | **+67** | **+21** |

Before Binaryen, the 1 → 16 code-section deltas were +2,710, +4,417, and
+5,706 bytes for query, sync update, and async update respectively.

In the stripped 16-export output, query exports 1–15 each pass a constant to
one shared body. The zero-add query keeps a specialized path with the same
admission and reply callees. In both update modes every export forwards to
the same mode-specific body, which shares admission and executor setup.
Distinct task/future entries remain in the function table. The named
diagnostic builds confirm one `prepare` and one `finish_update` body per
update mode. These diagnostic builds use a name section and have different
optimizer output, so the table uses the stripped builds exclusively.

The 16 identical handlers measured 13,134 / 11,628 bytes for query,
25,723 / 21,502 for sync update, and 25,870 / 21,588 for async update
(module / code section). The query aliases one function across all exports.
Both update modes retain their shared dispatch with separate export stubs.
The low marginal cost and shared linked bodies leave no compelling basis
for another Runtime dispatch layer in this fixture. The first export
brings in common code, so dividing its size by the number of methods would
obscure the incremental cost.

The async case completes on its first poll. These measurements cover a
homogeneous signature and shared callbacks. Toko's removed application
exports include their own handlers and codecs, so its aggregate reduction
cannot be assigned to Runtime from these measurements. Instruction cost and
performance of a new dispatch path would need separate evidence. The
[installed Runtime suite](runtime-installed.md) owns rollback and suspended
reply coverage.

From the repository root, reproduce the experiment with the admitted tools.

```sh
make install-ic-tools IC_TOOLS='icp wasm-opt'
node qualification/entrypoint-size.mjs
make install-ic-tools ic-tools-check
```

The last command restores the ordinary ICP tool selection. Each attempt
retains the raw and optimized modules, WAT for the 16-export cases, and a
`measurements.json` receipt with compiler, recipe and input/artifact hashes
under `target/entrypoint-size/`.

## Constant request bounds

Query and update attributes accept a compile-time `usize` expression for
`max_bytes`. A consumer can pass `max_bytes = <Method as Contract>::REQUEST.bytes`
and keep caller authorization in the pre-copy guard. Runtime checks the guard,
observes argument size once, then copies and decodes the admitted input.
A refused guard leaves the arguments untouched. An oversized request reaches
the error handler with the measured size and the declared limit before copying
or decoding.

`make qualify-runtime-exports` exercises an associated-constant bound on actual
Wasm query, synchronous update and asynchronous update exports. Each path checks
equality, one byte over and guard refusal. The compile-fail fixture refuses a
non-constant function call as the bound. [Platform #48](https://github.com/dragginzgame/ic-platform/issues/48)

## Original update export qualification — Runtime 0.23.3

The first generated update wrapper composed the qualified manual update
adapter. The published macro identity is `ic-platform-macros`. The official
crates.io sparse index checked on
2026-11-15 reports non-yanked 0.22.5 with checksum
`9de8495d8ca3ff74e9d458b89674cc7a916460fdd1b5c6764bcc03760cd8c65c`.
The replacement retains that name and joins the coordinated Runtime 0.23.3
group with an exact dependency. It reuses the already selected proc-macro2,
quote and syn suppliers. No old generator source or fixture was copied.

### Approved exception

The maintainer approved extending the existing IC0 exception to generated IC
export attributes. Rust requires `unsafe(export_name = "canister_update …")`
on these functions. The generator applies one justified item-scoped
`expect(unsafe_code)` to a fixed-signature wrapper. The macro implementation and
wrapper body contain no unsafe operations. Qualification uses workspace deny;
all pre-existing non-export targets now also have crate-root unsafe forbids.
The dedicated `runtime-exports` package and export UI fixtures admit only this
generated attribute boundary.

This restores an integration capability already present in the old macros; the
export attribute itself is not a new correctness improvement. Qualification is
for this replacement's adapter and ownership contract.

### Manual update example

This declaration uses the manual update mode from the original fixture.

```rust,ignore
#[candidate_runtime::update(
    runtime = candidate_runtime,
    name = "echo",
    guard = admit,
    decode = decode,
    max_bytes = 4,
    on_error = fail,
    manual_reply
)]
async fn echo(input: Vec<u8>) {
    candidate_runtime::system::reply(&input).unwrap();
}
```

For this manual update, `on_error` receives `UpdateError` and returns `!`. The
fixture traps on error. The wrapper exports `canister_update echo`, calls
`update_manual` and drops its observational task handle after admission. The
handler sends its own reply.

### Historical executable evidence

At Runtime 0.23.3, `make qualify-runtime-exports` ran six generator tests and
strict Clippy/Rustdoc, built the dedicated cdylib and invoked its exports. The
host required exactly two update functions, zero parameters/results, and only
context, argument and reply imports. Binary and empty echo replies passed.
Denied guard, oversized input, decoder failure and non-replicated entry trapped
at the expected stage in fresh instances. Disabled cfg/cfg_attr handlers with
deliberately unresolved symbols produced no exports.

An independent Cargo build driver compiled one positive control and five
negative declarations. Unsupported options and signatures, invalid decoder
types and returning failure handlers failed with expected diagnostics.
Duplicate update names failed during Wasm code generation.

The Wasm production graph contained exactly one local Runtime, guard, macros
package and Types identity. Guard conflict probes and input-lifetime compile
checks passed. Local validation with Rust 1.100.0, Linux and Node 24.21.0 also
passed 25 Runtime tests and the IC0, argument, manual-update and awaited
callback corpora.

Generated export artifact SHA-256:
`382f0354a134248b54910b87dc09469dcfb699417460da866ecf91ac05ab274c`.

The original generated handlers completed immediately. A separate fixture
exercised suspension and cleanup through the same manual adapter.
