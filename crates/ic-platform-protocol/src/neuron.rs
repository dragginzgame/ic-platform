//! Dissolve state shared by the NNS and SNS governance interfaces.

use crate::candid::{Decode, Error, Reader, Schema, projection::projection};
use serde::{Deserialize, Serialize};

projection! {
    ///
    /// DissolveState
    /// Distinct delay versus absolute dissolve time.
    ///

    enum DissolveState {
        /// Raw delay in seconds.
        1620537965 => DissolveDelaySeconds(u64),
        /// Raw absolute timestamp in seconds.
        4238420994 => WhenDissolvedTimestampSeconds(u64),
    }
}
