// Qualify the current Query callers and their independently usable package.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {appendFileSync, mkdirSync, readFileSync, writeFileSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {digest, freezeConsumer, patchCargoSources, verifyCargoSources} from './consumer-source.mjs';

const revision = 'ff68988c36bf7624a4cb70ecaa1cd7e49ff10af0';
const cohort = process.env.QUERY_COHORT ?? 'registry';
assert(['registry', 'candidate'].includes(cohort), 'unknown Query qualification cohort');
const root = process.cwd();
const source = resolve(process.env.QUERY_SOURCE ?? '../ic-query');
const {output, workspace, target, sourceSha256} = freezeConsumer('query-hard-cut', source, revision);
const paths = Object.fromEntries(['ic-platform', 'ic-platform-protocol', 'ic-platform-types']
  .map(name => [name, join(root, 'crates', name)]));
const topology = 'ic-query-topology';
const cli = 'ic-query-cli';
const selected = ['--locked', '-p', topology, '-p', cli];

function run(command, args, cwd = workspace) {
  return execFileSync(command, args, {
    cwd, encoding: 'utf8', maxBuffer: 32 * 1024 * 1024, stdio: ['ignore', 'pipe', 'inherit'],
    env: {...process.env, CARGO_TARGET_DIR: target},
  });
}

const lock = join(workspace, 'Cargo.lock');
const originalLock = digest(lock);
if (cohort === 'candidate') {
  patchCargoSources(workspace, paths);
  run('cargo', ['update', ...Object.keys(paths).flatMap(name => ['-p', name])]);
}
const {packages} = JSON.parse(run('cargo', ['metadata', '--locked', '--format-version=1']));
const versions = verifyCargoSources(packages,
  Object.fromEntries(Object.entries(paths).map(([name, path]) => [name, join(path, 'Cargo.toml')])), cohort);
assert(!packages.some(p => ['ic-agent', 'engine-view-consumer'].includes(p.name)));
for (const name of [topology, cli]) {
  assert(!packages.find(p => p.name === name).dependencies.some(d => d.name === 'candid'));
}
const tests = run('cargo', ['test', ...selected]);
console.log(tests);
writeFileSync(join(output, 'query-tests.log'), tests);
run('cargo', ['clippy', ...selected, '--all-targets', '--', '-D', 'warnings']);

const archives = {};
if (cohort === 'registry') {
  run('cargo', ['package', '--locked', '--no-verify', '-p', topology, '-p', cli]);
  const destination = join(output, 'archives');
  mkdirSync(destination);
  for (const name of [topology, cli]) {
    const {version} = packages.find(p => p.name === name);
    const stem = `${name}-${version}`;
    const archive = join(target, 'package', `${stem}.crate`);
    const paths = run('tar', ['-tzf', archive]).split('\n');
    assert(!paths.some(path => path.includes('engine-view-consumer')));
    run('tar', ['-xzf', archive, '-C', destination]);
    const directory = join(destination, stem);
    const manifest = join(directory, 'Cargo.toml');
    assert(!/^path\s*=\s*"(?:\/|\.\.)/m.test(readFileSync(manifest, 'utf8')));
    archives[name] = {version, sha256: digest(archive)};
    if (name === topology) {
      assert(paths.includes(`${stem}/src/tests/corpus-v1.json`));
      assert(paths.includes(`${stem}/src/tests/mod.rs`));
      assert.equal(digest(join(directory, 'src', 'tests', 'corpus-v1.json')),
        digest(join(root, 'qualification', 'query-hard-cut', 'portable', 'corpus-v1.json')));
      appendFileSync(manifest, '\n[workspace]\n');
      const packagedTests = run('cargo', ['test', '--locked'], directory);
      console.log(packagedTests);
      writeFileSync(join(output, 'topology-archive-tests.log'), packagedTests);
      run('cargo', ['clippy', '--locked', '--all-targets', '--', '-D', 'warnings'], directory);
    }
  }
  assert.equal(digest(lock), originalLock);
}

const evidence = {revision, sourceSha256, cohort, versions, originalLock, lockSha256: digest(lock),
  archives, status: 'passed'};
writeFileSync(join(output, 'verified.json'), JSON.stringify(evidence, null, 2) + '\n');
