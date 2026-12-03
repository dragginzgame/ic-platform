//! Minimal generated entrypoints for a matched Wasm size experiment.
#![expect(
    unexpected_cfgs,
    reason = "the measurement runner supplies the probe-only cfg selections"
)]
#![cfg(all(target_arch = "wasm32", entrypoint_probe))]

use candidate_runtime::{entrypoints::EndpointError, system};

fn admit() -> Result<(), ()> {
    if system::time() == 0 { Err(()) } else { Ok(()) }
}

fn decode(bytes: &[u8]) -> Result<u8, ()> {
    match bytes {
        [byte] => Ok(*byte),
        _ => Err(()),
    }
}

fn encode(byte: u8) -> Result<Vec<u8>, ()> {
    if byte == u8::MAX {
        Err(())
    } else {
        Ok(vec![byte])
    }
}

fn fail(_: EndpointError<(), (), ()>) -> ! {
    system::trap("size probe refused")
}

macro_rules! methods {
    ($(($handler:ident, $export:literal, $index:literal)),+ $(,)?) => {
        $(
            #[cfg(all(entrypoint_probe_export = $export, entrypoint_probe_mode = "query"))]
            #[candidate_runtime::query(
                runtime = candidate_runtime, name = $export, guard = admit,
                decode = decode, encode = encode, on_error = fail, max_bytes = 1
            )]
            fn $handler(byte: u8) -> u8 {
                byte.wrapping_add(if cfg!(entrypoint_probe_equal) { 0 } else { $index })
            }

            #[cfg(all(entrypoint_probe_export = $export, entrypoint_probe_mode = "sync"))]
            #[candidate_runtime::update(
                runtime = candidate_runtime, name = $export, guard = admit,
                decode = decode, encode = encode, on_error = fail, max_bytes = 1
            )]
            fn $handler(byte: u8) -> u8 {
                byte.wrapping_add(if cfg!(entrypoint_probe_equal) { 0 } else { $index })
            }

            #[cfg(all(entrypoint_probe_export = $export, entrypoint_probe_mode = "async"))]
            #[candidate_runtime::update(
                runtime = candidate_runtime, name = $export, guard = admit,
                decode = decode, encode = encode, on_error = fail, max_bytes = 1
            )]
            async fn $handler(byte: u8) -> u8 {
                byte.wrapping_add(if cfg!(entrypoint_probe_equal) { 0 } else { $index })
            }
        )+
    };
}

methods!(
    (handler_00, "probe_00", 0),
    (handler_01, "probe_01", 1),
    (handler_02, "probe_02", 2),
    (handler_03, "probe_03", 3),
    (handler_04, "probe_04", 4),
    (handler_05, "probe_05", 5),
    (handler_06, "probe_06", 6),
    (handler_07, "probe_07", 7),
    (handler_08, "probe_08", 8),
    (handler_09, "probe_09", 9),
    (handler_10, "probe_10", 10),
    (handler_11, "probe_11", 11),
    (handler_12, "probe_12", 12),
    (handler_13, "probe_13", 13),
    (handler_14, "probe_14", 14),
    (handler_15, "probe_15", 15),
);
