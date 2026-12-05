// The installed verifier may read its input, identity, time and instruction count and reply.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

const wasm = new WebAssembly.Module(readFileSync(process.argv[2]));
const allowed = ['msg_arg_data_copy', 'msg_arg_data_size', 'msg_caller_copy', 'msg_caller_size',
  'msg_reply', 'msg_reply_data_append', 'performance_counter', 'time'];
assert.deepEqual(WebAssembly.Module.imports(wasm).map(({module, kind, name}) =>
  [module, kind, name].join('/')).sort(), allowed.map(name => 'ic0/function/' + name));
