import { copyFileSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { resolve } from 'node:path';
import { root } from './paths.mjs';
import { run } from './run.mjs';
import { prepareWebBackend, webBackend } from './gpui-web.mjs';
import {patchedKit,prepareKit} from './gpui-kit.mjs';
import {fastBackend,prepareFastBackend} from './gpui-fast.mjs';
import {fastMacos,preMacos,prepareMacosBackends} from './gpui-macos.mjs';
export {kit} from './gpui-kit.mjs';

const patchedCrates = ['gpui-kit', 'gpui-base', 'gpui-component', 'gpui-component-macros', 'gpui-kit-assets', 'gpui-webview', 'gpui-pre-web', 'gpui-fast', 'gpui-pre-macos', 'gpui-fast-macos'];

export function cargoArgs(args) {
  const crates = { 'gpui-kit': 'kit', 'gpui-base': 'base', 'gpui-component': 'component',
    'gpui-component-macros': 'component-macros', 'gpui-kit-assets': 'assets', 'gpui-webview':'webview' };
  const toolchain = args[0]?.startsWith('+') ? [args.shift()] : [];
  return [...toolchain, ...Object.entries(crates).flatMap(([name, path]) => [
    '--config', `patch.crates-io.${name}.path=${JSON.stringify(resolve(patchedKit, 'crates', path))}`,
  ]), '--config', `patch.crates-io.gpui-pre-web.path=${JSON.stringify(webBackend)}`,
  '--config', `patch.crates-io.gpui-fast.path=${JSON.stringify(fastBackend)}`,
  '--config', `patch.crates-io.gpui-pre-macos.path=${JSON.stringify(preMacos)}`,
  '--config', `patch.crates-io.gpui-fast-macos.path=${JSON.stringify(fastMacos)}`, ...args];
}

function lockUsesRegistryGpui() {
  const lock = readFileSync(resolve(root, 'Cargo.lock'), 'utf8');
  return patchedCrates.some((name) => {
    const at = lock.indexOf(`name = "${name}"`);
    if (at < 0) return true;
    return lock.slice(at, at + 240).includes('source = "registry+');
  });
}

// The committed lock records crates.io GPUI. Path patches change that resolution,
// and a --locked build refuses to rewrite the lock. Resolve once, and restore the
// committed lock if resolution stops halfway (Cargo writes before downloads finish).
export async function ensureGpuiLock() {
  await prepareKit();
  await prepareWebBackend();
  await prepareFastBackend();
  await prepareMacosBackends();
  if (!lockUsesRegistryGpui()) return;
  const lock = resolve(root, 'Cargo.lock');
  const backup = resolve(tmpdir(), `pero-Cargo.lock.${process.pid}`);
  copyFileSync(lock, backup);
  try {
    await run('cargo', cargoArgs(['metadata', '--format-version', '1']), {
      stdio: ['inherit', 'ignore', 'inherit'],
    });
  } catch (error) {
    copyFileSync(backup, lock);
    throw error;
  } finally {
    rmSync(backup, { force: true });
  }
}
