#![deny(unsafe_code)]
fn guard() -> Result<(), u8> { Ok(()) }
fn decode(_: &[u8]) -> Result<(), u8> { Ok(()) }
fn encode(_: ()) -> Result<Vec<u8>, u8> { Ok(vec![]) }
fn fail<T: std::fmt::Debug>(error: T) -> ! { panic!("{error:?}") }
fn budget() -> usize { 8 }

#[candidate_runtime::query(
    runtime = candidate_runtime,
    guard = guard,
    decode = decode,
    max_bytes = budget(),
    on_error = fail,
    name = "bad",
    encode = encode
)]
fn bad((): ()) {}
