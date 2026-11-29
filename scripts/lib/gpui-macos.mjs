// Keep the registry cache immutable; prepare the pinned macOS backends under target/.
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { resolve } from 'node:path';
import { root } from './paths.mjs';
import { run } from './run.mjs';

const target = resolve(root, process.env.CARGO_TARGET_DIR || 'target');
mkdirSync(target, { recursive: true });
const crates = [
  {
    name: 'gpui-pre-macos',
    version: '0.3.11',
    checksum: 'd7410cfdaa1fa55a414346cc492d18ce340e3a8b6d0ac3213b984ed690c82b92',
    patch: 'gpui-pre-macos-0.3.11-stable-map-or-default.patch',
  },
  {
    name: 'gpui-fast-macos',
    version: '0.1.13',
    checksum: 'd809f618f836aff7fc654c00c3f6e64d41abd83713140998dd83e8ad6906b1e9',
    patch: 'gpui-fast-macos-0.1.13-stable-map-or-default.patch',
  },
];

function backend(spec) {
  const patch = resolve(root, 'patches', spec.patch);
  const digest = createHash('sha256').update(readFileSync(patch)).digest('hex');
  return {
    ...spec,
    patch,
    digest,
    directory: resolve(realpathSync(target), `patched-dependencies/${spec.name}-${spec.version}-${digest.slice(0, 12)}`),
  };
}

export const preMacos = backend(crates[0]).directory;
export const fastMacos = backend(crates[1]).directory;

export async function prepareMacosBackends() {
  for (const spec of crates) {
    const prepared = backend(spec);
    const stamp = resolve(prepared.directory, '.pero-patch');
    if (existsSync(stamp) && readFileSync(stamp, 'utf8') === prepared.digest) continue;
    const name = `${spec.name}-${spec.version}.crate`;
    const cache = resolve(process.env.CARGO_HOME || resolve(homedir(), '.cargo'), 'registry/cache');
    const cached = existsSync(cache) && readdirSync(cache)
      .map(directory => resolve(cache, directory, name)).find(path => existsSync(path));
    let archive;
    if (cached) archive = readFileSync(cached);
    else {
      const response = await fetch(`https://static.crates.io/crates/${spec.name}/${name}`);
      if (!response.ok) throw new Error(`Cannot fetch ${name}: ${response.status}`);
      archive = Buffer.from(await response.arrayBuffer());
    }
    if (createHash('sha256').update(archive).digest('hex') !== spec.checksum) {
      throw new Error(`${name} does not match the pinned crates.io checksum`);
    }
    rmSync(prepared.directory, { recursive: true, force: true });
    mkdirSync(prepared.directory, { recursive: true });
    writeFileSync(resolve(prepared.directory, name), archive);
    await run('tar', ['-xzf', name, '--strip-components=1'], { cwd: prepared.directory });
    const patchLf = resolve(prepared.directory, '.pero-patch.patch');
    writeFileSync(patchLf, readFileSync(prepared.patch, 'utf8').replace(/\r/g, ''));
    await run('git', ['apply', '--unsafe-paths', `--directory=${prepared.directory}`, patchLf]);
    writeFileSync(stamp, prepared.digest);
  }
}
