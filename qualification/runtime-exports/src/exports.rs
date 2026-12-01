use candidate_runtime::{
    entrypoints::{AdmissionError, EndpointError, Inspection, InspectionDecision},
    system,
};

// inspect
// Admit small echo ingress from a canister controller.
// limits : method name up to 4 bytes, request at most 4 bytes
#[candidate_runtime::inspect_message(runtime = candidate_runtime, max_method_bytes = 4)]
fn inspect(message: Inspection<'_>) -> InspectionDecision {
    if message.method_name() == "echo"
        && message.argument_size() <= 4
        && system::is_controller(&message.caller())
    {
        InspectionDecision::Accept
    } else {
        InspectionDecision::Reject
    }
}

// echo
// Reply with the admitted bytes.
// guard  : admit accepts every caller
// limits : request up to 4 bytes, reply echoes the admitted bytes
#[candidate_runtime::update(
    runtime = candidate_runtime,
    name = "echo",
    guard = admit,
    decode = decode,
    max_bytes = 4,
    on_error = fail,
    manual_reply
)]
async fn echo(input: Vec<u8>) {
    system::reply(&input).unwrap();
}

// probe
// Echo bytes on the inter-canister lane.
// limits : request up to 4 bytes, reply echoes the admitted bytes
#[candidate_runtime::update(
    runtime = candidate_runtime,
    name = "probe",
    guard = admit,
    decode = decode,
    max_bytes = 4,
    on_error = fail,
    encode = Ok::<Vec<u8>, u8>
)]
fn probe(input: Vec<u8>) -> Vec<u8> {
    input
}

struct Request {
    bytes: usize,
}

trait Contract {
    const REQUEST: Request;
}

struct FourBytes;

impl Contract for FourBytes {
    const REQUEST: Request = Request { bytes: 4 };
}

// bounded_query
// Observe guard, copy and decode ordering with the contract's request limit.
#[candidate_runtime::query(
    runtime = candidate_runtime, name = "bounded_query", guard = caller_guard,
    decode = traced_decode, max_bytes = <FourBytes as Contract>::REQUEST.bytes,
    on_error = fail_bounded, encode = Ok::<Vec<u8>, u8>
)]
fn bounded_query(input: Vec<u8>) -> Vec<u8> {
    input
}

// bounded_sync
// Check the same contract on the synchronous update path.
#[candidate_runtime::update(
    runtime = candidate_runtime, name = "bounded_sync", guard = caller_guard,
    decode = traced_decode, max_bytes = <FourBytes as Contract>::REQUEST.bytes,
    on_error = fail_bounded, encode = Ok::<Vec<u8>, u8>
)]
fn bounded_sync(input: Vec<u8>) -> Vec<u8> {
    input
}

// bounded_async
// Check the same contract on the asynchronous update path.
#[candidate_runtime::update(
    runtime = candidate_runtime, name = "bounded_async", guard = caller_guard,
    decode = traced_decode, max_bytes = <FourBytes as Contract>::REQUEST.bytes,
    on_error = fail_bounded, encode = Ok::<Vec<u8>, u8>
)]
async fn bounded_async(input: Vec<u8>) -> Vec<u8> {
    input
}

fn caller_guard() -> Result<(), u8> {
    if system::caller().as_slice() == [42, 2] {
        Ok(())
    } else {
        Err(7)
    }
}

fn traced_decode(bytes: &[u8]) -> Result<Vec<u8>, u8> {
    let _ = system::time();
    decode(bytes)
}

fn fail_bounded(error: EndpointError<u8, u8, u8>) -> ! {
    match error {
        EndpointError::Admission(AdmissionError::Guard(7)) => {}
        EndpointError::Admission(AdmissionError::Arguments(error)) => {
            assert_eq!((error.actual, error.maximum), (5, 4));
        }
        other => panic!("unexpected bounded admission error: {other:?}"),
    }
    // Mark entry into the error handler only after checking the refusal details.
    let _ = system::caller();
    panic!("bounded admission refused")
}

// denied
// Exercise unconditional refusal before handler execution.
// guard  : deny refuses all callers
// limits : request up to 4 bytes, no reply
#[candidate_runtime::update(
    runtime = candidate_runtime,
    name = "denied",
    guard = deny,
    decode = decode,
    max_bytes = 4,
    on_error = fail,
    manual_reply
)]
async fn denied(_input: Vec<u8>) {
    panic!("guard must refuse before handler")
}

// disabled
// Exercise removal of an export disabled by cfg.
// limits : request up to 4 bytes, no exported reply
#[candidate_runtime::update(
    runtime = candidate_runtime,
    name = "disabled",
    guard = missing,
    decode = missing,
    max_bytes = 4,
    on_error = missing,
    manual_reply
)]
#[cfg(any())]
async fn disabled(_input: Missing) {
    missing();
}

// conditional
// Exercise removal of an export disabled by cfg_attr.
// limits : request up to 4 bytes, no exported reply
#[candidate_runtime::update(
    runtime = candidate_runtime,
    name = "conditional",
    guard = missing,
    decode = missing,
    max_bytes = 4,
    on_error = missing,
    manual_reply
)]
#[cfg_attr(all(), cfg(any()))]
async fn conditional(_input: Missing) {
    missing();
}

/// Admit every caller to this qualification fixture.
fn admit() -> Result<(), u8> {
    Ok(())
}

/// Refuse every caller before decoding.
fn deny() -> Result<(), u8> {
    Err(7)
}

fn decode(bytes: &[u8]) -> Result<Vec<u8>, u8> {
    if bytes.first() == Some(&255) {
        Err(9)
    } else {
        Ok(bytes.to_vec())
    }
}

fn fail(error: impl core::fmt::Debug) -> ! {
    panic!("admission refused: {error:?}")
}
