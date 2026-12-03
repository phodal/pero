import { build } from 'esbuild';
import { cp } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { dirname, resolve } from 'node:path';
await build({ entryPoints: { main: 'clients/electron/src/main/index.ts', preload: 'clients/electron/src/preload/index.ts', 'reproduction-approval-preload': 'clients/electron/src/preload/reproduction-approval.ts', 'linux-desktop-preload': 'clients/electron/src/preload/linux-desktop.ts',
  'javascript-repl': 'clients/electron/src/main/repl/javascript-kernel.ts', 'run-desktop-worker': 'clients/electron/src/main/run-desktop-worker.ts' },
  outdir: 'clients/electron/dist', outExtension: { '.js': '.cjs' }, bundle: true, platform: 'node', format: 'cjs', external: ['electron'] });
await build({ entryPoints: { 'linux-desktop': 'clients/electron/src/linux-desktop/viewer.tsx', 'linux-desktop-peer': 'clients/electron/src/linux-desktop/peer.ts' }, outdir: 'clients/electron/dist', bundle: true, platform: 'browser', format: 'esm',
  define: { 'process.env.NODE_ENV': '"production"' } });
await cp('clients/electron/src/linux-desktop/index.html', 'clients/electron/dist/linux-desktop.html');
await cp('clients/electron/src/linux-desktop/peer.html', 'clients/electron/dist/linux-desktop-peer.html');
const desktopRequire = createRequire(new URL('../../clients/electron/package.json', import.meta.url));
await cp(resolve(dirname(desktopRequire.resolve('@novnc/novnc')), '../LICENSE.txt'), 'clients/electron/dist/noVNC-LICENSE.txt');
await cp(resolve(dirname(desktopRequire.resolve('web-tree-sitter')), 'tree-sitter.wasm'), 'clients/electron/dist/repl-tree-sitter.wasm');
await cp(desktopRequire.resolve('tree-sitter-wasms/out/tree-sitter-javascript.wasm'), 'clients/electron/dist/repl-javascript.wasm');
await cp('clients/electron/src/main/repl/qwen/LICENSE', 'clients/electron/dist/Qwen-Code-REPL-LICENSE.txt');
await cp(resolve(dirname(desktopRequire.resolve('@jitl/quickjs-singlefile-cjs-release-sync/package.json')), 'LICENSE'), 'clients/electron/dist/QuickJS-LICENSE.txt');
await cp(resolve(dirname(desktopRequire.resolve('web-tree-sitter')), 'LICENSE'), 'clients/electron/dist/Tree-Sitter-LICENSE.txt');
await cp(desktopRequire.resolve('tree-sitter-wasms/LICENSE'), 'clients/electron/dist/Tree-Sitter-Wasms-LICENSE.txt');
await import('./mcp.mjs');
