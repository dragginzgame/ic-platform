// Exercise unmodified Auth callers against the local candidate cohort.
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdirSync, mkdtempSync, readFileSync, writeFileSync} from 'node:fs';
import {join, resolve} from 'node:path';

const revision = '3288794ef5db60e150a2c82f5efc81af294c4186';
const root = process.cwd();
const source = resolve(process.env.AUTH_SOURCE ?? '../ic-auth');
const mode = process.argv[2];
assert(['crypto', 'installed'].includes(mode), 'select crypto or installed');
if (mode === 'installed') {
  assert(process.env.POCKET_IC_SERVER_URL, 'run through make qualify-auth-runtime');
}

const evidenceRoot = join(root, 'target', 'auth-consumer');
mkdirSync(evidenceRoot, {recursive: true});
const output = mkdtempSync(join(evidenceRoot, `${mode}-`));
const workspace = join(output, 'auth');
const archive = join(output, 'auth.tar');
const env = {...process.env, CARGO_TARGET_DIR: join(evidenceRoot, 'build')};

function run(command, args, {cwd = workspace, capture = false} = {}) {
  const result = spawnSync(command, args, {
    cwd, env, encoding: 'utf8', stdio: capture ? ['ignore', 'pipe', 'inherit'] : 'inherit',
    maxBuffer: 32 * 1024 * 1024,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${command} ${args.join(' ')} failed`);
  return result.stdout?.trim();
}

function cargo(args, options) {
  return run('cargo', args, options);
}

function hash(file) {
  return createHash('sha256').update(readFileSync(file)).digest('hex');
}

mkdirSync(workspace);
run('git', ['archive', `--output=${archive}`, revision], {cwd: source});
run('tar', ['-xf', archive]);
console.log(`Auth source ${revision}: ${output}`);

const direct = ['ic-platform', 'ic-platform-types', 'ic-platform-runtime'];
const runtime = ['ic-platform-runtime', 'ic-platform-macros', 'ic-platform-runtime-guard'];
const candidates = [...direct.slice(0, 2), 'ic-platform-protocol', ...runtime];
mkdirSync(join(workspace, '.cargo'), {recursive: true});
const config = join(workspace, '.cargo', 'config.toml');
writeFileSync(config, '[patch.crates-io]\n' + direct.map(name =>
  `${name} = { path = ${JSON.stringify(join(root, 'crates', name))} }\n`).join(''));

function selectCandidates(manifest) {
  const args = ['--manifest-path', manifest];
  const lock = join(workspace, manifest.replace(/Cargo\.toml$/, 'Cargo.lock'));
  const publishedLock = hash(lock);
  const contents = readFileSync(lock, 'utf8');
  const selected = candidates.filter(name => contents.includes(`\nname = "${name}"\n`));
  cargo(['update', ...args, ...selected.flatMap(name => ['-p', name])]);
  const {packages} = JSON.parse(cargo(['metadata', ...args, '--locked', '--all-features', '--format-version=1'], {capture: true}));
  assert(!packages.some(pkg => pkg.name === 'ic-agent'), 'unexpected Agent dependency');
  const resolved = {};
  for (const name of candidates.filter(name => packages.some(pkg => pkg.name === name))) {
    const matches = packages.filter(pkg => pkg.name === name);
    assert.equal(matches.length, 1, `one canonical ${name}`);
    const [pkg] = matches;
    assert.equal(pkg.source, null, `local source for ${name}`);
    assert.equal(pkg.manifest_path, join(root, 'crates', name, 'Cargo.toml'));
    resolved[name] = pkg.version;
  }
  for (const name of mode === 'installed' ? [...direct.slice(0, 2), ...runtime] : direct.slice(0, 2)) {
    assert(resolved[name], `missing candidate ${name}`);
  }
  return {publishedLock, candidateLock: hash(lock), resolved};
}

const locks = {};
if (mode === 'crypto') {
  locks.product = selectCandidates('Cargo.toml');
  locks.qualification = selectCandidates('qualification/Cargo.toml');
  const features = ['--locked', '-p', 'ic-auth', '--features', 'ed25519-verification,certified-verification'];
  run('node', ['crates/ic-auth/tests/verify-ed25519-fixture.mjs']);
  run('node', ['qualification/ic-auth-certified-conformance/tests/verify-root-fixture.mjs']);
  cargo(['clippy', ...features, '--lib', '--', '-D', 'warnings']);
  cargo(['test', ...features, '--test', 'verification']);
  cargo(['check', ...features, '--lib', '--target', 'wasm32-unknown-unknown']);
  const certified = ['--locked', '--manifest-path', 'qualification/Cargo.toml',
    '-p', 'ic-auth-certified-conformance', '--features', 'ed25519-comparison'];
  cargo(['test', ...certified, '--tests']);
  cargo(['clippy', ...certified, '--test', 'root_delegation', '--', '-D', 'warnings']);
} else {
  locks.qualification = selectCandidates('qualification/Cargo.toml');
  const args = ['--locked', '--manifest-path', 'qualification/Cargo.toml'];
  const vectors = join(workspace, 'qualification', 'target', 'host-vectors', 'memory.tsv');
  mkdirSync(resolve(vectors, '..'), {recursive: true});
  writeFileSync(vectors, run('node', ['crates/ic-auth/tests/verify-memory-fixtures.mjs', '--host'],
    {capture: true}) + '\n');
  env.AUTH_HOST_CARGO = run('rustup', ['which', 'cargo'], {capture: true});
  env.AUTH_HOST_RUSTC = run('rustup', ['which', 'rustc'], {capture: true});
  env.AUTH_HOST_PACKAGE_ID = cargo(['pkgid', ...args, '-p', 'ic-auth-host-fixture'], {capture: true});
  env.AUTH_HOST_VECTORS = vectors;
  // Keep the acceptance cases for rollback, bounded callbacks, revocation and
  // loss of volatile authority across a stopped upgrade.
  const cases = [
    'installed::traps_restore_issuer_leaf_and_system_root_then_original_completion_verifies',
    'installed::actual_time_revocation_and_upgrade_loss_never_publish_or_recreate_authority',
    'installed::receiver::receiver_transactions_restore_auth_and_application_but_normal_refusals_charge',
    'installed::receiver::receiver_upgrade_loss_cannot_reenroll_or_confirm_unknown_logout',
    'installed::enrollment::installed_authority_binds_replies_and_revocation_commits_with_receiver_metadata',
  ];
  const tests = cargo(['test', ...args, '-p', 'ic-auth-host-conformance', '--test', 'installed',
    '--', '--ignored', '--exact', ...cases], {capture: true});
  console.log(tests);
  for (const name of cases) {
    assert(tests.split('\n').includes(`test ${name} ... ok`), `missing installed result for ${name}`);
  }
  writeFileSync(join(output, 'installed.log'), tests + '\n');
}

writeFileSync(join(output, 'verified.json'), JSON.stringify({
  revision, mode, archiveSha256: hash(archive), candidateConfigSha256: hash(config), locks, status: 'passed',
}, null, 2) + '\n');
