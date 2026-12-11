import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { test } from 'node:test';

test('prepared GPUI and Kit survive a restore of pruned Cargo target directories', t => {
  const root = mkdtempSync(join(tmpdir(), 'pero-gpui-cache-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const write = (path, data) => {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), data);
  };
  for (const name of ['gpui-zed', 'paths']) {
    write(`scripts/lib/${name}.mjs`, readFileSync(new URL(`../lib/${name}.mjs`, import.meta.url)));
  }
  for (const name of [
    'gpui-zed-sync-window.patch', 'gpui-zed-x11-hidden-window.patch',
    'gpui-pre-web-0.3.14-ime.patch',
    'gpui-kit-0.11.0-zed-adapter.patch', 'gpui-kit-0.11.0-zed-native-view.patch',
    'gpui-pre-web-input-conduit.rs', 'gpui-pre-web-input-conduit.js',
  ]) write(`scripts/build/patches/${name}`, 'fixture\n');
  // Fake only the external checkout and patch commands; the staged filesystem
  // publications and the next process's warm reuse are real.
  write('scripts/lib/run.mjs', `
    import { appendFileSync, mkdirSync } from 'node:fs';
    import { join } from 'node:path';
    export async function run(command, args) {
      appendFileSync('commands', command + '\\n');
      if (command === 'bash') mkdirSync(join(args[1], 'crates/gpui_platform_web/src'), { recursive: true });
    }
  `);
  write('kit/Cargo.toml', ['gpui', 'gpui_macros', 'gpui_platform', 'gpui_web']
    .map(name => `${name} = { package = "gpui-pre", version = "=0.3.14" }\n`).join(''));
  write('prepare.mjs', `
    import assert from 'node:assert/strict';
    import { mkdirSync, readFileSync } from 'node:fs';
    import { basename, join, resolve } from 'node:path';
    import { officialKitPath, prepareOfficialKit, prepareZed, zed } from './scripts/lib/gpui-zed.mjs';
    const kit = resolve('kit');
    const output = officialKitPath(kit);
    if (process.argv[2] === 'first') {
      // Rust Cache leaves nested, nonempty directory shells without stamps.
      for (const path of [zed, output]) {
        mkdirSync(join('target', 'patched-dependencies', basename(path), 'crates', 'leftover'), { recursive: true });
      }
    }
    await prepareZed();
    await prepareOfficialKit(kit);
    assert.equal(readFileSync(join(zed, 'crates/gpui_platform_web/src/input_conduit.rs'), 'utf8'), 'fixture\\n');
    assert.match(readFileSync(join(output, 'Cargo.toml'), 'utf8'), /path = /);
  `);
  const prepare = (...args) => execFileSync(process.execPath, ['prepare.mjs', ...args], {
    cwd: root, stdio: 'pipe', env: { ...process.env, CARGO_TARGET_DIR: 'target' },
  });
  prepare('first');
  const coldCommands = readFileSync(join(root, 'commands'), 'utf8');
  assert.equal(coldCommands.split('\n').filter(line => line === 'bash').length, 1);
  prepare();
  assert.equal(readFileSync(join(root, 'commands'), 'utf8'), coldCommands, 'warm preparation reuses both staged trees');
});
