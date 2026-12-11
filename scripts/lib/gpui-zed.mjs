// Build the official engine on a pinned, disposable checkout. Keep the source
// repository immutable and make the browser/native paths use the same GPUI.
import { createHash } from 'node:crypto';
import { copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, realpathSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { basename, resolve } from 'node:path';
import { root } from './paths.mjs';
import { run } from './run.mjs';

export const zedRevision = 'a55e0b3cd20187632ed5da6f0bcc558eb2245e45';
const patchRoot = resolve(root, 'scripts/build/patches');
const nativePatches = ['gpui-zed-sync-window.patch', 'gpui-zed-x11-hidden-window.patch'];
const webPatch = 'gpui-pre-web-0.3.14-ime.patch';
const kitPatches = ['gpui-kit-0.11.0-zed-adapter.patch', 'gpui-kit-0.11.0-zed-native-view.patch'];
const conduit = ['rs', 'js'].map(ext => `gpui-pre-web-input-conduit.${ext}`);
const patchText = name => readFileSync(resolve(patchRoot, name), 'utf8').replaceAll('\r\n', '\n');
const digest = createHash('sha256');
digest.update(zedRevision);
for (const name of [...nativePatches, webPatch, ...conduit]) digest.update(patchText(name));
const kitDigest = createHash('sha256');
for (const name of kitPatches) kitDigest.update(patchText(name));
const kitSuffix = kitDigest.digest('hex').slice(0, 12);
// Rust Cache prunes non-Cargo trees under target, leaving directory shells
// without their contents or readiness markers. Keep these atomic publications
// outside the artifact cache so a restored target cannot poison them.
const deps = resolve(root, '.pero-build', 'patched-dependencies');
export const zed = resolve(deps, `gpui-zed-${digest.digest('hex').slice(0, 16)}`);

export async function prepareZed() {
  if (existsSync(resolve(zed, '.pero-engine-ready'))) return;
  mkdirSync(deps, { recursive: true });
  const staging = `${zed}.staging-${process.pid}`;
  try {
    await run('bash', [resolve(root, 'scripts/ci/checkout-public-pin.sh'), staging,
      'https://github.com/zed-industries/gpui.git', zedRevision]);
    const apply = async (name, contents, args = []) => {
      const patch = resolve(staging, name);
      writeFileSync(patch, contents);
      await run('git', ['-C', staging, 'apply', ...args, patch]);
      rmSync(patch);
    };
    for (const name of nativePatches) await apply(name, patchText(name));
    await apply(webPatch, patchText(webPatch).replaceAll('src/gpui_web.rs', 'src/gpui_platform_web.rs'),
      ['--directory=crates/gpui_platform_web']);
    for (const name of conduit) {
      copyFileSync(resolve(patchRoot, name), resolve(staging, 'crates/gpui_platform_web/src',
        name.replace('gpui-pre-web-', '').replace('input-conduit', 'input_conduit')));
    }
    writeFileSync(resolve(staging, '.pero-engine-ready'), zedRevision);
    try {
      renameSync(staging, zed);
    } catch (error) {
      // Concurrent builders can both prepare the same content-addressed copy.
      if (!existsSync(resolve(zed, '.pero-engine-ready'))) throw error;
    }
  } finally {
    if (existsSync(staging)) rmSync(staging, { recursive: true, force: true });
  }
}


// Only dependencies at the engine boundary change. Kit's existing editor,
// components, macros and WebView stay linked against a single set of GPUI types.
export function officialKitPath(patchedKit) {
  return resolve(deps, `${basename(patchedKit)}-${basename(zed)}-${kitSuffix}`);
}

export async function prepareOfficialKit(patchedKit) {
  const output = officialKitPath(patchedKit);
  if (existsSync(resolve(output, '.pero-engine-ready'))) return;
  const staging = `${output}.staging-${process.pid}`;
  try {
    cpSync(patchedKit, staging, { recursive: true, verbatimSymlinks: true });
    const manifest = resolve(staging, 'Cargo.toml');
    let text = readFileSync(manifest, 'utf8');
    for (const [alias, name, directory] of [
      ['gpui', 'gpui', 'gpui'],
      ['gpui_macros', 'gpui-macros', 'gpui_macros'],
      ['gpui_platform', 'gpui_platform', 'gpui_platform'],
      ['gpui_web', 'gpui_platform_web', 'gpui_platform_web'],
    ]) {
      const previous = new RegExp(`^${alias} = \{ package = "gpui-pre[^"]*", version = "=0\\.3\\.14"`, 'm');
      if (!previous.test(text)) throw new Error(`Expected GPUI Kit 0.11.0 dependency ${alias}`);
      text = text.replace(previous, `${alias} = { package = "${name}", path = ${JSON.stringify(resolve(zed, 'crates', directory))}`);
    }
    writeFileSync(manifest, text);
    for (const name of kitPatches) {
      const patch = resolve(staging, name);
      writeFileSync(patch, patchText(name));
      await run('git', ['apply', patch], { cwd: staging, env: { ...process.env, GIT_CEILING_DIRECTORIES: realpathSync(deps) } });
      rmSync(patch);
    }
    writeFileSync(resolve(staging, '.pero-engine-ready'), zedRevision);
    try {
      renameSync(staging, output);
    } catch (error) {
      if (!existsSync(resolve(output, '.pero-engine-ready'))) throw error;
    }
  } finally {
    if (existsSync(staging)) rmSync(staging, { recursive: true, force: true });
  }
}
