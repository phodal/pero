import { createHash } from 'node:crypto';
import { packageScientificRuntime } from './scientific-runtime.mjs';
import { packageNotebookDiagnostics } from './notebook-diagnostics.mjs';
import { packageSourceParsers } from './source-parsers.mjs';
import { appSdkAliases } from './app-sdk.mjs';
import { build } from 'esbuild';
import { buildScientificViewer } from './scientific-viewer.mjs';
import { cp, mkdir, readFile, rm, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { existsSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { buildReader } from './reader.mjs';
import { buildAutomationApp } from './automation-app.mjs';

const root = resolve(import.meta.dirname, '../..');
const args = process.argv.slice(2);
const appNames = args.includes('--app') ? [args[args.indexOf('--app') + 1]] : JSON.parse(await readFile(resolve(root, 'products/pero.json'), 'utf8')).apps;
const readerDirectory = args.includes('--reader-dist') ? resolve(args[args.indexOf('--reader-dist') + 1]) : resolve(root, 'clients/web/dist-reader');
// Notebook opens frozen sources in their owning Apps; it does not embed Reader.
// Skills consumes no document reader; carrying its Wasm prevents small updates on full disks.
const readerApps = appNames.filter(name => !['notebook', 'scientific-viewer', 'automations', 'skills', 'research-ontology'].includes(name));
if (readerApps.length && !args.includes('--reader-dist')) await buildReader();
for (const appName of appNames) {
if (appName === 'scientific-viewer') { await buildScientificViewer(); continue; }
if (appName === 'automations') { await buildAutomationApp(); continue; }
if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(appName)) throw new Error('Invalid App name');
const appRoot = resolve(root, 'apps', appName);
// Each App has a frozen dependency tree, separate from Desktop's runtime.
if (!existsSync(resolve(appRoot, 'node_modules/react/package.json'))) {
  const windows = process.platform === 'win32';
  if (windows && !process.env.npm_execpath) throw new Error('Run App builds through npm run build:apps on Windows.');
  const installed = spawnSync(windows ? process.execPath : 'npm', [...(windows ? [process.env.npm_execpath] : []), 'ci', '--prefix', appRoot], { stdio: 'inherit' });
  if (installed.error) throw installed.error;
  if (installed.status !== 0) throw new Error(`App ${appName} dependencies could not be installed`);
}
if (appName === 'data') {
  await mkdir(resolve(appRoot, 'backend/_core'), { recursive: true });
  const modules = ['dataset.py', 'view.py', 'chart_document.py'];
  for (const name of modules)
    await cp(resolve(root, 'agent/harness/go/charts/python', name), resolve(appRoot, 'backend/_core', name));
}
await packageSourceParsers(root, appName);
await packageScientificRuntime(root, appName);
const outdir = resolve(appRoot, 'dist');
await mkdir(outdir, { recursive: true });
await packageNotebookDiagnostics(root, appName);
if (appName === 'skills' || appName === 'connectors') {
  const catalogDir = resolve(root, 'apps/skills/dist');
  await mkdir(catalogDir, { recursive: true });
  const catalog = spawnSync(process.env.PYTHON || 'python3', [resolve(root, 'scripts/research-skills/publish.py'), '--output', resolve(catalogDir, 'market-catalog.json')], {stdio:'inherit'});
  if (catalog.error) throw catalog.error;
  if (catalog.status !== 0) throw new Error('Skills catalog could not be published');
}
await build({
  absWorkingDir: root,
  entryPoints: [resolve(appRoot, 'ui-src/frame.tsx')],
  outfile: resolve(outdir, 'index.js'), bundle: true, format: 'esm', platform: 'browser',
  loader: { '.png': 'dataurl', '.svg': 'dataurl', '.woff2': 'file', '.woff': 'file', '.ttf': 'file', '.wasm': 'file' },
  minify: true, target: 'chrome140', jsx: 'automatic',
  nodePaths: [resolve(appRoot, 'node_modules')],
  alias: appSdkAliases(root),
  plugins: [{ name: 'app-react-runtime', setup(builder) {
    // SDK source lives outside the App tree; nodePaths is only a fallback.
    // Resolve from the App while preserving package exports/browser conditions
    // for all subpaths (directory aliases would bypass those conditions).
    builder.onResolve({ filter: /^(react|react-dom)(\/|$)/ }, args => {
      if (args.resolveDir === appRoot) return;
      return builder.resolve(args.path, { kind: args.kind, resolveDir: appRoot });
    });
  } }, { name: 'app-scoped-css', setup(builder) {
    builder.onLoad({ filter: /virtual-cell[\\/]ui-src[\\/]styles\.css$/ }, async args => ({ contents: await readFile(args.path, 'utf8'), loader: 'text' }));
  } }],
});
if (appName === 'paper-agent') {
  await cp(resolve(root, 'packages/app-sdk/skills/pero-pages'),
    resolve(appRoot, 'agent-plugins/pero-pages/skill'), { recursive: true });
  const reader = resolve(root, 'packages/paper-reader');
  const target = resolve(outdir, '_paper-reader');
  await mkdir(resolve(target, 'vendor'), { recursive: true });
  for (const path of ['frame.html', 'reader.css', 'vendor/ar5iv.min.css'])
    await cp(resolve(reader, path), resolve(target, path));
}
const manifest = JSON.parse(await readFile(resolve(appRoot, 'app.json'), 'utf8'));
const buildMeta = appName === 'notebook' ? `<meta name="pero-app-build" content="${createHash('sha256').update(await readFile(resolve(outdir, 'index.js'))).update(await readFile(resolve(outdir, 'index.css'))).digest('hex').slice(0, 12)}">` : '';
const title = manifest.displayName.replace(/[&<>"']/g, character => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[character]));
await writeFile(resolve(outdir, 'index.html'), `<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>${title}</title>${buildMeta}<link rel="stylesheet" href="./index.css"></head><body><div id="app"></div><script type="module" src="./index.js"></script></body></html>\n`);
await rm(resolve(outdir, '_reader'), { recursive: true, force: true });
if (readerApps.includes(appName))
  await cp(readerDirectory, resolve(outdir, '_reader'), { recursive: true, filter: path => !/[\\/]fonts(?:[\\/]|$)/.test(path) });
console.log(`Built App: apps/${appName}/dist/index.html`);
}
