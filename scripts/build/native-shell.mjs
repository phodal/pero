// Build the bundled Research Workspace with the same NSH version as its AppView.
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { root } from '../lib/paths.mjs';
import { run } from '../lib/run.mjs';

if (process.platform !== 'darwin' || process.arch !== 'arm64') {
  throw new Error('The portable Native distribution requires macOS arm64.');
}
const version = '0.7.2';
const asset = 'nsh-macos-arm64.tar.gz';
const checksum = 'cac434767b137f0ba98e4bf609bcffa3daaa87f858c0036235a4be4a36986a42';
const directory = join(root, 'target', `nsh-${version}`);
const archive = join(directory, asset);
mkdirSync(directory, { recursive: true });
if (!existsSync(archive)) {
  const response = await fetch(`https://github.com/longbridge/nsh/releases/download/v${version}/${asset}`);
  if (!response.ok) throw new Error(`NSH download failed: ${response.status}`);
  writeFileSync(archive, Buffer.from(await response.arrayBuffer()));
}
if (createHash('sha256').update(readFileSync(archive)).digest('hex') !== checksum) {
  throw new Error('Pinned Native Shell archive checksum mismatch.');
}
await run('tar', ['-xzf', archive, '-C', directory]);
await run(process.execPath, ['clients/native-shell/prepare.mjs']);
await run(join(directory, 'nsh/bin/nsh'), ['build', 'clients/native-shell', '--release', '-o', 'clients/native-shell/.nsh/out']);
