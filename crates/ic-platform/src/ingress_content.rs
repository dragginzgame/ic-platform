//! Shared strict CBOR content and field admission.
use ic_platform_types::Principal;
use serde::{Deserialize, Serialize};

/// Admission failure without a partially decoded packet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("ingress packet refusal: {self:?}")]
pub enum Error {
    /// Complete input exceeds the caller's ceiling.
    ByteLimit,
    /// Malformed, duplicate, unknown, wrong-type, truncated or trailing data.
    Packet,
    /// Content has a different request kind than the requested operation.
    Kind,
    /// Upstream request-ID serialization refused the content.
    RequestId,
}

/// Supported original ingress content; queries are deliberately outside this API.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "request_type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Content {
    /// Replicated call content. Method authorization and replay policy are external.
    Call {
        /// Exact optional nonce, distinguishing absent from empty.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            serialize_with = "serde_bytes::serialize",
            deserialize_with = "wire::optional_bytes"
        )]
        nonce: Option<Vec<u8>>,
        /// Caller-supplied expiry in nanoseconds; no freshness claim.
        ingress_expiry: u64,
        /// Canonical sender identity.
        #[serde(deserialize_with = "wire::principal")]
        sender: Principal,
        /// Canonical destination identity.
        #[serde(deserialize_with = "wire::principal")]
        canister_id: Principal,
        /// Exact method text.
        method_name: String,
        /// Exact argument bytes.
        #[serde(
            serialize_with = "serde_bytes::serialize",
            deserialize_with = "wire::bytes"
        )]
        arg: Vec<u8>,
        /// Presence remains visible for caller-owned refusal or verification.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "wire::optional_map"
        )]
        sender_info: Option<SenderInfo>,
    },
    /// Original status lookup content. Path authorization remains external.
    ReadState {
        /// Caller-supplied expiry in nanoseconds.
        ingress_expiry: u64,
        /// Canonical sender identity.
        #[serde(deserialize_with = "wire::principal")]
        sender: Principal,
        /// Exact nested path labels; only CBOR byte strings are admitted.
        #[serde(
            serialize_with = "wire::serialize_paths",
            deserialize_with = "wire::paths"
        )]
        paths: Vec<Vec<Vec<u8>>>,
    },
}
/// Canister-certified sender information, still wholly unverified.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SenderInfo {
    /// Exact supplied information.
    #[serde(
        serialize_with = "serde_bytes::serialize",
        deserialize_with = "wire::bytes"
    )]
    pub info: Vec<u8>,
    /// Exact signer bytes; caller owns their interpretation.
    #[serde(
        serialize_with = "serde_bytes::serialize",
        deserialize_with = "wire::bytes"
    )]
    pub signer: Vec<u8>,
    /// Original signature bytes.
    #[serde(
        serialize_with = "serde_bytes::serialize",
        deserialize_with = "wire::bytes"
    )]
    pub sig: Vec<u8>,
}

pub(crate) fn decode<T: serde::de::DeserializeOwned>(
    bytes: &[u8],
    maximum: usize,
) -> Result<T, Error> {
    if bytes.len() > maximum {
        return Err(Error::ByteLimit);
    }
    let mut decoder = serde_cbor::Deserializer::from_slice(bytes);
    let value = wire::map(&mut decoder).map_err(|_| Error::Packet)?;
    decoder.end().map_err(|_| Error::Packet)?;
    Ok(value)
}

pub(crate) mod wire {
    use ic_platform_types::Principal;
    use serde::{
        Deserialize, Deserializer, Serialize, Serializer,
        de::{self, MapAccess, Visitor, value::MapAccessDeserializer},
    };
    use std::{fmt, marker::PhantomData};
    pub(crate) fn map<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<T, D::Error> {
        struct Map<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for Map<T> {
            type Value = T;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("CBOR map")
            }

            fn visit_map<M: MapAccess<'de>>(self, m: M) -> Result<T, M::Error> {
                T::deserialize(MapAccessDeserializer::new(m))
            }
        }
        d.deserialize_map(Map(PhantomData))
    }

    pub(crate) fn optional_map<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
        d: D,
    ) -> Result<Option<T>, D::Error> {
        map(d).map(Some)
    }

    pub(crate) fn bytes<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        struct Bytes;
        impl Visitor<'_> for Bytes {
            type Value = Vec<u8>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("CBOR byte string")
            }

            fn visit_bytes<E: de::Error>(self, bytes: &[u8]) -> Result<Self::Value, E> {
                Ok(bytes.to_vec())
            }

            fn visit_byte_buf<E: de::Error>(self, bytes: Vec<u8>) -> Result<Self::Value, E> {
                Ok(bytes)
            }
        }
        d.deserialize_any(Bytes)
    }

    pub(crate) fn optional_bytes<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Option<Vec<u8>>, D::Error> {
        bytes(d).map(Some)
    }

    pub(crate) fn principal<'de, D: Deserializer<'de>>(d: D) -> Result<Principal, D::Error> {
        Principal::try_from_slice(&bytes(d)?).map_err(de::Error::custom)
    }
    #[derive(Deserialize)]
    #[serde(transparent)]
    struct Bytes(#[serde(deserialize_with = "bytes")] Vec<u8>);
    pub(crate) fn paths<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Vec<Vec<u8>>>, D::Error> {
        Vec::<Vec<Bytes>>::deserialize(d).map(|paths| {
            paths
                .into_iter()
                .map(|p| p.into_iter().map(|b| b.0).collect())
                .collect()
        })
    }

    pub(crate) fn serialize_paths<S: Serializer>(
        paths: &[Vec<Vec<u8>>],
        s: S,
    ) -> Result<S::Ok, S::Error> {
        paths
            .iter()
            .map(|path| {
                path.iter()
                    .map(|bytes| serde_bytes::Bytes::new(bytes))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
            .serialize(s)
    }
}
