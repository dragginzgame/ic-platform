# Manual update admission

`entrypoints::update_manual` uses the single Runtime executor for a manually
declared update export. The caller supplies its codec and the handler owns
its reply. The adapter performs context and capacity preflight, runs the
guard, captures bounded arguments, and decodes them. Final admission rechecks
executor state after guard and decoder code runs. Only an admitted task
constructs and polls the handler. Input and handler state must survive
callback suspension.

`UpdateError::Entry` preserves executor refusal. `UpdateError::Admission`
preserves the guard, size or decoder error. Nested and non-replicated entry
refuse before any guard or argument read. A caller that declares a raw export
must bind the adapter to an update export, since the replicated-execution flag
alone cannot distinguish an update from a replicated query. The
[`update` macro](runtime-exports.md) binds the export for generated handlers.

## Explicit manual replies

`system::reply(bytes)` claims the live task's ordinary reply authority,
releases the executor borrow, and sends the exact bytes. Empty bytes skip
append and still issue the reply. `ReplyError::AlreadyReplied` refuses a second
reply and `ReplyError::NoActiveTask` refuses outside the live task, including
cleanup. Keep one reply owner per export when composing with raw system calls.

A completed task can omit its reply. In the installed missing-reply case,
ingress reported `CanisterDidNotReply`, the task reported `Completed`, handler
ownership was released, and the remote effect committed.
[Installed missing-reply case](runtime-installed.md#manual-reply-omission-0237)

## Qualification

- `make qualify-runtime-ic0` checks manual admission and ordering on standalone Wasm.
- `make qualify-runtime-awaited` checks retained decoded input and reply ownership across callback suspension.
- `make qualify-runtime-exports` checks generated declarations, export signatures and handler admission.
- `make qualify-runtime-installed` checks real replica-simulator callbacks, traps and rollback. [Installed Runtime suite](runtime-installed.md)

## Compiler-enforced input contracts

`make qualify-runtime-input-ui` checks that owned decoded input and a static
handler compile through a renamed Runtime dependency. Invalid decoder
arguments, a decoded value borrowing entry-local storage, and a handler
borrowing entry-local state must fail with the expected diagnostics.
