//! One management call per request. The caller owns authorization, journal and key rotation.
use crate::call::{Call, Outcome, Rejection, SubmitError, Wait};
use ic_platform_protocol::{candid, schnorr as wire};
use ic_platform_types::Principal;

/// Refusal or uncertainty from one signing or key lookup attempt.
#[derive(Debug)]
pub enum Error {
    /// The IC could not quote this key.
    Quote(u32),
    /// The quote exceeded the caller's spending authority. No signing call was submitted.
    FeeLimit {
        /// Current cost from the IC.
        quoted: u128,
        /// Maximum authorized cycle attachment.
        maximum: u128,
    },
    /// Arguments exceeded the request budget.
    Arguments(wire::EncodeError),
    /// An outgoing call was refused before submission.
    Submission(SubmitError),
    /// The request was rejected. A signature might already exist.
    Rejected(Rejection),
    /// The IC did not establish the remote outcome after submission.
    Unknown(Rejection),
    /// The response did not contain a bounded Ed25519 key or signature.
    Reply(candid::Error),
}

const REPLY: candid::Limits = candid::Limits {
    bytes: 1024,
    header: 256,
    types: 16,
    work: 4096,
    allocation: 4096,
    vector: 64,
    skipping: 256,
};

fn key_id(name: &str, path: &[Vec<u8>]) -> Result<wire::KeyId, Error> {
    if path.len() > 255 || name.len() > 4096 {
        return Err(Error::Arguments(wire::EncodeError::OutputLimit));
    }
    Ok(wire::KeyId {
        algorithm: wire::Algorithm::Ed25519,
        name: name.to_owned(),
    })
}

async fn request(method: &'static str, args: Vec<u8>, fee: u128) -> Result<Vec<u8>, Error> {
    let call = Call::new(
        Principal::management_canister(),
        method,
        Wait::Bounded { seconds: 300 },
    )
    .owned_args(args)
    .cycles(fee);
    match call
        .execute()
        .await
        .map_err(Error::Submission)?
        .into_parts()
        .0
    {
        Outcome::Reply(bytes) => Ok(bytes),
        Outcome::Rejected(e) => Err(Error::Rejected(e)),
        Outcome::OutcomeUnknown(e) => Err(Error::Unknown(e)),
    }
}

/// Fetch the caller canister's derived Ed25519 public key.
/// # Errors
/// Returns encoding, transport and bounded decoding errors.
pub async fn ed25519_public_key(name: &str, path: Vec<Vec<u8>>) -> Result<[u8; 32], Error> {
    let args = wire::PublicKeyArgs {
        key_id: key_id(name, &path)?,
        derivation_path: path,
    }
    .encode(4096)
    .map_err(Error::Arguments)?;
    let reply = request("schnorr_public_key", args, 0).await?;
    wire::decode_public_key(&reply, REPLY).map_err(Error::Reply)
}

/// Sign the supplied message once, attaching exactly the current IC quote within the cap.
/// # Errors
/// An unavailable or over-budget quote prevents submission. After dispatch the caller
/// owns the outcome and must preserve uncertainty across a reject or a lost reply.
pub async fn sign_ed25519(
    name: &str,
    path: Vec<Vec<u8>>,
    message: Vec<u8>,
    maximum: u128,
) -> Result<[u8; 64], Error> {
    let args = wire::SignArgs {
        key_id: key_id(name, &path)?,
        derivation_path: path,
        message,
    }
    .encode(4096)
    .map_err(Error::Arguments)?;
    let quoted = crate::raw::cost_sign_ed25519(name).map_err(Error::Quote)?;
    if quoted > maximum {
        return Err(Error::FeeLimit { quoted, maximum });
    }
    let reply = request("sign_with_schnorr", args, quoted).await?;
    wire::decode_signature(&reply, REPLY).map_err(Error::Reply)
}
