//! Bounded NNS Governance public neuron observations for the `list_neurons` query.

use crate::candid::{
    self, Decode, Error, Limits, Reader, Schema,
    encode::{Encode, Writer},
    projection::{absent, projection},
};
pub use crate::{candid::encode::EncodeError, neuron::DissolveState};
use ic_platform_types::Principal;
use serde::{Deserialize, Serialize};

/// Encode a request for the full public neuron with the given numeric ID.
/// Caller-readable neurons are excluded from selection.
/// # Errors
/// Refuses output exceeding the inclusive byte bound or an allocation failure.
pub fn encode_list_neurons(id: u64, maximum_bytes: usize) -> Result<Vec<u8>, EncodeError> {
    projection! {
        encoding ListNeurons {
            1375508044 => include_public_neurons_in_full_neurons: Option<bool>,
            2024218412 => neuron_ids: [u64; 1],
            3639893594 => include_neurons_readable_by_caller: bool,
        }
    }

    ListNeurons {
        include_public_neurons_in_full_neurons: Some(true),
        neuron_ids: [id],
        include_neurons_readable_by_caller: false,
    }
    .encode(maximum_bytes)
}

projection! {
    /// Numeric NNS neuron identifier.
    NeuronId {
        /// Exact value returned by governance.
        23515 => id: u64 [required],
    }
}

projection! {
    /// Selected fields from a returned full neuron.
    Neuron {
        /// Returned ID, if supplied.
        23515 => id: Option<NeuronId> [strict_optional],
        /// Controller, if supplied.
        79599772 => controller: Option<Principal> [strict_optional],
        /// Cached stake in e8s.
        1257408332 => cached_neuron_stake_e8s: u64 [required],
        /// Creation time in seconds since the Unix epoch.
        1392680831 => created_timestamp_seconds: u64 [required],
        /// Hot keys in wire order.
        2680861478 => hot_keys: Vec<Principal> [required],
        /// Delay or absolute dissolution time, if supplied.
        3084775299 => dissolve_state: Option<DissolveState> [strict_optional],
    }
}

projection! {
    /// Full neuron records returned by governance.
    ListNeuronsResponse {
        /// All returned records in wire order. Consumers check the requested ID and authority.
        1488793264 => full_neurons: Vec<Neuron> [required],
    }
}

/// Decode one complete response under explicit resource limits. An empty list is valid.
/// # Errors
/// Refuses malformed, incompatible, trailing or over-budget input.
pub fn decode_list_neurons(bytes: &[u8], limits: Limits) -> Result<ListNeuronsResponse, Error> {
    candid::decode(bytes, limits)
}
