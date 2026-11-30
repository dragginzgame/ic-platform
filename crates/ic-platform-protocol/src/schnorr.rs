//! Management canister Ed25519 request and reply projections.
//! Omitting optional canister_id and aux requests the caller's key with no auxiliary data.
pub use crate::candid::encode::EncodeError;
use crate::candid::{
    self, Decode, Error, Limits, Reader, Schema,
    encode::{Encode, Writer},
    projection::{absent, projection},
};
use serde::{Deserialize, Serialize};
projection! {
    /// Supported threshold algorithm.
    both enum Algorithm {
        /// RFC 8032 Ed25519.
        1356964283 => Ed25519,
    }
}
projection! {
    /// Management KeyId request fields.
    encoding KeyId {
        /// IC `algorithm` field.
        351186031 => algorithm: Algorithm,
        /// IC `name` field.
        1224700491 => name: String,
    }
}
projection! {
    /// Management PublicKeyArgs request fields.
    encoding PublicKeyArgs {
        /// IC `key_id` field.
        1072395707 => key_id: KeyId,
        /// IC `derivation_path` field.
        1445762093 => derivation_path: Vec<Vec<u8>>,
    }
}
projection! {
    /// Management SignArgs request fields.
    encoding SignArgs {
        /// IC `key_id` field.
        1072395707 => key_id: KeyId,
        /// IC `derivation_path` field.
        1445762093 => derivation_path: Vec<Vec<u8>>,
        /// IC `message` field.
        2584819143 => message: Vec<u8>,
    }
}
projection! {
    /// Selected public_key in the IC reply.
    PublicKey {
        /// Exact Ed25519 bytes.
        881350601 => public_key: Vec<u8> [required, max = 32],
    }
}

/// Decode the fixed-length Ed25519 public_key.
/// # Errors
/// Refuses wrong lengths, malformed replies and exhausted decode budgets.
pub fn decode_public_key(bytes: &[u8], limits: Limits) -> Result<[u8; 32], Error> {
    candid::decode::<PublicKey>(bytes, limits)?
        .public_key
        .try_into()
        .map_err(|_| Error::Type)
}
projection! {
    /// Selected signature in the IC reply.
    Signature {
        /// Exact Ed25519 bytes.
        359375608 => signature: Vec<u8> [required, max = 64],
    }
}

/// Decode the fixed-length Ed25519 signature.
/// # Errors
/// Refuses wrong lengths, malformed replies and exhausted decode budgets.
pub fn decode_signature(bytes: &[u8], limits: Limits) -> Result<[u8; 64], Error> {
    candid::decode::<Signature>(bytes, limits)?
        .signature
        .try_into()
        .map_err(|_| Error::Type)
}
