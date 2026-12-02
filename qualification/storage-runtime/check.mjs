// Compile Storage's current synchronous Wasm callers against local Runtime.
import {execFileSync} from 'node:child_process';
import {writeFileSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {digest, freezeConsumer, patchCargoSources, verifyCargoSources} from '../consumer-source.mjs';

const revision = 'a3ed78906b4bc290965244c5b0e88ce8a41e73bc';
const root = process.cwd();
const source = resolve(process.env.STORAGE_SOURCE ?? '../ic-storage');
const {output, workspace, target, sourceSha256} = freezeConsumer('storage-runtime', source, revision);
const name = 'ic-platform-runtime';
const runtime = join(root, 'crates', name);
const wasm = ['--target', 'wasm32-unknown-unknown'];
patchCargoSources(workspace, {[name]: runtime});

function cargo(args, capture = false) {
  return execFileSync('cargo', args, {
    cwd: workspace, encoding: 'utf8', maxBuffer: 32 * 1024 * 1024,
    env: {...process.env, CARGO_TARGET_DIR: target}, stdio: capture ? ['ignore', 'pipe', 'inherit'] : 'inherit',
  });
}

const locks = {};
for (const manifest of ['Cargo.toml', 'qualification/Cargo.toml']) {
  const args = ['--manifest-path', manifest];
  const lock = join(workspace, manifest.replace(/Cargo\.toml$/, 'Cargo.lock'));
  const original = digest(lock);
  cargo(['update', ...args, '-p', name]);
  const {packages} = JSON.parse(cargo(['metadata', ...args, '--locked',
    '--filter-platform', wasm[1], '--format-version=1'], true));
  const versions = verifyCargoSources(packages, {[name]: join(runtime, 'Cargo.toml')}, 'candidate');
  locks[manifest] = {original, selected: digest(lock), versions};
}

cargo(['clippy', '--locked', ...wasm, '-p', 'ic-storage', '--lib', '--', '-D', 'warnings']);
const fixture = ['--locked', '--manifest-path', 'qualification/Cargo.toml', ...wasm, '-p', 'storage-canister'];
cargo(['clippy', ...fixture, '--lib', '--examples', '--all-features', '--', '-D', 'warnings']);
cargo(['check', ...fixture, '--lib', '--examples']);
writeFileSync(join(output, 'verified.json'), JSON.stringify({revision, sourceSha256, locks,
  status: 'passed'}, null, 2) + '\n');
