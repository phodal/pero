// Real Electron/GPUI controls → Desktop IPC → Host → ACP fixture. No MCP client.
import { spawnSync } from 'node:child_process';
import { expect } from '@playwright/test';
import { electron, focusPage } from './electron.mjs';
import { openSettings } from './sidebar-controls.mjs';
import { closeOwnedElectron } from './owned-electron-close.mjs';
import { mcpSettingsFixture } from '../fixtures/mcp-settings.mjs';
import { mkdir, readFile, writeFile, rm } from 'node:fs/promises';
import { resolve } from 'node:path';
const root = resolve(import.meta.dirname, '../..');
const scenarios = ['lifecycle', 'persistence', 'transport'];
const scenarioChecks = {
  lifecycle: ['actual GPUI add disabled', 'explicit server-wide enable confirmation', 'real ACP injection',
    'Host connector builtin has scoped loopback HTTP identity and auth shape; user-managed assertions remain exact',
    'explicit tool policy defaults and overrides survive editing; cancel preserves saved policy; invalid rules retain draft',
    'policy enable confirmation preserves disabled state on cancel; legacy fallback requires explicit selection',
    'edit revokes grant for new sessions', 'confirmed removal', 'configured state does not imply connected or discovered tools', 'external Agent is explicitly unobservable with frozen per-session revision', 'fixture runtime projection renders connected tools, refresh and cleanup', 'pending settings snapshot cannot overwrite newer live catalog',
    'pending session startup closure replaces connecting without a refresh',
    'no operator credential disclosure', 'cleanup completes before success receipt'],
  persistence: ['write failure and retry', 'dark/narrow/Chinese',
    'Host connector builtin has scoped loopback HTTP identity and auth shape; user-managed assertions remain exact',
    'restart persistence and visible MCP category navigation without search', 'stale-write conflict and refresh recovery',
    'import is disabled', 'confirmed removal', 'no operator credential disclosure', 'cleanup completes before success receipt'],
  transport: ['correlated IPC rejection settles busy and preserves draft', 'unrelated error does not settle pending save',
    'unknown save requires real Host reload before retry without replay', 'read rejection reload recovery',
    'disconnect preserves draft and clears busy without replay', 'no operator credential disclosure', 'cleanup completes before success receipt'],
};
const args = process.argv.slice(2);
const output = resolve(root, 'test-results/mcp-settings');
if (!args.length) {
  // Default invocation retains the full original coverage, with isolated owners.
  await mkdir(output, { recursive: true });
  await rm(resolve(output, 'ui-result.json'), { force: true });
  let failed = false;
  for (const name of scenarios) {
    const child = spawnSync(process.execPath, [import.meta.filename, '--scenario', name], { cwd: root, env: process.env, stdio: 'inherit' });
    if (child.error || child.status !== 0) failed = true;
  }
  if (failed) process.exit(1);
  await writeFile(resolve(output, 'ui-result.json'), JSON.stringify({ passed: true, scenarios,
    checks: [...new Set(Object.values(scenarioChecks).flat())] }, null, 2));
  process.exit(0);
}
if (args.length !== 2 || args[0] !== '--scenario' || !scenarios.includes(args[1]))
  throw new Error('Usage: node tests/e2e/mcp-settings.mjs [--scenario lifecycle|persistence|transport]');
const scenario = args[1];
const startedAt = Date.now();
const fixture = await mcpSettingsFixture(root);
const out = resolve(output, scenario);
await mkdir(out, { recursive: true });
// A previous pass must not survive a new failed run.
await rm(resolve(out, 'ui-result.json'), { force: true });
let fixtureClosed = false;
let app, page, lastSnapshot, settingsGesture, runtimeLog = '', transportFaultInstalled = false;
const errors = [], shutdowns = [];
const progress = label => console.log(`MCP UI: ${label}`);
async function bounded(promise, label, timeout = 15000) {
  let timer;
  try { return await Promise.race([promise, new Promise((_, reject) => {
    timer = setTimeout(() => reject(new Error(`MCP UI did not respond: ${label}`)), timeout);
  })]); } finally { clearTimeout(timer); }
}
const evaluate = (fn, value) => bounded(page.evaluate(fn, value), 'renderer evaluation');
const state = async () => (lastSnapshot = await evaluate(() => JSON.parse(window.peroDiagnostics.snapshot())));
async function close() {
  if (!app) return;
  try { if (transportFaultInstalled) await restoreTransport(); }
  finally {
    const closing = app; app = undefined;
    const child = closing.process(), started = Date.now();
    try {
      // Workspace checkpoints plus the Host's 12-second stop budget can
      // legitimately outlast the ordinary renderer/IPC response deadline.
      await closeOwnedElectron(closing);
      expect(child.exitCode).toBe(0);
      expect(child.signalCode).toBeNull();
    } finally {
      shutdowns.push({ durationMs: Date.now() - started, exitCode: child.exitCode, signal: child.signalCode });
    }
  }
}
const mcp = async () => (await state()).settings.mcp;
const frame = () => evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
async function capture(name) { progress(`capture ${name}`); await frame(); await bounded(page.screenshot({ path: resolve(out, `${name}.png`), timeout: 10000 }), `capture ${name}`); }
async function reveal(bounds) {
  // A newly shown field can report zero bounds for a frame after the click that
  // reveals it. Wait for layout the same way button clicks already do.
  await expect.poll(async () => bounds(await mcp())?.width || 0).toBeGreaterThan(0);
  for(let attempt=0;attempt<12;attempt++) {
    const snapshot=await state(),b=bounds(snapshot.settings.mcp),scroll=snapshot.settings.scroll.bounds;
    if(b?.width>0&&b.y>=scroll.y&&b.y+b.height<=scroll.y+scroll.height)return b;
    if(!b?.width)throw new Error('MCP control is not laid out');
    await page.mouse.move(scroll.x+scroll.width/2,scroll.y+scroll.height/2);
    await page.mouse.wheel(0,b.y<scroll.y?-300:300);
    await frame();
  }
  throw new Error('MCP control could not be scrolled into view');
}
async function click(name) {
  progress(`click ${name}`);
  const dialog = name === 'mcp-confirm' || name === 'mcp-cancel-confirm';
  let b;
  if (dialog) {
    // The dialog moves during its entrance. Measure the button after it settles.
    let stable = 0;
    await expect.poll(async () => {
      const next = (await mcp()).controls[name];
      stable = next?.width > 0 && JSON.stringify(next) === JSON.stringify(b) ? stable + 1 : 0;
      b = next;
      return stable;
    }, { intervals: [50] }).toBeGreaterThanOrEqual(4);
  } else {
    await expect.poll(async () => (await mcp()).controls[name]?.width || 0).toBeGreaterThan(0);
    b = await reveal(mcp => mcp.controls[name]);
  }
  await page.mouse.click(b.x+b.width/2,b.y+b.height/2);
  if (name === 'mcp-cancel-confirm') await expect.poll(async () => (await mcp()).confirm).toBeNull();
}
async function input(index, text) {
  progress(`fill field ${index}`);
  const b=await reveal(mcp=>mcp.inputs[index]);
  await page.mouse.click(b.x+Math.min(20,b.width/2),b.y+Math.min(12,b.height/2));
  await page.keyboard.press(process.platform === 'darwin' ? 'Meta+a' : 'Control+a');
  await page.keyboard.insertText(text);
  await expect.poll(async () => (await mcp()).inputs[index].value).toBe(text);
}
async function settled() {
  await expect.poll(async () => (await mcp()).pending).toBe(false);
  expect((await mcp()).error).toBeNull();
}
async function open(direct = false) {
  progress(direct ? 'open MCP category without search' : 'open settings');
  await bounded(openSettings(page, value => { settingsGesture = value; lastSnapshot = value.snapshot; }), 'settings menu');
  // All settings is the last footer action; categories live in its navigation tree.
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await state()).settingsOpen).toBe(true);
  if (direct) {
    await frame();
    const { query, matches } = (await state()).settings;
    expect(query).toBe(''); expect(matches).toContain('mcp.title');
    await page.keyboard.press(process.platform === 'darwin' ? 'Meta+Shift+e' : 'Control+Shift+e');
    // Follow the visible tree rather than a stale row offset.
    for (let remaining = matches.length + 1; remaining > 0 && (await state()).settings.section !== 'mcp.title'; remaining--) {
      await page.keyboard.press('ArrowDown'); await frame();
    }
    await expect.poll(async () => (await state()).settings.section).toBe('mcp.title');
    expect((await state()).settings.query).toBe('');
  } else {
    await capture('settings-before-search');
    progress('focus Settings search');
    await page.keyboard.press(process.platform === 'darwin' ? 'Meta+f' : 'Control+f');
    await frame();
    for (const character of 'MCP') {
      progress(`type Settings search character ${character}`);
      await page.keyboard.type(character); await frame(); await state();
    }
    await expect.poll(async () => (await state()).settings.matches).toEqual(['mcp.title']);
  }
  await settled();
  if ((await mcp()).agent !== 'fixture') {
    // Session history promotes the preferred Agent on restart; use the live order.
    const index = (await state()).agents.findIndex(agent => agent.id === 'fixture');
    expect(index).toBeGreaterThanOrEqual(0);
    await click('mcp-agent'); await frame();
    // Leave any hovered row before keyboard navigation starts from no selection.
    await page.mouse.move(0, 0); await frame();
    for (let i = 0; i <= index; i++) await page.keyboard.press('ArrowDown');
    await page.keyboard.press('Enter');
  }
  await expect.poll(async () => (await mcp()).agent).toBe('fixture'); await settled();
}
async function launch() {
  progress('launch Electron');
  app = await electron.launch({ args: [resolve(root, 'clients/electron'), ...(process.env.PERO_MCP_TEST_HEADLESS === '1' ? ['--headless'] : [])], cwd: root, env: fixture.env });
  app.process().stderr.on('data', chunk => { runtimeLog = (runtimeLog + String(chunk).replaceAll(fixture.secret, '[redacted]')).slice(-32768); });
  await bounded(app.evaluate(({ BrowserWindow }) => {
    globalThis.mcpRendererExits = [];
    for (const window of BrowserWindow.getAllWindows()) {
      window.webContents.on('render-process-gone', (_event, details) => {
        globalThis.mcpRendererExits.push({ reason: details.reason, exitCode: details.exitCode });
      });
    }
  }), 'renderer crash observer');
  page = await bounded(app.firstWindow(), 'first window'); await bounded(focusPage(page), 'page focus');
  page.on('pageerror', error => {
    const detail = (error.stack || `${error.name}: ${error.message}`).replaceAll(fixture.secret, '[redacted]');
    errors.push(detail); console.error('MCP renderer error:', detail);
  });
  await page.waitForFunction(() => window.peroDiagnostics && JSON.parse(window.peroDiagnostics.snapshot()).connected, undefined, { timeout: 60000 });
  await evaluate(() => { window.mcpAcceptanceEvents = []; window.pero.onEvent(event => window.mcpAcceptanceEvents.push(event)); });
}
// Fault only the existing Desktop IPC seam, then restore the exact real handler.
async function interruptTransport() {
  await bounded(app.evaluate(({ ipcMain }) => {
    const original = ipcMain._invokeHandlers.get('pero:session');
    if (typeof original !== 'function') throw new Error('Electron session IPC handler unavailable');
    globalThis.mcpTransportFault = { original, commands: [], reject: null };
    ipcMain.removeHandler('pero:session');
    ipcMain.handle('pero:session', (event, command) => {
      if (!command.method?.startsWith('settings.mcp.')) return original(event, command);
      globalThis.mcpTransportFault.commands.push(command);
      return new Promise((_resolve, reject) => { globalThis.mcpTransportFault.reject = reject; });
    });
  }), 'install IPC fault');
  transportFaultInstalled = true;
}
async function restoreTransport() {
  await bounded(app.evaluate(({ ipcMain }) => {
    ipcMain.removeHandler('pero:session');
    ipcMain.handle('pero:session', globalThis.mcpTransportFault.original);
  }), 'restore real IPC');
  transportFaultInstalled = false;
}
const faultCount = () => bounded(app.evaluate(() => globalThis.mcpTransportFault.commands.length), 'IPC command count');
async function rejectTransport() {
  await bounded(app.evaluate(() => globalThis.mcpTransportFault.reject(new Error('Synthetic MCP IPC rejection'))), 'reject IPC');
}
// Validate the newly injected Host builtin before excluding it from user-managed
// settings assertions. Assert booleans so failures never print its bearer token.
function userManagedServers(servers, thread) {
  const connectors = servers.filter(server => server.name === 'pero-connectors');
  expect(connectors.length).toBe(1);
  const connector = connectors[0];
  expect(Object.keys(connector).sort().join(',') === 'headers,name,type,url').toBe(true);
  expect(connector.type === 'http').toBe(true);
  expect(typeof connector.url === 'string' && /^http:\/\/127\.0\.0\.1:([1-9][0-9]{0,4})\/mcp$/.test(connector.url)
    && Number(new URL(connector.url).port) <= 65535).toBe(true);
  expect(Array.isArray(connector.headers) && connector.headers.length === 2).toBe(true);
  expect(connector.headers.every(header => Object.keys(header).sort().join(',') === 'name,value')).toBe(true);
  expect(connector.headers.filter(header => header.name === 'Authorization' && typeof header.value === 'string' && /^Bearer [0-9a-f]{64}$/.test(header.value)).length === 1).toBe(true);
  expect(connector.headers.filter(header => header.name === 'X-Pero-Thread' && header.value === thread).length === 1).toBe(true);
  return servers.filter(server => !['operator-only', 'pero-app-use', 'pero-connectors'].includes(server.name));
}
async function session(id) {
  progress(`create session ${id}`);
  await evaluate(thread_id => window.pero.sessionCommand({ action: 'new_session', thread_id, agent_id: 'fixture' }), id);
  await expect.poll(() => evaluate(id => window.mcpAcceptanceEvents.some(event => event.kind === 'session_ready' && event.thread_id === id), id), { timeout: 15000 }).toBe(true);
  return userManagedServers((await fixture.sessions()).at(-1).mcpServers, id);
}
async function assertPublicState() {
  const publicText = JSON.stringify(await state()) + JSON.stringify(await evaluate(() => window.mcpAcceptanceEvents));
  expect(publicText.includes(fixture.secret)).toBe(false);
  // Operator identities are now observed alongside builtins. Configuration and
  // credentials still remain outside the public runtime projection.
  const snapshots = (await mcp()).sessions;
  for (const snapshot of snapshots) {
    const operator = snapshot.servers.find(server => server.server === 'operator-only');
    if (operator) expect(Object.keys(operator).sort()).toEqual(['generation', 'server', 'status', 'tools']);
  }
}
async function lifecycle() {
  await click('mcp-add'); await click('mcp-http'); await input(0, 'Local docs'); await input(1, fixture.url);
  await click('mcp-save'); await settled();
  expect((await mcp()).config.servers[0].enabled).toBe(false);
  expect(await session('ui-disabled')).toEqual([]);
  const operator = (await mcp()).sessions.flatMap(snapshot => snapshot.servers).find(server => server.server === 'operator-only');
  expect(operator).toBeDefined();
  expect(Object.keys(operator).sort()).toEqual(['generation', 'server', 'status', 'tools']);
  await capture('configured-disabled');
  await click('mcp-toggle-0');
  await expect.poll(async () => (await mcp()).confirm).toEqual([0, true]);
  expect((await mcp()).config.servers[0].enabled).toBe(false); await capture('server-wide-grant');
  await click('mcp-confirm'); await settled();
  expect((await mcp()).config.servers[0].enabled).toBe(true);
  expect((await session('ui-enabled')).map(server => server.name)).toEqual(['Local docs']);
  await click('mcp-refresh'); await settled();
  expect((await mcp()).sessions.find(session => session.thread_id === 'ui-enabled')).toMatchObject({
    observable: false, revision: (await mcp()).config.revision,
  });
  await capture('enabled-not-observed');
  await click('mcp-edit-0'); await input(0, 'Renamed docs'); await click('mcp-save'); await settled();
  expect((await mcp()).config.servers[0]).toMatchObject({ name: 'Renamed docs', enabled: false });
  expect((await fixture.sessions()).length).toBe(2);
  expect((await mcp()).sessions.find(session => session.thread_id === 'ui-enabled').revision).toBe((await mcp()).config.revision - 1);
  await capture('previous-session-configuration');
  expect(await session('ui-edited-disabled')).toEqual([]);
  await click('mcp-remove-0'); await expect.poll(async () => (await mcp()).confirm).toEqual([0, false]);
  expect((await mcp()).config.servers).toHaveLength(1);
  await click('mcp-confirm'); await settled(); expect((await mcp()).config.servers).toEqual([]);
  expect(await session('ui-removed')).toEqual([]); await capture('removed');
  // Policy editing stays a draft until Save; cancellation and transport edits
  // must not discard saved explicit rules or silently grant tools.
  const policy = { default: 'ask', tools: { search: 'allow', delete: 'deny' } };
  await click('mcp-add'); await click('mcp-http'); await input(0, 'Policy docs'); await input(1, fixture.url);
  await click('mcp-policy-ask'); await input(4, JSON.stringify(policy.tools));
  await capture('tool-policy-draft');
  await click('mcp-save'); await settled();
  expect((await mcp()).config.servers[0]).toMatchObject({ enabled: false, tool_policy: policy });
  await click('mcp-edit-0');
  expect((await mcp()).policy_default).toBe('ask');
  expect(JSON.parse((await mcp()).inputs[4].value)).toEqual(policy.tools);
  await click('mcp-policy-allow'); await click('mcp-cancel-edit');
  expect((await mcp()).config.servers[0].tool_policy).toEqual(policy);
  await click('mcp-edit-0'); await input(4, '{"search":"invalid"}'); await click('mcp-save');
  await expect.poll(async () => (await mcp()).error).toBe('mcp.error.policy');
  expect((await mcp()).editing).toBe(true);
  expect((await mcp()).config.servers[0].tool_policy).toEqual(policy);
  await input(4, JSON.stringify(policy.tools)); await input(0, 'Policy renamed'); await click('mcp-save'); await settled();
  expect((await mcp()).config.servers[0]).toMatchObject({ name: 'Policy renamed', enabled: false, tool_policy: policy });
  await click('mcp-edit-0'); await click('mcp-policy-allow'); await click('mcp-save'); await settled();
  expect((await mcp()).config.servers[0].tool_policy).toEqual({ ...policy, default: 'allow' });
  await click('mcp-edit-0'); await click('mcp-policy-deny'); await click('mcp-save'); await settled();
  expect((await mcp()).config.servers[0].tool_policy).toEqual({ ...policy, default: 'deny' });
  await click('mcp-toggle-0'); await capture('tool-policy-enable-confirmation'); await click('mcp-cancel-confirm');
  expect((await mcp()).config.servers[0].enabled).toBe(false);
  await click('mcp-edit-0'); await click('mcp-policy-legacy'); await click('mcp-save'); await settled();
  expect((await mcp()).config.servers[0].tool_policy).toBeUndefined();
  await click('mcp-remove-0'); await click('mcp-confirm'); await settled();
  expect((await mcp()).config.servers).toEqual([]);
  // Exercise the existing trusted Host-event seam for presentation only. The Go
  // transport fixtures separately prove these observations come from real MCP.
  const projection = { incarnation: 1, agent_id: 'fixture', thread_id: 'ui-runtime-projection', session_id: 'fixture-session',
    revision: 1, observable: true, closed: false, servers: [{ server: 'Fixture docs', generation: 2, status: 'connected', tools: ['lookup', 'search'] }] };
  const report = async data => {
    await bounded(app.evaluate(({ BrowserWindow }, data) => BrowserWindow.getAllWindows()[0].webContents.send('pero:event', {
      version: 1, kind: 'mcp_runtime', request_id: null, text: '', thread_id: data.thread_id, data,
    }), data), 'fixture runtime projection');
    await expect.poll(async () => (await mcp()).sessions.find(session => session.thread_id === data.thread_id)).toEqual(data);
  };
  await report(projection); await capture('runtime-connected-tools');
  const older = structuredClone(projection);
  await interruptTransport(); await click('mcp-refresh');
  await expect.poll(async () => (await mcp()).pending).toBe(true);
  projection.servers[0].tools = ['lookup_new'];
  await report(projection);
  const pending = await mcp();
  await bounded(app.evaluate(({ BrowserWindow }, event) => BrowserWindow.getAllWindows()[0].webContents.send('pero:event', event), {
    version: 1, kind: 'mcp_settings', request_id: pending.request_id, text: '',
    data: { agent_id: 'fixture', ...pending.config, sessions: [older] },
  }), 'older captured settings reply');
  await settled();
  expect((await mcp()).sessions.find(session => session.thread_id === projection.thread_id)).toEqual(projection);
  await rejectTransport(); await restoreTransport();
  await capture('runtime-refreshed-tools');
  projection.servers[0].status = 'disconnected'; projection.servers[0].tools = [];
  await report(projection); await capture('runtime-disconnected');
  projection.servers[0].status = 'closed';
  await report(projection);
  const retired = structuredClone(projection);
  projection.incarnation = 2; projection.session_id = 'replacement-session';
  projection.servers[0].generation = 1; projection.servers[0].status = 'connected';
  projection.servers[0].tools = ['replacement_tool'];
  await report(projection);
  await bounded(app.evaluate(({ BrowserWindow }, data) => BrowserWindow.getAllWindows()[0].webContents.send('pero:event', {
    version: 1, kind: 'mcp_runtime', request_id: null, text: '', thread_id: data.thread_id, data,
  }), retired), 'delayed retired-session closure');
  expect((await mcp()).sessions.find(session => session.thread_id === projection.thread_id)).toEqual(projection);
  projection.incarnation = 3; projection.session_id = null;
  projection.servers = []; projection.closed = false;
  await report(projection);
  projection.closed = true;
  await report(projection); await capture('runtime-startup-closed');
}
async function persistence() {
  // Setup only: lifecycle covers the user-facing add/edit/grant actions. Use
  // the real Host's revision-checked write, not a fabricated renderer snapshot.
  await evaluate(({ revision, url }) => window.pero.sessionCommand({ method: 'settings.mcp.set',
    request_id: 'persistence-seed', agent_id: 'fixture', revision,
    servers: [{ name: 'Renamed docs', enabled: false, transport: { type: 'http', url } }] }),
    { revision: (await mcp()).config.revision, url: fixture.url });
  await expect.poll(() => evaluate(() => window.mcpAcceptanceEvents.some(event => event.kind === 'mcp_settings' && event.request_id === 'persistence-seed'))).toBe(true);
  await click('mcp-refresh'); await settled();
  expect((await mcp()).config.servers[0]).toMatchObject({ name: 'Renamed docs', enabled: false });
  // A persistence error must not falsely report a successful grant or lose the list.
  const saved = await readFile(fixture.settings, 'utf8');
  await rm(fixture.settings); await mkdir(fixture.settings);
  await click('mcp-toggle-0'); await click('mcp-confirm');
  await expect.poll(async () => (await mcp()).error).toBe('mcp.error.read_write');
  expect((await mcp()).config.servers[0].enabled).toBe(false); await capture('save-error');
  await rm(fixture.settings, { recursive: true }); await writeFile(fixture.settings, saved, { mode: 0o600 });
  await click('mcp-confirm'); await settled();
  expect((await mcp()).config.servers[0].enabled).toBe(true);
  await evaluate(() => { const preferences = JSON.parse(window.peroDiagnostics.snapshot()).preferences;
    return window.pero.sessionCommand({ method: 'settings.workbench', preferences: { ...preferences, appearance: 'dark' } }); });
  await expect.poll(async () => (await state()).preferences.appearance).toBe('dark'); await capture('dark');
  await bounded(app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1000, 760)), 'resize Electron');
  await capture('narrow');
  await evaluate(() => window.pero.setLocale('zh-CN')); await expect.poll(async () => (await state()).locale).toBe('zh-CN');
  await capture('zh-CN-narrow');
  await assertPublicState();
  progress('restart Electron'); await close();
  await launch(); await open(true);
  expect((await mcp()).config.servers[0]).toMatchObject({ name: 'Renamed docs', enabled: true });
  // A second writer removes the selected row while this editor holds a stale revision.
  await click('mcp-edit-0');
  await evaluate(revision => window.pero.sessionCommand({ method: 'settings.mcp.set',
    request_id: 'external-mcp-edit', agent_id: 'fixture', revision, servers: [] }), (await mcp()).config.revision);
  await expect.poll(() => evaluate(() => window.mcpAcceptanceEvents.some(event => event.kind === 'mcp_settings' && event.request_id === 'external-mcp-edit'))).toBe(true);
  await click('mcp-save'); await expect.poll(async () => (await mcp()).error).toBe('mcp.error.conflict');
  await click('mcp-cancel-edit'); await click('mcp-refresh'); await settled();
  expect((await mcp()).editing).toBe(false); expect((await mcp()).config.servers).toEqual([]);
  // Import is another draft, never an implicit grant even when enabled is supplied.
  await click('mcp-import'); await input(3, JSON.stringify([{ name: 'Imported docs', enabled: true,
    transport: { type: 'http', url: fixture.url } }]));
  await click('mcp-import-save'); await settled();
  expect((await mcp()).config.servers[0]).toMatchObject({ name: 'Imported docs', enabled: false });
  await click('mcp-remove-0'); await expect.poll(async () => (await mcp()).confirm).toEqual([0, false]);
  expect((await mcp()).config.servers).toHaveLength(1);
  await click('mcp-confirm'); await settled(); expect((await mcp()).config.servers).toEqual([]);
  expect(await session('ui-removed')).toEqual([]);
  expect(fixture.requests()).toBe(0); expect(errors).toEqual([]);
  await capture('removed');
}
async function transport() {
  await click('mcp-add'); await expect.poll(async () => (await mcp()).editing).toBe(true);
  await click('mcp-http'); await input(0, 'Local docs'); await input(1, fixture.url);
  await interruptTransport();
  await click('mcp-save');
  await expect.poll(async () => (await mcp()).pending).toBe(true);
  const pendingRequest = (await mcp()).request_id;
  expect(pendingRequest).toBeTruthy();
  await bounded(app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].webContents.send('pero:event', {
    version: 1, kind: 'error', request_id: 'unrelated-failure', text: 'Synthetic unrelated error',
  })), 'unrelated Host error');
  await frame();
  expect((await mcp()).request_id).toBe(pendingRequest);
  expect((await mcp()).pending).toBe(true); expect((await mcp()).saving).toBe(true);
  await rejectTransport();
  await expect.poll(async () => (await mcp()).error).toBe('mcp.error.interrupted_save');
  expect((await mcp()).pending).toBe(false); expect((await mcp()).saving).toBe(false);
  expect((await mcp()).needs_reload).toBe(true); expect((await mcp()).editing).toBe(true);
  expect((await mcp()).inputs.slice(0, 2).map(input => input.value)).toEqual(['Local docs', fixture.url]);
  await capture('interrupted-save');
  await click('mcp-save'); await frame(); expect(await faultCount()).toBe(1);
  await restoreTransport();
  await click('mcp-cancel-edit'); await click('mcp-refresh'); await settled();
  expect((await mcp()).needs_reload).toBe(false); expect((await mcp()).config.servers).toEqual([]);
  await interruptTransport(); await click('mcp-refresh');
  await expect.poll(async () => (await mcp()).pending).toBe(true);
  await rejectTransport();
  await expect.poll(async () => (await mcp()).error).toBe('mcp.error.interrupted');
  expect((await mcp()).saving).toBe(false); expect((await mcp()).pending).toBe(false);
  await restoreTransport(); await click('mcp-refresh'); await settled();
  await click('mcp-add'); await input(0, 'Disconnect draft');
  await input(1, process.execPath);
  await interruptTransport(); await click('mcp-save');
  await expect.poll(async () => (await mcp()).pending).toBe(true);
  await bounded(app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].webContents.send('pero:event', {
    version: 1, kind: 'disconnected', request_id: null, text: '',
  })), 'Host disconnect');
  await expect.poll(async () => (await mcp()).pending).toBe(false);
  expect((await mcp()).saving).toBe(false); expect((await mcp()).needs_reload).toBe(true);
  expect((await mcp()).editing).toBe(true); expect((await mcp()).inputs[0].value).toBe('Disconnect draft');
  await capture('disconnected-draft');
  await click('mcp-save'); await frame(); expect(await faultCount()).toBe(1);
  await close(); await launch(); await open(true);
  expect((await mcp()).config.servers).toEqual([]); expect(errors).toEqual([]);

}
try {
  await bounded((async () => {
    await launch(); await open();
    expect((await mcp()).config.servers).toEqual([]); await capture('empty');
    await ({ lifecycle, persistence, transport })[scenario]();
    await assertPublicState();
    expect(fixture.requests()).toBe(0); expect(errors).toEqual([]);
  })(), `${scenario} acceptance scenario`, 600000);
  progress('final cleanup');
  await close();
  await bounded(fixture.close(), 'fixture cleanup'); fixtureClosed = true;
  // Opt-in fault proves a cleanup error cannot leave a successful receipt.
  if (process.env.PERO_MCP_TEST_FAIL_CLEANUP === '1') throw new Error('Synthetic MCP cleanup failure');
  await writeFile(resolve(out, 'ui-result.json'), JSON.stringify({ passed: true, scenario, durationMs: Date.now() - startedAt, headless: process.env.PERO_MCP_TEST_HEADLESS === '1', checks: scenarioChecks[scenario], errors, shutdowns }, null, 2));
  console.log('MCP settings Electron/GPUI acceptance passed. No MCP connectivity or model calls.');
} catch (error) {
  console.error('MCP UI acceptance failed:', String(error).replaceAll(fixture.secret, '[redacted]'));
  // Preserve public state and bounded native diagnostics even after a renderer crash.
  let rendererExits;
  if (app) {
    try { rendererExits = await bounded(app.evaluate(() => globalThis.mcpRendererExits), 'renderer crash details'); }
    catch (diagnosticError) { console.error(String(diagnosticError)); }
  }
  console.error('MCP renderer exits:', JSON.stringify(rendererExits));
  if (page) {
    try { await bounded(page.screenshot({ path: resolve(out, 'ui-failure.png'), timeout: 10000 }), 'failure screenshot'); }
    catch (captureError) { console.error(String(captureError)); }
  }
  const cleanupErrors = [];
  try { await close(); } catch (cleanupError) { cleanupErrors.push(String(cleanupError)); }
  if (!fixtureClosed) {
    try { await bounded(fixture.close(), 'fixture cleanup'); } catch (cleanupError) { cleanupErrors.push(String(cleanupError)); }
  }
  try {
    await writeFile(resolve(out, 'ui-failure.json'), JSON.stringify({ error: String(error), lastSnapshot, settingsGesture, errors, rendererExits, runtimeLog, shutdowns, cleanupErrors }, null, 2).replaceAll(fixture.secret, '[redacted]'));
  } catch (writeError) {
    console.error('MCP failure receipt write failed:', String(writeError).replaceAll(fixture.secret, '[redacted]'));
  }
  throw error;
}
