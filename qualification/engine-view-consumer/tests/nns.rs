//! Independent named Candid records for NNS Governance list_neurons.
#![forbid(unsafe_code)]
#![cfg(all(feature = "nns-neurons", not(target_family = "wasm")))]

use candid::{CandidType, Principal};
use ic_platform_protocol::{
    candid::{Error, Limits},
    nns::{self, DissolveState},
};
use serde::Deserialize;

#[derive(CandidType, Deserialize)]
struct NeuronSubaccount {
    subaccount: Vec<u8>,
}

#[derive(CandidType, Deserialize)]
struct Request {
    neuron_ids: Vec<u64>,
    include_neurons_readable_by_caller: bool,
    include_empty_neurons_readable_by_caller: Option<bool>,
    include_public_neurons_in_full_neurons: Option<bool>,
    page_number: Option<u64>,
    page_size: Option<u64>,
    neuron_subaccounts: Option<Vec<NeuronSubaccount>>,
}

#[test]
fn request_selects_only_one_id_with_public_details() {
    for id in [0, 42, u64::MAX] {
        let bytes = nns::encode_list_neurons(id, 256).unwrap();
        let request: Request = candid::decode_one(&bytes).unwrap();
        assert_eq!(request.neuron_ids, [id]);
        assert!(!request.include_neurons_readable_by_caller);
        assert_eq!(request.include_public_neurons_in_full_neurons, Some(true));
        assert_eq!(request.include_empty_neurons_readable_by_caller, None);
        assert_eq!(request.page_number, None);
        assert_eq!(request.page_size, None);
        assert!(request.neuron_subaccounts.is_none());
        assert_eq!(nns::encode_list_neurons(id, bytes.len()), Ok(bytes.clone()));
        assert_eq!(
            nns::encode_list_neurons(id, bytes.len() - 1),
            Err(nns::EncodeError::OutputLimit)
        );
    }
}

#[derive(CandidType)]
struct Id {
    id: u64,
}

#[derive(CandidType)]
enum State {
    DissolveDelaySeconds(u64),
    WhenDissolvedTimestampSeconds(u64),
}

#[derive(CandidType)]
struct Neuron {
    id: Option<Id>,
    controller: Option<Principal>,
    hot_keys: Vec<Principal>,
    cached_neuron_stake_e8s: u64,
    created_timestamp_seconds: u64,
    dissolve_state: Option<State>,
    account: Vec<u8>,
}

#[derive(CandidType)]
struct Reply<T> {
    full_neurons: Vec<T>,
    total_pages_available: Option<u64>,
}

fn reply<T: CandidType>(neurons: Vec<T>) -> Vec<u8> {
    candid::encode_one(Reply {
        full_neurons: neurons,
        total_pages_available: Some(1),
    })
    .unwrap()
}

fn limits() -> Limits {
    Limits {
        bytes: 8192,
        header: 4096,
        types: 64,
        work: 100_000,
        allocation: 100_000,
        vector: 32,
        skipping: 8192,
    }
}

fn neuron(id: u64, state: State) -> Neuron {
    Neuron {
        id: Some(Id { id }),
        controller: Some(Principal::from_slice(&[8])),
        hot_keys: vec![Principal::from_slice(&[7]), Principal::anonymous()],
        cached_neuron_stake_e8s: u64::MAX,
        created_timestamp_seconds: 31,
        dissolve_state: Some(state),
        account: vec![1, 2],
    }
}

#[test]
fn projects_both_states_and_preserves_unrelated_ids_and_order() {
    let bytes = reply(vec![
        neuron(42, State::DissolveDelaySeconds(0)),
        neuron(u64::MAX, State::WhenDissolvedTimestampSeconds(u64::MAX)),
    ]);
    let rows = nns::decode_list_neurons(&bytes, limits())
        .unwrap()
        .full_neurons;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].id.as_ref().unwrap().id, 42);
    assert_eq!(rows[1].id.as_ref().unwrap().id, u64::MAX);
    assert_eq!(
        rows[0].dissolve_state,
        Some(DissolveState::DissolveDelaySeconds(0))
    );
    assert_eq!(
        rows[1].dissolve_state,
        Some(DissolveState::WhenDissolvedTimestampSeconds(u64::MAX))
    );
    assert_eq!(rows[0].controller.as_ref().unwrap().as_slice(), &[8]);
    assert_eq!(rows[0].hot_keys.len(), 2);
    assert_eq!(rows[0].hot_keys[0].as_slice(), &[7]);
    assert_eq!(rows[0].hot_keys[1], candidate_types::Principal::anonymous());
    assert_eq!(rows[0].cached_neuron_stake_e8s, u64::MAX);
    assert_eq!(rows[0].created_timestamp_seconds, 31);
}

#[derive(CandidType)]
struct Minimal {
    hot_keys: Vec<Principal>,
    cached_neuron_stake_e8s: u64,
    created_timestamp_seconds: u64,
}

#[test]
fn empty_and_absent_values_are_distinct_from_bad_frames() {
    let decode = |bytes: &[u8]| nns::decode_list_neurons(bytes, limits());
    assert!(
        decode(&reply::<Neuron>(vec![]))
            .unwrap()
            .full_neurons
            .is_empty()
    );
    let mut explicit = neuron(0, State::DissolveDelaySeconds(0));
    explicit.id = None;
    explicit.controller = None;
    explicit.dissolve_state = None;
    let minimal = Minimal {
        hot_keys: vec![],
        cached_neuron_stake_e8s: 0,
        created_timestamp_seconds: 0,
    };
    for bytes in [reply(vec![explicit]), reply(vec![minimal])] {
        let rows = decode(&bytes).unwrap().full_neurons;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, None);
        assert_eq!(rows[0].controller, None);
        assert_eq!(rows[0].dissolve_state, None);
        assert_eq!(decode(&bytes[..bytes.len() - 1]), Err(Error::Malformed));
        let mut trailing = bytes;
        trailing.push(0);
        assert_eq!(decode(&trailing), Err(Error::Trailing));
    }
    assert_eq!(decode(&reply(vec![42u64])), Err(Error::Type));
}

#[test]
fn vector_limit_covers_neurons_hot_keys_and_skipped_fields() {
    for (neurons, keys, extra) in [(3, 0, 0), (1, 3, 0), (1, 0, 3)] {
        let bytes = reply(
            (0..neurons)
                .map(|id| {
                    let mut row = neuron(id, State::DissolveDelaySeconds(0));
                    row.hot_keys = vec![Principal::anonymous(); keys];
                    row.account = vec![0; extra];
                    row
                })
                .collect(),
        );
        assert!(
            nns::decode_list_neurons(
                &bytes,
                Limits {
                    vector: 3,
                    ..limits()
                }
            )
            .is_ok()
        );
        assert_eq!(
            nns::decode_list_neurons(
                &bytes,
                Limits {
                    vector: 2,
                    ..limits()
                }
            ),
            Err(Error::Limit)
        );
    }
}
