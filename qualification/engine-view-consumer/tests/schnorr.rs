//! Verify the bounded projections against the management canister's external Candid types.
#![cfg(all(feature = "schnorr", not(target_family = "wasm")))]
use ic_management_canister_types as ic;
use ic_platform_protocol::{candid::Limits, schnorr::*};

#[test]
fn ed25519_frames_match_management_types() {
    let key_id = KeyId {
        name: "key_1".into(),
        algorithm: Algorithm::Ed25519,
    };
    let path = vec![b"issuer".to_vec(), vec![0, 1]];
    let encoded = PublicKeyArgs {
        key_id: key_id.clone(),
        derivation_path: path.clone(),
    }
    .encode(512)
    .unwrap();
    let args: ic::SchnorrPublicKeyArgs = candid::decode_one(&encoded).unwrap();
    assert_eq!(args.key_id.algorithm, ic::SchnorrAlgorithm::Ed25519);
    assert_eq!(args.key_id.name, "key_1");
    assert_eq!(args.canister_id, None);
    assert_eq!(args.derivation_path, path);
    let encoded = SignArgs {
        key_id,
        derivation_path: path.clone(),
        message: vec![9; 32],
    }
    .encode(512)
    .unwrap();
    let sign: ic::SignWithSchnorrArgs = candid::decode_one(&encoded).unwrap();
    assert_eq!(sign.key_id, args.key_id);
    assert_eq!(sign.derivation_path, path);
    assert_eq!(sign.message, [9; 32]);
    assert_eq!(sign.aux, None);
    let limits = Limits {
        bytes: 1024,
        header: 256,
        types: 16,
        work: 4096,
        allocation: 4096,
        vector: 64,
        skipping: 256,
    };
    let bytes = candid::encode_one(ic::SchnorrPublicKeyResult {
        public_key: vec![7; 32],
        chain_code: vec![0; 32],
    })
    .unwrap();
    assert_eq!(decode_public_key(&bytes, limits), Ok([7; 32]));
    for length in [63, 64, 65] {
        let bytes = candid::encode_one(ic::SignWithSchnorrResult {
            signature: vec![8; length],
        })
        .unwrap();
        assert_eq!(decode_signature(&bytes, limits).is_ok(), length == 64);
    }
}
