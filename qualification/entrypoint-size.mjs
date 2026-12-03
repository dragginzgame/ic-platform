// Measure matched generated exports with one fixed Cargo and post-link recipe.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {copyFileSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync} from 'node:fs';
import {join, resolve} from 'node:path';

const root = process.cwd();
const parent = resolve('target/entrypoint-size');
mkdirSync(parent, {recursive: true});
const output = mkdtempSync(join(parent, 'run-'));
const target = join(parent, 'build');
const optimizer = resolve('.tools/ic/bin/wasm-opt');
const run = (command, args, env = process.env) => execFileSync(command, args, {
  encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'], env,
}).trim();
run('bash', ['vendor/toko-tooling/scripts/dev/install-ic-tools.sh', '--consumer', root,
  '--pins', resolve('vendor/toko-tooling/ci/ic-tools.tsv'), '--tool', 'icp', '--tool', 'wasm-opt', '--check']);
const version = run(optimizer, ['--version']);
const optimize = ['-Oz', '--enable-bulk-memory-opt'];
assert.match(version, /^wasm-opt version 133\b/);
const rust = run('rustc', ['-Vv']);
assert.match(rust, /^rustc 1\.100\.0 /);
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const profile = {
  CARGO_PROFILE_RELEASE_OPT_LEVEL: 'z',
  CARGO_PROFILE_RELEASE_LTO: 'fat',
  CARGO_PROFILE_RELEASE_CODEGEN_UNITS: '1',
  CARGO_PROFILE_RELEASE_PANIC: 'abort',
  CARGO_PROFILE_RELEASE_STRIP: 'true',
  CARGO_PROFILE_RELEASE_DEBUG: 'false',
  CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS: 'false',
  CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS: 'false',
  CARGO_PROFILE_RELEASE_INCREMENTAL: 'false',
};
const env = {...process.env, ...profile, CARGO_TARGET_DIR: target,
  RUSTFLAGS: '', CARGO_ENCODED_RUSTFLAGS: '', RUSTC_WRAPPER: '', RUSTC_WORKSPACE_WRAPPER: ''};
const manifest = 'qualification/Cargo.toml';
const build = ['rustc', '--locked', '--manifest-path', manifest, '-p', 'runtime-exports',
  '--example', 'entrypoint-size', '--release', '--target', 'wasm32-unknown-unknown'];

function size(bytes) {
  let offset = 8;
  const integer = () => {
    let value = 0, scale = 1, byte;
    do {
      byte = bytes[offset++];
      value += (byte & 0x7f) * scale;
      scale *= 128;
    } while (byte & 0x80);
    return value;
  };
  let code = 0, functions = 0;
  while (offset < bytes.length) {
    const id = bytes[offset++];
    const length = integer();
    const end = offset + length;
    if (id === 10) {
      code = length;
      functions = integer();
    }
    offset = end;
  }
  assert.equal(offset, bytes.length);
  return {module_bytes: bytes.length, code_bytes: code, defined_functions: functions, sha256: hash(bytes)};
}

function exercise(module, expected, mode, equal) {
  assert.deepEqual(WebAssembly.Module.exports(module).filter(e => e.kind === 'function').map(e => e.name).sort(), expected);
  for (const [index, name] of expected.entries()) {
    let instance;
    const events = [];
    const bytesAt = (ptr, size) => new Uint8Array(instance.exports.memory.buffer, ptr >>> 0, size);
    const ic0 = {
      in_replicated_execution: () => mode === 'query' ? 0 : 1,
      time() {
        events.push('guard');
        return 1n;
      },
      msg_arg_data_size() {
        events.push('size');
        return 1;
      },
      msg_arg_data_copy(ptr, offset, size) {
        assert.equal(offset, 0);
        assert.equal(size, 1);
        bytesAt(ptr, size)[0] = 31;
        events.push('copy');
      },
      msg_reply_data_append(ptr, size) {
        assert.deepEqual([...bytesAt(ptr, size)], [31 + (equal ? 0 : index)]);
        events.push('append');
      },
      msg_reply() { events.push('reply'); },
      trap() { throw Error('unexpected probe trap'); },
    };
    instance = new WebAssembly.Instance(module, {ic0});
    assert.equal(instance.exports[name](), undefined);
    assert.deepEqual(events, ['guard', 'size', 'copy', 'append', 'reply']);
  }
}

function experiment(mode, exports, equal = false, names = false) {
  const label = `${mode}-${exports}${equal ? '-equal' : ''}${names ? '-names' : ''}`;
  const suffixes = Array.from({length: exports}, (_, i) => `probe_${String(i).padStart(2, '0')}`);
  const cfg = exports ? ['--cfg', 'entrypoint_probe', '--cfg', `entrypoint_probe_mode="${mode}"`,
    ...suffixes.flatMap(name => ['--cfg', `entrypoint_probe_export="${name}"`])] : [];
  if (equal) cfg.push('--cfg', 'entrypoint_probe_equal');
  run('cargo', [...build, '--', ...cfg], names ? {...env, CARGO_PROFILE_RELEASE_STRIP: 'none'} : env);
  const raw = join(output, `${label}.raw.wasm`);
  const wasm = join(output, `${label}.wasm`);
  copyFileSync(join(target, 'wasm32-unknown-unknown', 'release', 'examples', 'entrypoint_size.wasm'), raw);
  run(optimizer, [raw, ...optimize, ...(names ? ['-g'] : []), '-o', wasm]);
  const bytes = readFileSync(wasm);
  const module = new WebAssembly.Module(bytes);
  exercise(module, suffixes.map(name => `canister_${mode === 'query' ? 'query' : 'update'} ${name}`), mode, equal);
  if (exports === 16) run(optimizer, [wasm, '--enable-bulk-memory-opt', '--emit-text', '-o', join(output, `${label}.wat`)]);
  const result = {mode, exports, equal, names, raw: size(readFileSync(raw)), optimized: size(bytes)};
  console.log(JSON.stringify(result));
  return result;
}

console.log(`Evidence: ${output}`);
const results = [experiment('baseline', 0)];
for (const mode of ['query', 'sync', 'async']) {
  for (const count of [1, 2, 4, 8, 16]) results.push(experiment(mode, count));
  results.push(experiment(mode, 16, true), experiment(mode, 16, false, true));
}
const files = ['Cargo.toml', manifest, 'qualification/Cargo.lock', 'qualification/runtime-exports/Cargo.toml',
  'qualification/runtime-exports/examples/entrypoint-size.rs', 'qualification/entrypoint-size.mjs'];
const evidence = {source: run('git', ['rev-parse', 'HEAD']), rust, optimizer: version, node: process.version,
  productChanges: run('git', ['status', '--porcelain', '--', 'crates']),
  profile, optimize, inputs: Object.fromEntries(files.map(path => [path, hash(readFileSync(path))])), results};
writeFileSync(join(output, 'measurements.json'), JSON.stringify(evidence, null, 2) + '\n');
