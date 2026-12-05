//! Offline verification of a certified reply to an original replicated canister call.

use crate::certificate::{
    CertificateDecodeLimits, DecodeError, PreparedRootKey, TimePolicy, VerificationLimits,
    VerifyError, authenticate_certificate, decode_certificate,
};
pub use crate::ingress_content::Error as ContentError;
use crate::ingress_content::{self, Content};
use crate::request_status::{RequestStatus, request_status};
use ic_platform_types::Principal;
use ic_representation_independent_hash::{Value, representation_independent_hash};

/// Receiver-selected application call. The canister is also the certificate authority target.
/// Management calls with separate routing semantics are outside this interface.
#[derive(Clone, Copy, Debug)]
pub struct ExpectedCall<'a> {
    /// Independently authenticated account principal.
    pub sender: Principal,
    /// Expected application canister.
    pub canister: Principal,
    /// Exact case-sensitive method name.
    pub method: &'a str,
    /// Exact argument bytes.
    pub arg: &'a [u8],
}

/// Inclusive input and certificate traversal limits.
#[derive(Clone, Copy, Debug)]
pub struct ReplyLimits {
    /// Maximum complete CBOR call content size.
    pub content_bytes: usize,
    /// Maximum complete certificate size, also bounding any returned reply.
    pub certificate_bytes: usize,
    /// Limits for both certificate trees and delegated authority data.
    pub verification: VerificationLimits,
}

/// A refused proof carries no reply bytes.
#[derive(Debug, thiserror::Error)]
pub enum ReplyError {
    /// At least one complete input exceeds its byte ceiling.
    #[error("proof input exceeds byte ceiling")]
    InputLimit,
    /// The call content could not be admitted as strict CBOR.
    #[error(transparent)]
    Content(#[from] ContentError),
    /// Caller, destination, method or arguments failed receiver policy.
    #[error("unexpected replicated call")]
    Binding,
    /// Certificate grammar or byte admission failed.
    #[error(transparent)]
    Decode(#[from] DecodeError),
    /// Certificate authority, integrity, time or traversal checks failed.
    #[error(transparent)]
    Verification(#[from] VerifyError),
    /// The certified tree did not prove a complete reply for the original request.
    #[error("no certified reply for the original request")]
    NoReply,
}

/// Authenticate a direct or singly delegated certificate for the expected application canister.
/// The proof is the original CBOR call content and a certificate, independent of the
/// browser's envelope signing key or delegation chain. Calls carrying an additional
/// sender-info assertion are refused. The receiver supplies its own trust root,
/// expected fields, freshness policy and limits. Expiry and nonce participate
/// in the request ID. Replay policy and interpretation of the reply belong to the caller.
///
/// # Errors
/// Refuses over-budget input, wrong bindings, invalid certificates, unavailable
/// paths and every status other than a certified reply.
pub fn verify_reply(
    content: &[u8],
    certificate: &[u8],
    expected: ExpectedCall<'_>,
    root: &PreparedRootKey,
    time: TimePolicy,
    limits: ReplyLimits,
) -> Result<Vec<u8>, ReplyError> {
    if content.len() > limits.content_bytes || certificate.len() > limits.certificate_bytes {
        return Err(ReplyError::InputLimit);
    }
    let call = ingress_content::decode(content, limits.content_bytes)?;
    let Content::Call {
        sender,
        canister_id,
        method_name,
        arg,
        ingress_expiry,
        nonce,
        sender_info: None,
    } = call
    else {
        return Err(ReplyError::Binding);
    };
    if sender == Principal::anonymous()
        || canister_id == Principal::management_canister()
        || sender != expected.sender
        || canister_id != expected.canister
        || method_name != expected.method
        || arg != expected.arg
    {
        return Err(ReplyError::Binding);
    }
    let mut fields = vec![
        ("request_type".into(), Value::String("call".into())),
        ("sender".into(), Value::Bytes(sender.as_slice().into())),
        (
            "canister_id".into(),
            Value::Bytes(canister_id.as_slice().into()),
        ),
        ("method_name".into(), Value::String(method_name)),
        ("arg".into(), Value::Bytes(arg)),
        ("ingress_expiry".into(), Value::Number(ingress_expiry)),
    ];
    if let Some(nonce) = nonce {
        fields.push(("nonce".into(), Value::Bytes(nonce)));
    }
    let id = representation_independent_hash(&fields);
    let decoded = decode_certificate(
        certificate,
        CertificateDecodeLimits {
            bytes: limits.certificate_bytes,
        },
    )?;
    let evidence =
        authenticate_certificate(decoded, root, expected.canister, time, limits.verification)?;
    match request_status(&evidence, &id) {
        Ok(RequestStatus::Replied(bytes)) => Ok(bytes),
        _ => Err(ReplyError::NoReply),
    }
}
