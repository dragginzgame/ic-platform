//! Installed offline verifier. The installer chooses the root and Directory.
use candidate_platform::{
    certificate::{PreparedRootKey, TimePolicy, TimeWindow, VerificationLimits},
    replicated_call::{ExpectedCall, ReplyLimits, verify_reply},
};
use candidate_runtime::{raw, system};
use candidate_types::Principal;
use std::cell::OnceCell;

thread_local! {
    static POLICY: OnceCell<(PreparedRootKey, Principal)> = const { OnceCell::new() };
}

const CONTENT: usize = 4096;
const CERTIFICATE: usize = 16384;

fn input(maximum: usize) -> Vec<u8> {
    let size = raw::msg_arg_data_size();
    assert!(size <= maximum);
    let mut bytes = vec![0; size];
    raw::msg_arg_data_copy(&mut bytes, 0);
    bytes
}

// Install the fixture with a trusted 133-byte root DER and the expected target.
#[expect(
    unsafe_code,
    reason = "IC initialization export in the dedicated export fixture"
)]
#[unsafe(export_name = "canister_init")]
extern "C" fn init() {
    let bytes = input(133 + 29);
    let (root, target) = bytes.split_at(133);
    POLICY.with(|policy| {
        policy
            .set((
                PreparedRootKey::from_der(root).unwrap(),
                Principal::try_from_slice(target).unwrap(),
            ))
            .unwrap()
    });
}

// Framing is a four-byte little-endian content length, then content and certificate.
// Return the measured verification instructions and a success flag before the reply.
#[expect(
    unsafe_code,
    reason = "IC update export in the dedicated export fixture"
)]
#[unsafe(export_name = "canister_update verify")]
extern "C" fn verify() {
    let frame = input(4 + CONTENT + CERTIFICATE);
    let (length, bytes) = frame.split_at(4);
    let (content, certificate) =
        bytes.split_at(u32::from_le_bytes(length.try_into().unwrap()) as usize);
    let sender = system::caller();
    let window = TimeWindow {
        reference_ns: system::time(),
        max_age_ns: 300_000_000_000,
        max_future_skew_ns: 30_000_000_000,
    };
    let start = raw::instruction_counter();
    let reply = POLICY.with(|policy| {
        let (root, canister) = policy.get().unwrap();
        verify_reply(
            content,
            certificate,
            ExpectedCall {
                sender,
                canister: *canister,
                method: "echo",
                arg: b"DIDL\0\0",
            },
            root,
            TimePolicy {
                certificate: window,
                delegation: TimeWindow {
                    max_age_ns: 86_400_000_000_000,
                    ..window
                },
            },
            ReplyLimits {
                content_bytes: CONTENT,
                certificate_bytes: CERTIFICATE,
                verification: VerificationLimits {
                    tree_nodes: 4096,
                    tree_depth: 64,
                    delegation_bytes: CERTIFICATE,
                    canister_ranges: 256,
                },
            },
        )
    });
    raw::msg_reply_data_append(&(raw::instruction_counter() - start).to_le_bytes());
    raw::msg_reply_data_append(&[u8::from(reply.is_ok())]);
    if let Ok(bytes) = reply {
        raw::msg_reply_data_append(&bytes);
    }
    raw::msg_reply();
}
