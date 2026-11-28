//! Typed ICP ledger balance reads over the Runtime call boundary.

use crate::call::{Call, Outcome, Rejection, SubmitError, Wait};
use ic_platform_protocol::{candid, ledger};
use ic_platform_types::{Account, Principal};

const REQUEST_BYTES: usize = 256;
const REPLY_LIMITS: candid::Limits = candid::Limits {
    bytes: 1024,
    header: 256,
    types: 16,
    work: 4096,
    allocation: 4096,
    vector: 1024,
    skipping: 4096,
};

/// Read-only client for an ICP ledger exposing `icrc1_balance_of`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IcpLedger {
    target: Principal,
}

impl IcpLedger {
    /// Selects the NNS ICP ledger at `ryjl3-tyaaa-aaaaa-aaaba-cai`.
    #[must_use]
    pub const fn nns() -> Self {
        Self::new(Principal::from_slice(&[0, 0, 0, 0, 0, 0, 0, 2, 1, 1]))
    }

    /// Selects an explicit ledger canister.
    #[must_use]
    pub const fn new(target: Principal) -> Self {
        Self { target }
    }

    /// Reads the selected account's balance in e8s with a bounded wait in seconds.
    ///
    /// # Errors
    /// Returns a typed framing, transport or amount error for the single attempt.
    pub async fn balance_e8s(
        &self,
        account: &Account,
        wait_seconds: u32,
    ) -> Result<u64, BalanceError> {
        let args =
            ledger::encode_balance_account(account, REQUEST_BYTES).map_err(BalanceError::Encode)?;
        let completion = Call::new(
            self.target,
            "icrc1_balance_of",
            Wait::Bounded {
                seconds: wait_seconds,
            },
        )
        .owned_args(args)
        .execute()
        .await
        .map_err(BalanceError::Submission)?;
        match completion.into_parts().0 {
            Outcome::Reply(bytes) => ledger::decode_amount(&bytes, REPLY_LIMITS)
                .map_err(BalanceError::Decode)?
                .0
                .try_into()
                .map_err(|_| BalanceError::AmountOverflow),
            Outcome::Rejected(rejection) => Err(BalanceError::Rejected(rejection)),
            Outcome::OutcomeUnknown(rejection) => Err(BalanceError::OutcomeUnknown(rejection)),
        }
    }
}

/// Failure to obtain one ICP balance.
#[derive(Debug, Eq, PartialEq)]
pub enum BalanceError {
    /// The account could not be encoded within the request profile.
    Encode(ledger::EncodeError),
    /// The call could not be submitted.
    Submission(SubmitError),
    /// The call received a rejection with the original code and message.
    Rejected(Rejection),
    /// The IC stopped waiting without establishing the remote outcome.
    OutcomeUnknown(Rejection),
    /// The reply was malformed, incompatible or exceeded the decoding budget.
    Decode(candid::Error),
    /// The decoded Nat exceeds `u64::MAX`.
    AmountOverflow,
}
