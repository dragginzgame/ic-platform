//! Status paths in a previously authenticated original-request certificate.
use crate::certificate::AuthenticatedCertificate;
use ic_certification::LookupResult;

/// Certified observation of exactly the original request. Absence and pruning
/// are not evidence of nonexecution and never authorize replacement submission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RequestStatus {
    /// Certified `received` state.
    Received,
    /// Certified `processing` state.
    Processing,
    /// Certified exact reply bytes.
    Replied(Vec<u8>),
    /// Certified rejection with raw numeric code and diagnostic text.
    Rejected {
        /// Raw source code.
        code: u64,
        /// Exact message.
        message: String,
        /// Optional exact source error code.
        error_code: Option<String>,
    },
    /// Certified terminal marker; reply has been pruned.
    Done,
    /// Certified absence of the selected request status.
    Unknown,
    /// The witness does not reveal the selected path.
    Unavailable,
}
pub(crate) enum StatusError {
    MissingPath,
    Packet,
}

pub(crate) fn request_status(
    evidence: &AuthenticatedCertificate<'_>,
    id: &[u8; 32],
) -> Result<RequestStatus, StatusError> {
    let tree = evidence.tree();
    let lookup =
        |name: &[u8]| tree.lookup_path([b"request_status".as_slice(), id.as_slice(), name]);
    let required = |name: &[u8]| match lookup(name) {
        LookupResult::Found(bytes) => Ok(bytes),
        _ => Err(StatusError::MissingPath),
    };
    let text = |name: &[u8]| {
        std::str::from_utf8(required(name)?)
            .map(str::to_owned)
            .map_err(|_| StatusError::Packet)
    };
    let status = match lookup(b"status") {
        LookupResult::Absent => RequestStatus::Unknown,
        LookupResult::Unknown => RequestStatus::Unavailable,
        LookupResult::Error => return Err(StatusError::Packet),
        LookupResult::Found(status) => match status {
            b"received" => RequestStatus::Received,
            b"processing" => RequestStatus::Processing,
            b"done" => RequestStatus::Done,
            b"replied" => RequestStatus::Replied(required(b"reply")?.to_vec()),
            b"rejected" => RequestStatus::Rejected {
                code: unsigned(required(b"reject_code")?)?,
                message: text(b"reject_message")?,
                error_code: match lookup(b"error_code") {
                    LookupResult::Absent => None,
                    LookupResult::Found(value) => Some(
                        std::str::from_utf8(value)
                            .map_err(|_| StatusError::Packet)?
                            .to_owned(),
                    ),
                    _ => return Err(StatusError::MissingPath),
                },
            },
            _ => return Err(StatusError::Packet),
        },
    };
    Ok(status)
}

fn unsigned(bytes: &[u8]) -> Result<u64, StatusError> {
    let mut value = 0;
    for (index, byte) in bytes.iter().copied().enumerate() {
        if index > 9 || (index == 9 && byte > 1) {
            return Err(StatusError::Packet);
        }
        value |= u64::from(byte & 127) << (index * 7);
        if byte & 128 == 0 {
            return if index + 1 == bytes.len() {
                Ok(value)
            } else {
                Err(StatusError::Packet)
            };
        }
    }
    Err(StatusError::Packet)
}
