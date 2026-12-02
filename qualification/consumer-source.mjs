import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdirSync, mkdtempSync, readFileSync, writeFileSync} from 'node:fs';
import {join} from 'node:path';

export function digest(file) {
  return createHash('sha256').update(readFileSync(file)).digest('hex');
}

export function freezeConsumer(suite, source, revision) {
  const parent = join(process.cwd(), 'target', suite);
  mkdirSync(parent, {recursive: true});
  const output = mkdtempSync(join(parent, 'run-'));
  const workspace = join(output, 'source');
  const archive = join(output, 'source.tar');
  const target = join(parent, 'build');
  mkdirSync(workspace);
  execFileSync('git', ['archive', `--output=${archive}`, revision], {cwd: source});
  execFileSync('tar', ['-xf', archive, '-C', workspace]);
  console.log(`Consumer source ${revision}: ${output}`);
  return {output, workspace, target, sourceSha256: digest(archive)};
}

export function patchCargoSources(workspace, paths) {
  mkdirSync(join(workspace, '.cargo'));
  writeFileSync(join(workspace, '.cargo', 'config.toml'), '[patch.crates-io]\n' +
    Object.entries(paths).map(([name, path]) => `${name} = { path = ${JSON.stringify(path)} }\n`).join(''));
}

export function verifyCargoSources(packages, expected, kind) {
  const versions = {};
  for (const [name, manifest] of Object.entries(expected)) {
    const matches = packages.filter(pkg => pkg.name === name);
    assert.equal(matches.length, 1, `one canonical ${name}`);
    const [pkg] = matches;
    if (kind === 'registry') {
      assert.equal(pkg.source, 'registry+https://github.com/rust-lang/crates.io-index', name);
    } else {
      assert.equal(pkg.source, null, name);
      assert.equal(pkg.manifest_path, manifest, name);
    }
    versions[name] = pkg.version;
  }
  return versions;
}
