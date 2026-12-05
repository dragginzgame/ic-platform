//! Real generated IC update exports; only export attributes use the approved exception.

#[cfg(all(
    target_arch = "wasm32",
    not(any(
        feature = "replicated-call-reply",
        feature = "icp-ledger",
        feature = "principal-text",
        feature = "raw"
    ))
))]
mod exports;
#[cfg(all(target_arch = "wasm32", feature = "icp-ledger"))]
mod icp_ledger;
#[cfg(all(target_arch = "wasm32", feature = "principal-text"))]
mod principal_text;
#[cfg(all(target_arch = "wasm32", feature = "raw"))]
mod raw;
#[cfg(all(target_arch = "wasm32", feature = "replicated-call-reply"))]
mod replicated_call;
