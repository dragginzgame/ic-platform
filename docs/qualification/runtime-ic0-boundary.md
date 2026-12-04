# Approved Runtime IC0 boundary

The maintainer approved this IC-specific import and wrapper boundary on
2026-11-15. Runtime uses it for cost observation, one-way submission and
experimental awaited calls. ABI fixtures check the imports, and installed
PocketIC fixtures exercise the callback and rollback contracts.

## Approved policy

- The workspace denies `unsafe_code` and `unsafe_op_in_unsafe_fn`. Types,
  Protocol and the existing non-export qualification crates retain crate-root
  `forbid(unsafe_code)`.
- Necessary Wasm import declarations and wrappers in Runtime's private
  `call/ic0` module use justified, item-scoped
  `#[expect(unsafe_code, reason = ...)]`. The approval covers those foreign
  declarations and calls. It excludes crate-wide allowances, transmute,
  unchecked UTF-8 and raw allocation ownership conversion.
- The separately approved export-attribute boundary is recorded in
  [AGENTS.md](../../AGENTS.md) and the [entrypoint guide](runtime-exports.md).
  Qualification and publication follow their own release gates.

## Callback identity and memory custody

Use a safe registry of owned completion registrations, indexed by a monotonically
issued nonzero u32 handle. Pass that integer as the callback environment, never a
Rust pointer. Do not reuse handles during the instance lifetime; exhaustion
refuses before submission. This makes stale handles unable to address a later
registration, without raw Arc/Rc reconstruction. The registry owns exactly one
physical-call obligation; the future separately owns local interest.

Reserve/register before perform. A synchronous refusal removes and releases the
registration outside internal borrows. Successful perform retains it through
the enclosing execution's commit. Reply/reject removes the entry, captures exact
response and refund, then releases borrows before completion/wake. A callback
trap rolls back this removal, allowing cleanup to find the original registration.
Cleanup removes it and delegates local task termination to the single executor;
it does not fabricate a remote rejection. A cleanup trap cannot claim successful
termination or a released physical-call obligation.

The backend must qualify that rollback premise in installed canisters. Native
unwinding tests cannot substitute for it. Duplicate/stale handles must fail closed
without waking or terminating another task. Registrations never retain borrowed
request pointers; request bytes only cross imports that synchronously copy them.

## Narrow unsafe obligations

Each wrapper checks target width, lengths, valid source/destination memory and
the IC execution context required by its import. Output memory is fully
initialized before use; no uninitialized vector-length manipulation is needed.
Callback function-table indices must refer to the exact required Wasm signature.
Refusal and cleanup must not invoke arbitrary destructors under registry borrows.
No public callback handle, registration constructor or arbitrary backend injection
is exposed to applications.

## Qualification

The ABI fixtures check first-poll submission, exact reply and rejection
observations (including unknown codes), callback-time refund capture before
wake, and Wasm imports and graph identity. Production-state tests check
waker and destructor reentrancy. [Awaited ABI fixture](runtime-awaited.md) ·
[Production custody tests](runtime-call.md#production-custody-qualification)

`make qualify-runtime-installed` checks installed one-way and awaited calls,
including dropped interest, bounded-wait uncertainty, submission refusal,
callback and cleanup traps, and later valid calls through the same executor.
Successful cleanup can reclaim entries and tasks. A cleanup trap can leave
them live until a stopped upgrade. [Installed Runtime evidence](runtime-installed.md#awaited-callback-rollback-and-cleanup) ·
[Cleanup limits](runtime-installed.md#remaining-gates)

## Implemented cost import

`call-ic0` implies `call`, but defaults stay empty. On wasm32 it adds
`Call::required_cycles`, which reads `ic0.cost_call` and checked-adds the requested
attachment. Overflow returns `CostOverflow` rather than a saturated value that
could pass later balance admission incorrectly. This method does not reserve or
submit anything. Native builds expose no fake implementation of the observation.
The system still owns execution-context restrictions and valid request limits.

The foreign declaration and individual IC wrappers carry unsafe expectations.
The wrapper passes byte lengths as u64 and a wasm32 pointer to sixteen initialized
bytes. The synchronous result is interpreted as little-endian u128.

`make qualify-runtime-ic0` runs strict Wasm Clippy/Rustdoc and builds an independent
consumer artifact. The original cost-only Node host required just `ic0.cost_call`,
checks Unicode/NUL method byte length and argument length, verifies the output
buffer is initialized/in-bounds, and writes independent 128-bit values. Five cases
cover zero, a high-word value, maximum and two overflowing attachment sums.

The ABI harness passed locally on Rust 1.100.0 and Node 24.21.0, artifact SHA-256
`5966eabd9c87f4696cbe79129c17392f62e883e2de6b662400d0c87da81d95ae`.
Selected graph admission also passed. This verifies the Wasm import boundary
against a deterministic host; it does not prove live replica costs or installed
IC execution-context handling. The source contract is the
[IC system API cost section](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#cycle-cost-calculation),
reviewed for that run on 2026-11-15.

## Consuming one-way submission

`Call::notify(self)` is available on wasm32 with `call-ic0`. It first checks
cost-plus-attachment overflow and liquid balance, then assembles the exact target,
method, arguments and attachment and invokes `call_perform` once. Insufficient
balance preserves both observed amounts; synchronous refusal preserves the full
nonzero u32 result. These are submission errors, not remote rejections. A private
`Submitted` receipt proves only local queue admission, conditional on the current
execution committing without a later trap.

One-way calls follow the published upstream
[ic0 1.2.0 convention](https://github.com/dfinity/cdk-rs/blob/624606f7fd1ecd6668e9608594946486aec29167/ic0/src/lib.rs):
both function indices and environments are u32::MAX. No Rust callback function,
callback state, cleanup registration, future or executor is installed. This is
not a claim that the replica never processes a response. Wait selection is not
forwarded; notify has no response-wait policy. The wrapper was independently
written after reviewing this upstream ABI convention; no upstream dependency,
implementation module or test corpus is copied. Unsafe code stays in `call/ic0`.

The expanded host admits exactly six IC0 imports and validates all 28 import
invocations in order. In addition to the original cost cases, it covers exact
balance with a high-word cycle attachment, zero cost/empty payload, insufficient
balance, overflow, known refusal and an unknown raw refusal. Early failures must
not reach `call_new`; both failures after perform must not retry. No wait or
cleanup import is admitted. Public receipt/error matching executes in the
independent consumer. Its final artifact SHA-256 is
`5c9b43337cbfe2071d198e33e12dd28260982f3bc4b04c70ab06ee39da263fdf`.
Strict Wasm Clippy/Rustdoc, the ABI execution and singleton graph checks pass
for the recorded Rust 1.100.0 and Node 24.21.0 run. The installed suite separately
checks replica behavior. [Installed Runtime evidence](runtime-installed.md)
