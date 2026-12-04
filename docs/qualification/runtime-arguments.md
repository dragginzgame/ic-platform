# Runtime raw argument admission

`system::read_args(maximum)` is available on Wasm with `call-ic0`. It reads
the current message's argument size and compares it with an inclusive byte
limit. Oversize input returns `ArgumentTooLarge { actual, maximum }` before
allocation or copying. Empty input needs no copy. Admitted bytes are copied
exactly into initialized storage. The bound covers the raw buffer. Allocation
failure and invalid IC execution contexts can trap.

## Guard and decoder ordering

`entrypoints::prepare(maximum, guard, decode)` runs the guard before Runtime
reads argument size or copies bytes. Bounded capture and the caller's decoder
follow. Each stage runs at most once and retains its error under
`AdmissionError::Guard`, `Arguments` or `Decode`.

Capture owned decoded input before entering a task that may suspend. The
decoded value cannot borrow the temporary buffer, and a reply callback observes
reply arguments rather than the original message. Checks that depend on decoded
fields belong after decoding. [IC argument contract](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#method-arguments)

## Qualification

`make qualify-runtime-ic0` runs the argument fixture on a standalone Wasm host.
The fixture checks the exact size and copy import ordering, initialized
destinations, and boundary and refusal cases. Guard refusal skips the size
query, and oversize refusal skips the copy.

`make qualify-runtime-exports` checks the same ordering through generated query
and update exports. `make qualify-runtime-installed` supplies replica context
and rollback evidence. [Generated entrypoints](runtime-exports.md) ·
[Installed Runtime](runtime-installed.md)
