//! Independently decode actual installed ICP balance requests and supply Candid replies.

use candid::{CandidType, Nat, Principal};
use ic_testkit::pocket_ic::{PocketIcBuilder, nonblocking::PocketIc};
use serde::Deserialize;

#[derive(CandidType, Deserialize)]
struct Account {
    owner: Principal,
    subaccount: Option<Vec<u8>>,
}

pub(super) async fn verify() -> Result<(), Box<dyn std::error::Error>> {
    let mock = wat::parse_str(include_str!("../../icp-ledger.wat"))?;
    let caller_wasm = std::fs::read(
        "target/runtime-icp-ledger/wasm32-unknown-unknown/release/runtime_exports.wasm",
    )?;
    let pic = PocketIcBuilder::new()
        .with_nns_subnet()
        .with_application_subnet()
        .with_server_url(std::env::var("POCKET_IC_SERVER_URL")?.parse()?)
        .with_max_request_time_ms(Some(30_000))
        .build_async()
        .await;
    let canonical = Principal::from_text("ryjl3-tyaaa-aaaaa-aaaba-cai")?;
    let nns = pic.create_canister_with_id(None, None, canonical).await?;
    assert_eq!(nns, canonical);
    let explicit = pic.create_canister().await;
    let caller = pic.create_canister().await;
    for ledger in [nns, explicit] {
        pic.add_cycles(ledger, 10_000_000_000_000).await;
        pic.install_canister(ledger, mock.clone(), vec![], None)
            .await;
    }
    pic.add_cycles(caller, 10_000_000_000_000).await;
    pic.install_canister(caller, caller_wasm, vec![], None)
        .await;

    for (ledger, target, [default, subaccount]) in [
        (nns, &[][..], [125_000_007_u64, 930_000_001]),
        (explicit, explicit.as_slice(), [73, u64::MAX]),
    ] {
        for (selector, amount) in [(0, default), (1, subaccount)] {
            configure(
                &pic,
                ledger,
                selector,
                false,
                &candid::encode_one(Nat::from(amount))?,
            )
            .await;
        }
        for (selector, amount, subaccount) in
            [(0, default, None), (1, subaccount, Some(vec![42; 32]))]
        {
            let actual = read_balance(&pic, caller, selector, target).await;
            assert_eq!(actual, amount.to_le_bytes());
            let request = pic
                .query_call(ledger, Principal::anonymous(), "captured", vec![])
                .await
                .unwrap();
            let account: Account = candid::decode_one(&request)?;
            assert_eq!(account.owner, Principal::anonymous());
            assert_eq!(account.subaccount, subaccount);
        }
    }

    let mut rejection = b"reject:".to_vec();
    rejection.extend_from_slice(&4_u32.to_le_bytes());
    rejection.extend_from_slice(b"fixture rejection");
    for (reject, raw, expected) in [
        (
            false,
            candid::encode_one(Nat::from(0_u64))?,
            0_u64.to_le_bytes().to_vec(),
        ),
        (true, b"fixture rejection".to_vec(), rejection),
        (
            false,
            b"invalid frame".to_vec(),
            b"decode:malformed Candid message".to_vec(),
        ),
        (
            false,
            vec![0; 1025],
            b"decode:Candid decoding limit exceeded".to_vec(),
        ),
        (
            false,
            candid::encode_one(Nat::from(u128::from(u64::MAX) + 1))?,
            b"overflow".to_vec(),
        ),
    ] {
        configure(&pic, explicit, 0, reject, &raw).await;
        assert_eq!(
            read_balance(&pic, caller, 0, explicit.as_slice()).await,
            expected
        );
    }
    pic.drop().await;
    println!(
        "installed ICP ledger passed: canonical and explicit targets, exact account frames and balances, zero, rejection, malformed reply, reply limit and overflow"
    );
    Ok(())
}

async fn configure(pic: &PocketIc, ledger: Principal, selector: u8, reject: bool, payload: &[u8]) {
    let mut input = vec![selector, u8::from(reject)];
    input.extend_from_slice(payload);
    pic.update_call(ledger, Principal::anonymous(), "set_reply", input)
        .await
        .unwrap();
}

async fn read_balance(pic: &PocketIc, caller: Principal, selector: u8, target: &[u8]) -> Vec<u8> {
    let mut input = vec![selector];
    input.extend_from_slice(target);
    pic.update_call(caller, Principal::anonymous(), "balance", input)
        .await
        .unwrap()
}
