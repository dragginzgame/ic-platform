(module
  (import "ic0" "msg_arg_data_size" (func $size (result i32)))
  (import "ic0" "msg_arg_data_copy" (func $copy (param i32 i32 i32)))
  (import "ic0" "msg_reply_data_append" (func $append (param i32 i32)))
  (import "ic0" "msg_reply" (func $reply))
  (import "ic0" "msg_reject" (func $reject (param i32 i32)))
  (memory 1)
  (global $request (mut i32) (i32.const 0))

  ;; Each slot holds the configured reply length, a reject flag, then the payload.
  (func (export "canister_update set_reply")
    (local $base i32) (local $length i32)
    (call $copy (i32.const 0) (i32.const 0) (i32.const 1))
    (local.set $base (select (i32.const 2304) (i32.const 256) (i32.load8_u (i32.const 0))))
    (local.set $length (i32.sub (call $size) (i32.const 2)))
    (i32.store (local.get $base) (local.get $length))
    (call $copy (i32.add (local.get $base) (i32.const 4)) (i32.const 1) (i32.add (local.get $length) (i32.const 1)))
    (call $reply))

  (func (export "canister_update icrc1_balance_of")
    (local $base i32) (local $payload i32)
    (global.set $request (call $size))
    (if (i32.gt_u (global.get $request) (i32.const 256)) (then unreachable))
    (call $copy (i32.const 0) (i32.const 0) (global.get $request))
    ;; A last subaccount byte of 42 selects the non-default fixture account.
    ;; The native driver independently decodes the captured account with Candid.
    (local.set $base (select (i32.const 2304) (i32.const 256)
      (i32.eq (i32.load8_u (i32.sub (global.get $request) (i32.const 1))) (i32.const 42))))
    (local.set $payload (i32.add (local.get $base) (i32.const 5)))
    (if (i32.load8_u (i32.add (local.get $base) (i32.const 4)))
      (then (call $reject (local.get $payload) (i32.load (local.get $base))))
      (else
        (call $append (local.get $payload) (i32.load (local.get $base)))
        (call $reply))))

  (func (export "canister_query captured")
    (call $append (i32.const 0) (global.get $request))
    (call $reply)))
