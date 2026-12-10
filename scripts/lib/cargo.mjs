import { resolve } from 'node:path';
import { officialKitPath, prepareOfficialKit, prepareZed } from './gpui-zed.mjs';
import {patchedKit,prepareKit} from './gpui-kit.mjs';
export {kit} from './gpui-kit.mjs';

export function cargoArgs(args) {
  const crates = { 'gpui-kit': 'kit', 'gpui-base': 'base', 'gpui-component': 'component',
    'gpui-component-macros': 'component-macros', 'gpui-kit-assets': 'assets', 'gpui-webview':'webview' };
  const toolchain = args[0]?.startsWith('+') ? [args.shift()] : [];
  return [...toolchain, ...Object.entries(crates).flatMap(([name, path]) => [
    '--config', `patch.crates-io.${name}.path=${JSON.stringify(resolve(officialKitPath(patchedKit), 'crates', path))}`,
  ]), ...args];
}

// The committed lock includes the official engine. Hydrate its pinned sources
// before Cargo sees the lock; neither preparation nor locked builds update it.
export async function ensureGpuiLock() {
  await prepareKit();
  await prepareZed();
  await prepareOfficialKit(patchedKit);
}
