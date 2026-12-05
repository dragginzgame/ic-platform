//! Bounded ICRC-1 ledger transfers and replies.

use super::{EncodeError, Future, GenericError, InsufficientFunds, Nat};
use crate::candid::{
    self, Decode, Error, Limits, Reader, Schema,
    encode::{Encode, Writer},
    projection::{absent, projection},
};
use ic_platform_types::{Account, Subaccount};
use serde::{Deserialize, Serialize};

/// Ledger update method for transferring funds.
pub const ICRC1_TRANSFER_METHOD: &str = "icrc1_transfer";

projection! {
    /// One ledger transfer in base units. Optional fields preserve wire presence.
    encoding TransferArgs {
        /// Full recipient account.
        25979 => to: Account,
        /// Explicit fee when supplied.
        5094982 => fee: Option<Nat>,
        /// Original application memo bytes.
        1213809850 => memo: Option<Vec<u8>>,
        /// Source subaccount of the caller.
        1835347746 => from_subaccount: Option<Subaccount>,
        /// Original creation timestamp in nanoseconds.
        3258775938 => created_at_time: Option<u64>,
        /// Amount in the ledger's smallest units.
        3573748184 => amount: Nat,
    }
}

projection! {
    ///
    /// BadFee
    /// Transfer fee refusal with the ledger-reported fee.
    ///

    BadFee {
        /// Expected fee in the ledger's smallest units.
        3725446591 => expected_fee: Nat [required],
    }
}

projection! {
    ///
    /// BadBurn
    /// Burn amount refusal with the ledger-reported minimum.
    ///

    BadBurn {
        /// Minimum burn amount in the ledger's smallest units.
        2765068699 => min_burn_amount: Nat [required],
    }
}

projection! {
    ///
    /// TransferDuplicate
    /// The ledger's observation of the original transfer.
    ///

    TransferDuplicate {
        /// Original ledger block index.
        326934155 => duplicate_of: Nat [required],
    }
}

projection! {
    ///
    /// Icrc1TransferError
    /// A transfer refusal, duplicate, or unknown error variant.
    ///

    open Unknown enum Icrc1TransferError {
        /// Other ledger error with its code and diagnostic.
        260448849 => GenericError(GenericError),
        /// Ledger reports temporary unavailability.
        658180290 => TemporarilyUnavailable,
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
    /// Icrc1TransferResult
    /// The ledger-reported transfer outcome.
    ///

    open Unknown enum Icrc1TransferResult {
        /// Successful transfer block index.
        17724 => Ok(Nat),
        /// Ledger-reported refusal or duplicate.
        3456837 => Err(Icrc1TransferError),
    }
}

/// Decodes one complete ICRC-1 transfer result.
///
/// Unknown variant payloads are traversed under the skipping budget and only the
/// selected label is retained. Keep the original reply bytes if needed.
///
/// # Errors
/// Refuses malformed, unsupported, over-budget or trailing input.
pub fn decode_icrc1_transfer(bytes: &[u8], limits: Limits) -> Result<Icrc1TransferResult, Error> {
    candid::decode(bytes, limits)
}
