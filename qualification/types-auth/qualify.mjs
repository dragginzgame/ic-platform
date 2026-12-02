// Materialize an unchanged pinned real consumer against a Cargo-produced archive.
// Only disposable validation inputs live below target/; no sibling is modified.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve, dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

import {digest, freezeConsumer, patchCargoSources, verifyCargoSources} from '../consumer-source.mjs';
const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const source = resolve(process.env.AUTH_SOURCE ?? resolve(root, '../ic-auth'));
const revision = '5c242bdda39e4b4a6acef560ab6b479ba7b615d2';
const run = (command, args, cwd = root) => {
  const result = spawnSync(command, args, { cwd, encoding: 'utf8', timeout: 300000,
    maxBuffer: 16 * 1024 * 1024, env: { ...process.env,
      CARGO_TARGET_DIR: resolve(cwd, 'target'), RUSTFLAGS: '', CARGO_ENCODED_RUSTFLAGS: '',
      RUSTC_WRAPPER: '', RUSTC_WORKSPACE_WRAPPER: '', CARGO_PROFILE_RELEASE_OPT_LEVEL: '3',
      CARGO_PROFILE_RELEASE_LTO: 'false', CARGO_PROFILE_RELEASE_CODEGEN_UNITS: '16',
      CARGO_PROFILE_RELEASE_DEBUG: 'false', CARGO_PROFILE_RELEASE_STRIP: 'none',
      CARGO_PROFILE_RELEASE_PANIC: 'unwind', CARGO_PROFILE_RELEASE_INCREMENTAL: 'false',
      CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS: 'false', CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS: 'false' } });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`${command} ${args.join(' ')} failed (${result.status})\n${result.stdout}\n${result.stderr}`);
  if (result.stderr) process.stderr.write(result.stderr);
  return result.stdout;
};
const metadata = JSON.parse(run('cargo', ['metadata', '--locked', '--no-deps', '--format-version', '1']));
const product = metadata.packages.find(p => p.name === 'ic-platform-types');
assert(product);
const {output, workspace, sourceSha256} = freezeConsumer('types-auth', source, revision);
const auth = 'ic-auth-protocol-types';
const authPackage = join(workspace, 'crates', auth);
const tree = run('git', ['rev-parse', `${revision}:crates/${auth}`], source).trim();
run('cargo', ['package', '--locked', '-p', 'ic-platform-types']);
const archive = join(root, 'target', 'package', `ic-platform-types-${product.version}.crate`);
run('tar', ['-xf', archive, '-C', output]);
const extracted = join(output, `ic-platform-types-${product.version}`);
const extractedManifest = join(extracted, 'Cargo.toml');
// Keep the extracted manifest independent of enclosing workspace discovery.
appendFileSync(extractedManifest, '\n[workspace]\n');

const candidate = {'ic-platform-types': extracted};
patchCargoSources(workspace, candidate);
const consumerLock = join(workspace, 'Cargo.lock');
const originalConsumerLock = digest(consumerLock);
run('cargo', ['update', '-p', 'ic-platform-types'], workspace);

const witness = join(output, 'witness');
mkdirSync(witness);
patchCargoSources(witness, candidate);
writeFileSync(join(witness, 'Cargo.toml'), `[package]
name = "types-auth-boundary"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
ic-auth-protocol-types = { path = ${JSON.stringify(authPackage)} }
ic-platform-types = { path = ${JSON.stringify(extracted)}, default-features = false }

[features]
principal-self-authenticating = ["ic-auth-protocol-types/principal-self-authenticating"]

[[bin]]
name = "types-boundary"
path = ${JSON.stringify(join(root, 'qualification', 'types-auth', 'tests.rs'))}
`);
for (const target of [[], ['--target', 'wasm32-unknown-unknown']]) {
  run('cargo', ['clippy', '--locked', '--manifest-path', `${extracted}/Cargo.toml`,
    '--all-features', '--all-targets', ...target, '--', '-D', 'warnings'], output);
}
run('cargo', ['test', '--locked', '--manifest-path', `${extracted}/Cargo.toml`, '--all-features'], output);
// Keep the Auth workspace intact and test the independently owned crossing
// from a separate package using the same extracted Types package.
run('cargo', ['generate-lockfile'], witness);
const expected = {'ic-platform-types': extractedManifest, [auth]: join(authPackage, 'Cargo.toml')};
for (const directory of [workspace, witness]) {
  const {packages} = JSON.parse(run('cargo', ['metadata', '--locked', '--format-version', '1'], directory));
  const versions = verifyCargoSources(packages, expected, 'candidate');
  assert.equal(versions['ic-platform-types'], product.version);
}
const results = [];
for (const feature of [false, true]) {
  const flags = feature ? ['--features', 'principal-self-authenticating'] : [];
  for (const target of [[], ['--target', 'wasm32-unknown-unknown']]) {
    run('cargo', ['clippy', '--locked', '-p', auth, '--lib', ...flags, ...target,
      '--', '-D', 'warnings'], workspace);
    run('cargo', ['clippy', '--locked', '--bin', 'types-boundary', ...flags, ...target,
      '--', '-D', 'warnings'], witness);
  }
  run('cargo', ['run', '--locked', '--bin', 'types-boundary', ...flags], witness);
  run('cargo', ['build', '--locked', '--bin', 'types-boundary',
    '--release', '--target', 'wasm32-unknown-unknown', ...flags], witness);
  const wasm = join(witness, 'target', 'wasm32-unknown-unknown', 'release', 'types-boundary.wasm');
  const module = new WebAssembly.Module(readFileSync(wasm));
  assert.deepEqual(WebAssembly.Module.imports(module), []);
  assert.equal(new WebAssembly.Instance(module).exports.main(0, 0), 0);
  results.push({feature, wasm_sha256: digest(wasm)});
}
const evidence = {source: revision, sourceSha256, consumer_tree: tree, types: product.version,
  archive_sha256: digest(archive), originalConsumerLock, consumerLock: digest(consumerLock),
  witnessLock: digest(join(witness, 'Cargo.lock')),
  rust: run('rustc', ['-V']).trim(), node: process.version, results};
writeFileSync(join(output, 'evidence.json'), JSON.stringify(evidence, null, 2) + '\n');
console.log(JSON.stringify(evidence, null, 2));
