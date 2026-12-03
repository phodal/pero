import { mkdirSync, renameSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { cargoArgs, ensureGpuiLock } from '../lib/cargo.mjs';
import { root } from '../lib/paths.mjs';
import { run } from '../lib/run.mjs';
await run(process.execPath, [`${root}/scripts/codegen/theme.mjs`]);
await import('./fonts.mjs');
const bindgen = `${root}/target/tools/bin/wasm-bindgen${process.platform === 'win32' ? '.exe' : ''}`;
const release = process.env.PERO_BUILD_RELEASE === '1';
const bindgenVersion = '0.2.127';
const cachedBindgen = spawnSync(bindgen, ['--version'], { encoding: 'utf8', timeout: 10_000 });
if (cachedBindgen.status !== 0 || cachedBindgen.stdout?.trim() !== `wasm-bindgen ${bindgenVersion}`) {
  await run('cargo', ['install', 'wasm-bindgen-cli', '--version', bindgenVersion, '--locked', '--force', '--root', `${root}/target/tools`]);
}
await ensureGpuiLock();
// Notebook Canvas installs stable only. Cargo can auto-install this nightly
// without its Wasm standard library, so the target has to be requested here.
await run('rustup', ['target', 'add', '--toolchain', 'nightly-2026-10-28', 'wasm32-unknown-unknown']);
const chatOnly = process.argv.includes('--chat-only');
const readerOnly = process.argv.includes('--reader-only');
const readerAndChat = process.argv.includes('--reader-and-chat');
for (const [pkg, artifact, folder] of [
  ...(!chatOnly && !readerOnly && !readerAndChat ? [['pero-ui', 'pero_ui', 'wasm']] : []),
  ...(!readerOnly ? [['pero-chat-web', 'pero_chat_web', 'chat-wasm']] : []),
  ...(!chatOnly ? [['pero-reader-web', 'pero_reader_web', 'reader-wasm']] : []),
  ['pero-content-worker', 'pero_content_worker', 'content-wasm'],
]) {
  await run('cargo', cargoArgs(['+nightly-2026-10-28', 'build', '--locked', ...(release ? ['--release'] : []), '-p', pkg, '--target', 'wasm32-unknown-unknown']));
  const output = `${root}/clients/web/src/${folder}`;
  mkdirSync(output, { recursive: true });
  await run(bindgen, [`${root}/target/wasm32-unknown-unknown/${release ? 'release' : 'debug'}/${artifact}.wasm`, '--target', 'web', '--out-dir', output]);
  if (release) {
    const wasm = `${output}/${artifact}_bg.wasm`;
    await run(process.platform === 'win32' ? process.execPath : 'npm', [...(process.platform === 'win32' ? [process.env.npm_execpath] : []), 'exec', '--yes', '--package=binaryen@132.0.0', '--', 'wasm-opt', wasm,
      '-Oz', '--strip-debug', '--strip-producers', '-o', `${wasm}.optimized`]);
    renameSync(`${wasm}.optimized`, wasm);
  }
}
