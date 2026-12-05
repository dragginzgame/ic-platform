//! Bounded arguments and replies for an approved ICRC-2 ledger debit.

use super::{
    EncodeError, Future, GenericError, InsufficientFunds, Nat,
    top_up::{BadBurn, BadFee, TransferDuplicate},
};
use crate::candid::{
    self, Decode, Error, Limits, Reader, Schema,
    encode::{Encode, Writer},
    projection::{absent, projection},
};
use ic_platform_types::{Account, Subaccount};
use serde::{Deserialize, Serialize};

/// Ledger update method for spending an allowance.
pub const ICRC2_TRANSFER_FROM_METHOD: &str = "icrc2_transfer_from";

projection! {
    /// One ledger debit in base units. Optional fields retain their wire presence.
    encoding TransferFromArgs {
        /// Account receiving the transfer.
        25979 => to: Account,
        /// Explicit ledger fee, if supplied.
        5094982 => fee: Option<Nat>,
        /// Subaccount spending the allowance.
        579879649 => spender_subaccount: Option<Subaccount>,
        /// Account whose allowance is spent.
        1136829802 => from: Account,
        /// Original application memo bytes.
        1213809850 => memo: Option<Vec<u8>>,
        /// Original timestamp in nanoseconds.
        3258775938 => created_at_time: Option<u64>,
        /// Amount in the ledger's smallest units.
        3573748184 => amount: Nat,
    }
}

projection! {
    /// Ledger-reported remaining allowance.
    InsufficientAllowance {
        /// Allowance in the ledger's smallest units.
        3230440920 => allowance: Nat [required],
    }
}

projection! {
    ///
    /// TransferFromError
    /// A transfer refusal, duplicate, or unknown error variant.
    ///

    open Unknown enum TransferFromError {
        /// Other ledger error with its code and diagnostic.
        260448849 => GenericError(GenericError),
        /// Ledger reports temporary unavailability.
        658180290 => TemporarilyUnavailable,
        /// Remaining allowance is insufficient.
        879144245 => InsufficientAllowance(InsufficientAllowance),
        /// Burn amount refusal.
        1093787796 => BadBurn(BadBurn),
        /// Original transfer block.
        1122632043 => Duplicate(TransferDuplicate),
        /// Fee mismatch.
        2142953889 => BadFee(BadFee),
        /// The timestamp is ahead of ledger time.
        2608432112 => CreatedInFuture(Future),
        /// The timestamp is too old.
        3373249171 => TooOld,
        /// Reported balance is insufficient.
        4206284395 => InsufficientFunds(InsufficientFunds),
    }
}

projection! {
    ///
    /// TransferFromResult
    /// The ledger-reported transfer outcome.
    ///

    open Unknown enum TransferFromResult {
        /// Successful transfer block index.
        17724 => Ok(Nat),
        /// Ledger-reported refusal or duplicate.
        3456837 => Err(TransferFromError),
    }
}

/// Decode one complete ledger response. Unknown labels retain their numeric ID
/// after bounded traversal of their payload. Callers own reconciliation.
///
/// # Errors
/// Refuses malformed, trailing, unsupported or over-budget input.
pub fn decode_transfer_from(bytes: &[u8], limits: Limits) -> Result<TransferFromResult, Error> {
    candid::decode(bytes, limits)
}
