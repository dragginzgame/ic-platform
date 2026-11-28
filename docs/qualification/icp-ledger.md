# Typed ICP ledger balance reads

Enable Runtime's `icp-ledger` feature to read one account balance in e8s.
The caller supplies a canonical Types `Account`, including its optional
subaccount, and a bounded wait in seconds.

```rust
use ic_platform_runtime::icp_ledger::{BalanceError, IcpLedger};
use ic_platform_types::Account;

async fn balance(account: &Account) -> Result<u64, BalanceError> {
    IcpLedger::nns().balance_e8s(account, 10).await
}
```

`IcpLedger::nns()` selects `ryjl3-tyaaa-aaaaa-aaaba-cai`.
`IcpLedger::new(ledger_principal)` selects a local or explicitly configured
ledger. Both issue one `icrc1_balance_of` call with zero attached cycles.
Runtime's adapter uses Protocol to encode the exact account and decode one
complete Candid Nat. It caps the encoded request at 256 bytes and gives the
decoder a 1,024-byte reply limit, with additional Candid header, type, work and
allocation limits. The checked conversion to `u64` admits zero and `u64::MAX`.

`BalanceError` distinguishes encoding, submission, rejection, uncertain
outcome, reply decoding and amount overflow. Rejection and uncertainty retain
the Runtime code and message. Toko owns account selection, FundsManage checks
before and after the await, and application error mapping.

`make qualify-icp-ledger` builds a private client Wasm with the public API and
installs it in PocketIC alongside protocol-compatible ledgers at the NNS ID and
an explicit application ID. The host decodes the captured requests with
upstream Candid and configures distinct balances for a default account and a
non-default subaccount on both targets. It checks exact e8s, zero, `u64::MAX`,
rejection code and message, malformed reply, reply budget, and overflow. The
client Wasm graph admits one local Types, Protocol and Runtime cohort. The
native Candid oracle and PocketIC driver remain in qualification.

The adapter supplies [Platform #45](https://github.com/dragginzgame/ic-platform/issues/45).
