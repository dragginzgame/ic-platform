//! Adapters for native envelope fields.
use super::SignedDelegation;
pub(super) use crate::ingress_content::wire::{bytes, map, optional_bytes, principal};
use ic_platform_types::Principal;
use serde::{Deserialize, Deserializer};

pub(super) fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

#[derive(Deserialize)]
#[serde(transparent)]
struct Id(#[serde(deserialize_with = "principal")] Principal);
#[derive(Deserialize)]
#[serde(transparent)]
struct DelegationMap(#[serde(deserialize_with = "map")] SignedDelegation);
pub(super) fn targets<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<Principal>>, D::Error> {
    Vec::<Id>::deserialize(d).map(|ids| Some(ids.into_iter().map(|id| id.0).collect()))
}

pub(super) fn delegations<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Option<Vec<SignedDelegation>>, D::Error> {
    Vec::<DelegationMap>::deserialize(d)
        .map(|entries| Some(entries.into_iter().map(|entry| entry.0).collect()))
}
