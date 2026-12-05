//! Independent native Candid schema for the ledger's icrc2_transfer_from method.
#![forbid(unsafe_code)]
#![cfg(all(feature = "ledger", not(target_family = "wasm")))]

use candid::{CandidType, Nat, Principal};
use candidate_types::Account;
use ic_platform_protocol::{
    candid::{Error, Limits},
    ledger::{
        self,
        icrc2::{
            self, TransferFromArgs, TransferFromError as Refusal, TransferFromResult as Outcome,
        },
        top_up,
    },
};
use serde::Deserialize;

const LARGE: &str = "340282366920938463463374607431768211457";
const LIMITS: Limits = Limits {
    bytes: 4096,
    header: 2048,
    types: 64,
    work: 16384,
    allocation: 16384,
    vector: 4096,
    skipping: 4096,
};

#[derive(CandidType, Deserialize, Debug, PartialEq)]
struct AccountWire {
    owner: Principal,
    subaccount: Option<Vec<u8>>,
}

#[derive(CandidType, Deserialize, Debug, PartialEq)]
struct ArgsWire {
    spender_subaccount: Option<Vec<u8>>,
    from: AccountWire,
    to: AccountWire,
    amount: Nat,
    fee: Option<Nat>,
    memo: Option<Vec<u8>>,
    created_at_time: Option<u64>,
}

#[test]
fn approved_debit_preserves_fields_and_original_bytes() {
    for (src, dst, spender, fee, memo, time) in [
        (None, Some([3; 32]), None, None, None, None),
        (
            Some([0; 32]),
            None,
            Some([0; 32]),
            Some("0"),
            Some(vec![]),
            Some(0),
        ),
        (
            Some([1; 32]),
            Some([2; 32]),
            Some([3; 32]),
            Some(LARGE),
            Some(vec![0, 255, 12]),
            Some(u64::MAX),
        ),
    ] {
        let args = TransferFromArgs {
            from: Account {
                owner: candidate_types::Principal::from_slice(&[1]),
                subaccount: src,
            },
            to: Account {
                owner: candidate_types::Principal::from_slice(&[2]),
                subaccount: dst,
            },
            amount: LARGE.parse().unwrap(),
            fee: fee.map(|n| n.parse().unwrap()),
            memo: memo.clone(),
            created_at_time: time,
            spender_subaccount: spender,
        };
        let original = args.encode(4096).unwrap();
        let retained = serde_json::to_vec(&args).unwrap();
        let restored: TransferFromArgs = serde_json::from_slice(&retained).unwrap();
        assert_eq!(restored.encode(original.len()).unwrap(), original);
        assert_eq!(
            args.encode(original.len() - 1),
            Err(ledger::EncodeError::OutputLimit)
        );
        assert_eq!(
            candid::decode_one::<ArgsWire>(&original).unwrap(),
            ArgsWire {
                from: AccountWire {
                    owner: Principal::from_slice(&[1]),
                    subaccount: src.map(Vec::from)
                },
                to: AccountWire {
                    owner: Principal::from_slice(&[2]),
                    subaccount: dst.map(Vec::from)
                },
                spender_subaccount: spender.map(Vec::from),
                amount: LARGE.parse().unwrap(),
                fee: fee.map(|n| n.parse().unwrap()),
                memo,
                created_at_time: time,
            }
        );
    }
}

#[derive(CandidType)]
enum LedgerError {
    BadFee { expected_fee: Nat },
    BadBurn { min_burn_amount: Nat },
    InsufficientFunds { balance: Nat },
    InsufficientAllowance { allowance: Nat },
    TooOld,
    CreatedInFuture { ledger_time: u64 },
    Duplicate { duplicate_of: Nat },
    TemporarilyUnavailable,
    GenericError { error_code: Nat, message: String },
}

fn check_reply(reply: impl CandidType, expected: Outcome) {
    let bytes = candid::encode_one(reply).unwrap();
    let decode = icrc2::decode_transfer_from;
    assert_eq!(
        decode(
            &bytes,
            Limits {
                bytes: bytes.len(),
                ..LIMITS
            }
        ),
        Ok(expected)
    );
    assert_eq!(
        decode(
            &bytes,
            Limits {
                bytes: bytes.len() - 1,
                ..LIMITS
            }
        ),
        Err(Error::Limit)
    );
    for end in 0..bytes.len() {
        assert!(decode(&bytes[..end], LIMITS).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0);
    assert_eq!(decode(&trailing, LIMITS), Err(Error::Trailing));
}

#[test]
fn standard_ledger_outcomes() {
    check_reply(
        Ok::<Nat, LedgerError>(LARGE.parse().unwrap()),
        Outcome::Ok(LARGE.parse().unwrap()),
    );
    for (wire, expected) in [
        (
            LedgerError::BadFee {
                expected_fee: 10u64.into(),
            },
            Refusal::BadFee(top_up::BadFee {
                expected_fee: 10.into(),
            }),
        ),
        (
            LedgerError::BadBurn {
                min_burn_amount: 11u64.into(),
            },
            Refusal::BadBurn(top_up::BadBurn {
                min_burn_amount: 11.into(),
            }),
        ),
        (
            LedgerError::InsufficientFunds {
                balance: 12u64.into(),
            },
            Refusal::InsufficientFunds(ledger::InsufficientFunds { balance: 12.into() }),
        ),
        (
            LedgerError::InsufficientAllowance {
                allowance: LARGE.parse().unwrap(),
            },
            Refusal::InsufficientAllowance(icrc2::InsufficientAllowance {
                allowance: LARGE.parse().unwrap(),
            }),
        ),
        (LedgerError::TooOld, Refusal::TooOld),
        (
            LedgerError::CreatedInFuture {
                ledger_time: u64::MAX,
            },
            Refusal::CreatedInFuture(ledger::Future {
                ledger_time: u64::MAX,
            }),
        ),
        (
            LedgerError::Duplicate {
                duplicate_of: LARGE.parse().unwrap(),
            },
            Refusal::Duplicate(top_up::TransferDuplicate {
                duplicate_of: LARGE.parse().unwrap(),
            }),
        ),
        (
            LedgerError::TemporarilyUnavailable,
            Refusal::TemporarilyUnavailable,
        ),
        (
            LedgerError::GenericError {
                error_code: LARGE.parse().unwrap(),
                message: "ledger detail".into(),
            },
            Refusal::GenericError(ledger::GenericError {
                error_code: LARGE.parse().unwrap(),
                message: "ledger detail".into(),
            }),
        ),
    ] {
        check_reply(Err::<Nat, _>(wire), Outcome::Err(expected));
    }
}

#[derive(CandidType)]
enum Extension {
    Deferred(Vec<u8>),
}

#[test]
fn unknown_labels_require_complete_bounded_payloads() {
    let label = candid::idl_hash("Deferred");
    check_reply(Extension::Deferred(vec![1, 2]), Outcome::Unknown(label));
    let nested = || Err::<Nat, _>(Extension::Deferred(vec![3, 4]));
    check_reply(nested(), Outcome::Err(Refusal::Unknown(label)));
    let bytes = candid::encode_one(nested()).unwrap();
    assert_eq!(
        icrc2::decode_transfer_from(
            &bytes,
            Limits {
                skipping: 0,
                ..LIMITS
            }
        ),
        Err(Error::Limit)
    );
    let malformed = candid::encode_one(Ok::<_, LedgerError>("wrong block type")).unwrap();
    assert_eq!(
        icrc2::decode_transfer_from(&malformed, LIMITS),
        Err(Error::Type)
    );
}
