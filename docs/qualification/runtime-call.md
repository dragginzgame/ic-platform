# Runtime call preparation and completion

The opt-in `call` feature uses the workspace Types identity for `Principal`.
`Call` preserves the exact method name, argument bytes, wait selection and
cycle attachment. Method and argument storage can be borrowed or owned
independently. Preparing or dropping a request makes no system calls.

On Wasm, `call-ic0` adds consuming one-way submission and experimental awaited
calls. An awaited request first attempts submission when polled.
`make qualify-runtime-call` checks preparation, ownership and completion types
with native tests, Clippy, Rustdoc, Wasm compilation and dependency graph checks.

## Production custody qualification

Runtime replaces and drops wakers, publishes completion and retires state with
user waker code outside the mutex. Native tests exercise the production state
functions and check reentrancy from wake and drop.

`make qualify-runtime-awaited` checks first-poll submission, refusal, repeated
polls, callback ownership after request storage is dropped, exact response and
refund capture, terminal repoll refusal and retirement after local abandonment.
[Awaited ABI fixture](runtime-awaited.md)

`make qualify-runtime-installed` covers real replica-simulator callbacks,
including resumed-handler traps, successful and failed cleanup, and bounded-wait
uncertainty with committed remote effects. A cleanup trap can retain callback
entries and tasks until a stopped upgrade. [Installed Runtime evidence](runtime-installed.md) ·
[Approved IC0 boundary](runtime-ic0-boundary.md)

## Completion observation contract

`Completion` retains exact reply bytes or rejection text. Known rejection
codes keep their protocol values and unknown nonzero codes retain their raw
`u32` values. Code 6 is `OutcomeUnknown`. An uncertain outcome supplies no
basis for a retry. Public constructors create observations as data. The real
transport captures the refund as `Option<u128>` in the response callback before
waking the task. Missing, zero and nonzero refunds are distinct, and the
observation alone cannot establish final settlement.

## Independent local-cohort consumer

`make qualify-runtime-consumer` runs the public Runtime/Types consumer natively
and in standalone Wasm. It checks that `Account::owner`, `Call::target()` and
a directly imported `Principal` share one Rust type. The fixture also checks
request ownership and exact completion observations. `make check-runtime-consumer-graph`
requires one Types and one Runtime identity with the `runtime-call` feature.
