//! Reads an installed ledger through the public Runtime adapter.

use candidate_runtime::{
    entrypoints::EndpointError,
    icp_ledger::{BalanceError, IcpLedger},
};
use candidate_types::{Account, Principal};
use std::convert::Infallible;

// balance
// Select a fixture account and exercise the public ledger client.
// limits : one account selector plus at most 29 target bytes
#[candidate_runtime::update(
    runtime = candidate_runtime,
    name = "balance",
    guard = admit,
    decode = decode,
    max_bytes = 30,
    on_error = fail,
    encode = encode
)]
async fn balance((ledger, account): (IcpLedger, Account)) -> Result<u64, BalanceError> {
    ledger.balance_e8s(&account, 10).await
}

fn admit() -> Result<(), Infallible> {
    Ok(())
}

fn decode(bytes: &[u8]) -> Result<(IcpLedger, Account), ()> {
    let (&subaccount, target) = bytes.split_first().ok_or(())?;
    let ledger = if target.is_empty() {
        IcpLedger::nns()
    } else {
        IcpLedger::new(Principal::try_from_slice(target).map_err(|_| ())?)
    };
    let subaccount = match subaccount {
        0 => None,
        1 => Some([42; 32]),
        _ => return Err(()),
    };
    Ok((
        ledger,
        Account {
            owner: Principal::anonymous(),
            subaccount,
        },
    ))
}

fn encode(result: Result<u64, BalanceError>) -> Result<Vec<u8>, Infallible> {
    Ok(match result {
        Ok(amount) => amount.to_le_bytes().to_vec(),
        Err(BalanceError::Rejected(rejection)) => {
            let mut bytes = b"reject:".to_vec();
            bytes.extend_from_slice(&rejection.code().to_le_bytes());
            bytes.extend_from_slice(rejection.message().as_bytes());
            bytes
        }
        Err(BalanceError::Decode(error)) => format!("decode:{error}").into_bytes(),
        Err(BalanceError::AmountOverflow) => b"overflow".to_vec(),
        Err(other) => panic!("unexpected ledger result: {other:?}"),
    })
}

fn fail(_: EndpointError<Infallible, (), Infallible>) -> ! {
    panic!("balance fixture refused")
}
