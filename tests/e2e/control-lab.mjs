// Real Electron -> GPUI -> Host -> Python -> python-control/ngspice.
// No mocked solver, provider, App bridge, or static numerical output. Development
// acceptance only: this does not claim real-LLM or packaged-product verification.
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { tmpdir } from 'node:os';
import { createHash } from 'node:crypto';
import { chooseSelect, expectSelectOptionCount } from './select-control.mjs';
const root = resolve(import.meta.dirname, '../..');
const out = resolve(root, 'test-results/control-lab');
await mkdir(out, { recursive: true });
for (const name of ['result.json', 'failure.json']) await rm(resolve(out, name), { force: true });
const execute = promisify(execFile);
const checks = [], requests = [], errors = [], consoleErrors = [], cleanup = [], experiments = {};
let expect, electron, clickAppOpen, clickAppShortcut, setAppearance, temp, app, page, frame, failure;
const state = () => page.evaluate(() => JSON.parse(window.peroDiagnostics.snapshot()));
const read = path => frame.locator('body').evaluate(async (_body, path) => {
  const response = await fetch(path);
  if (!response.ok) throw new Error(`GET ${path}: ${response.status}`);
  return response.json();
}, path);
const experimentPath = id => `/api/experiments/${id}`;
const alive = pid => { try { process.kill(pid, 0); return true; } catch (error) { if (error.code === 'ESRCH') return false; throw error; } };
async function painted() {
  await page.waitForFunction(() => {
    const canvas = document.querySelector('canvas');
    return canvas?.width === Math.round(innerWidth * devicePixelRatio) && canvas.height === Math.round(innerHeight * devicePixelRatio);
  });
  await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
}
async function openLab() {
  await page.waitForFunction(() => window.peroDiagnostics && !document.getElementById('loading'), undefined, { timeout: 60000 });
  await expect.poll(async () => (await state()).apps?.some(item => item.name === 'control-lab')).toBe(true);
  await painted();
  await clickAppShortcut(page, 'apps');
  await expect.poll(async () => (await state()).navigation).toBe(7);
  await expect.poll(async () => (await state()).appsLoading).toBe(false);
  await painted();
  await clickAppOpen(page, 'control-lab');
  await expect.poll(async () => (await state()).activeContent).toEqual({ kind: 'app', value: { name: 'control-lab', panel: 'main' } });
  frame = page.frameLocator('iframe[title="control-lab"]');
  await expect(frame.getByRole('heading', { name: 'Control Lab', exact: true })).toBeVisible({ timeout: 20000 });
}
async function action(label, path) {
  const response = page.waitForResponse(r => new URL(r.url()).pathname === path && r.request().method() === 'POST');
  await frame.getByRole('button', { name: label, exact: true }).click();
  const result = await response;
  const body = await result.text();
  expect(result.ok(), `${label}: HTTP ${result.status()} — ${body.slice(0, 2000)}`).toBe(true);
  return JSON.parse(body);
}
async function settled(id) {
  let result;
  await expect.poll(async () => {
    result = await read(experimentPath(id)); experiments[id] = result;
    return result.status;
  }, { timeout: 120000, intervals: [100, 250, 500] }).not.toBe('running');
  return result;
}
// Current compact UI exposes the full frozen denominator separately from the
// per-check report. Neither a summary badge nor only successful trials suffices.
async function assertFinalReport(experiment) {
  const scenarios = experiment.scenarios.filter(item => item.role === 'verification');
  const verification = frame.locator('section.verification-panel').filter({
    has: frame.getByRole('heading', { name: 'Final verification', exact: true }),
  });
  await expect(frame.getByText('Final cases', { exact: true }).locator('xpath=following-sibling::dd[1]')).toHaveText(String(scenarios.length));
  const scenarioNoun = scenarios.length === 1 ? 'scenario' : 'scenarios';
  await expect(verification.locator('.verdict-header > span')).toContainText(new RegExp(`\\b${scenarios.length}(?: frozen)? ${scenarioNoun}$`));
  const coverage = verification.getByRole('table', { name: 'Final scenario coverage', exact: true });
  await expect(coverage.locator('tbody > tr')).toHaveCount(scenarios.length);
  for (const scenario of scenarios) {
    await expect(coverage.getByRole('rowheader', { name: scenario.label, exact: true })).toBeVisible();
    expect(experiment.report.checks.some(check => check.name === scenario.label || check.name.startsWith(`${scenario.label} / `))).toBe(true);
  }

  await verification.getByRole('button', { name: 'Final report checks', exact: true }).click();
  const dialog = frame.getByRole('dialog', { name: 'Final report checks', exact: true });
  await expect(dialog).toBeVisible();
  await expect(dialog.locator('tbody > tr')).toHaveCount(experiment.report.checks.length);
  expect(experiment.report.candidateId).toBe(experiment.lockedCandidateId);
  for (const group of [...scenarios.map(scenario => scenario.label), 'Other checks']) {
    const rows = dialog.getByRole('table', { name: `${group} verification checks`, exact: true }).locator('tbody > tr');
    const checks = experiment.report.checks.flatMap(check => {
      const label = scenarios.find(scenario => check.name === scenario.label || check.name.startsWith(`${scenario.label} / `))?.label;
      if ((label ?? 'Other checks') !== group) return [];
      return [{ ...check, name: !label ? check.name : check.name === label ? 'Scenario evidence' : check.name.slice(label.length + 3) }];
    });
    if (!checks.length) continue;
    await expect(rows).toHaveCount(checks.length);
    for (const [index, check] of checks.entries()) {
      const row = rows.nth(index), cells = row.getByRole('cell');
      await expect(row.getByRole('rowheader')).toHaveText(check.name);
      await expect(cells).toHaveCount(4);
      await expect(cells.nth(0)).toHaveText(check.verdict);
      await expect(cells.nth(3)).toHaveText(check.message);
    }
  }
  const cells = await dialog.locator('tbody > tr').evaluateAll(rows =>
    rows.map(row => Array.from(row.querySelectorAll('th, td'), cell => cell.textContent)));
  await dialog.getByRole('button', { name: 'Close final report', exact: true }).click();
  await expect(dialog).toBeHidden();
  return cells;
}
async function closeDesktop() {
  if (!app) return;
  const current = app, pid = current.process().pid, owned = new Set([pid]), failures = [];
  const { stdout } = await execute('ps', ['-axo', 'pid=,ppid='], { encoding: 'utf8' });
  const tree = stdout.trim().split('\n').map(line => line.trim().split(/\s+/).map(Number));
  for (let changed = true; changed;) {
    changed = false;
    for (const [child, parent] of tree) if (owned.has(parent) && !owned.has(child)) { owned.add(child); changed = true; }
  }
  try { await current.close(); } catch (error) { failures.push(error); }
  app = undefined;
  try { await expect.poll(() => [...owned].filter(alive), { timeout: 15000 }).toEqual([]); }
  catch (error) {
    failures.push(error);
    for (const signal of ['SIGTERM', 'SIGKILL']) {
      for (const child of [...owned].filter(alive)) try { process.kill(child, signal); } catch (e) { if (e.code !== 'ESRCH') failures.push(e); }
      try { await expect.poll(() => [...owned].filter(alive), { timeout: 10000 }).toEqual([]); break; } catch (e) { failures.push(e); }
    }
  }
  cleanup.push({ electronPid: pid, ownedPids: [...owned], allExited: [...owned].every(child => !alive(child)), recoveredShutdown: failures.length > 0 });
  if (failures.length) throw new AggregateError(failures, 'Desktop/backend shutdown failed; recovery cannot establish PASS');
}
async function captureFailure(error) {
  const evidence = { status: 'failed', scope: 'real-local-numerical-development', error: String(error.stack || error), checks, experiments, requests, errors, consoleErrors, cleanup };
  if (page && !page.isClosed()) {
    try { evidence.desktop = await state(); } catch {}
    try { evidence.appText = await frame.locator('body').innerText(); } catch {}
    try { evidence.formInputs = await frame.locator('form input, form select').evaluateAll(inputs => inputs.map(input => ({
      label: input.getAttribute('aria-label') || [...input.labels ?? []].map(label => label.textContent.trim()).join(' '),
      value: input.value, validity: Object.fromEntries(['valid', 'badInput', 'rangeOverflow', 'rangeUnderflow', 'stepMismatch', 'typeMismatch', 'valueMissing', 'customError'].map(key => [key, input.validity[key]])),
      validationMessage: input.validationMessage,
    }))); } catch {}
    try { await page.screenshot({ path: resolve(out, 'failure.png') }); } catch {}
  }
  await writeFile(resolve(out, 'failure.json'), JSON.stringify(evidence, null, 2));
}
async function exportEvidence(id) {
  const path = resolve(out, `${id}-export.json`);
  await rm(path, { force: true });
  await app.evaluate(({ session }, path) => session.defaultSession.once('will-download', (_event, item) => item.setSavePath(path)), path);
  await frame.getByRole('button', { name: 'Export', exact: true }).click();
  let document, downloadedText;
  await expect.poll(async () => {
    try { downloadedText = await readFile(path, 'utf8'); document = JSON.parse(downloadedText); return true; }
    catch (error) { if (error.code === 'ENOENT' || error instanceof SyntaxError) return false; throw error; }
  }).toBe(true);
  const backendText = await frame.locator('body').evaluate(async (_body, id) => {
    const response = await fetch(`/api/experiments/${id}/export`);
    if (!response.ok) throw new Error(`Export read failed: ${response.status}`);
    return response.text();
  }, id);
  expect(downloadedText, 'Portable export must preserve the backend JSON bytes, including -0.0 and float types').toBe(backendText);
  const validation = await execute(process.env.PERO_APP_PYTHON || 'python3', ['-E', '-s', '-B', resolve(root, 'tests/fixtures/control-lab-export.py'), path], { encoding: 'utf8', timeout: 30000 });
  await writeFile(resolve(out, `${id}-export-validation.json`), validation.stdout);
  expect(JSON.parse(validation.stdout).experimentId).toBe(id);
  return document;
}
async function selectExperiment(id) {
  const trigger = frame.getByRole('button', { name: 'Open experiment', exact: true });
  const values = JSON.parse(await trigger.getAttribute('data-values'));
  const index = values.indexOf(id);
  expect(index).toBeGreaterThanOrEqual(0);
  await trigger.press('ArrowDown');
  const list = frame.getByRole('listbox', { name: 'Open experiment', exact: true });
  await list.press('Home');
  for (let i = 0; i < index; i++) await list.press('ArrowDown');
  await expect(list.getByRole('option').nth(index)).toHaveAttribute('data-keyboard-active', 'true');
  await list.press('Enter');
  await expect(trigger).toHaveAttribute('data-value', id);
  await expect(frame.getByRole('button', { name: 'Export', exact: true })).toBeEnabled();
}
try {
  ({ expect } = await import('@playwright/test'));
  ({ electron } = await import('./electron.mjs'));
  ({ clickAppOpen, clickAppShortcut, setAppearance } = await import('./sidebar-controls.mjs'));
  if (!['linux', 'darwin'].includes(process.platform)) throw new Error('Control Lab numerical Desktop gate requires supported Unix process cleanup; unsupported platforms are not a skipped PASS.');
  // Fail before launching if either real engine is missing. A dependency absence
  // must not silently convert this two-engine acceptance into a mocked/one-engine run.
  const python = process.env.PERO_APP_PYTHON || 'python3';
  const control = await execute(python, ['-E', '-s', '-c', 'import control; print(control.__version__)'], { encoding: 'utf8', timeout: 30000 });
  const pythonEnvironment = JSON.parse((await execute(python, ['-E', '-s', '-c', 'import json,sys; print(json.dumps({"executable":sys.executable,"root":sys.prefix}))'], { encoding: 'utf8' })).stdout);
  const pythonPath = pythonEnvironment.executable;
  const spice = await execute('ngspice', ['--version'], { encoding: 'utf8', timeout: 30000 });
  await writeFile(resolve(out, 'engine-versions.json'), JSON.stringify({ pythonControl: control.stdout.trim(), ngspice: spice.stdout.trim() }, null, 2));
  temp = await mkdtemp(resolve(tmpdir(), 'pero-control-lab-e2e-'));
  const agents = resolve(temp, 'agents.json');
  await writeFile(agents, JSON.stringify(['pero', 'codex', 'claude', 'copilot', 'grok', 'qoder', 'opencode'].map(id => ({ id, name: id, command: resolve(temp, `unavailable-${id}`) }))));
  const env = { ...process.env, PERO_DESKTOP_DATA_DIR: resolve(temp, 'desktop'), PERO_LOCALE: 'en', PERO_AGENTS_FILE: agents,
    PERO_SETTINGS_PATH: resolve(temp, 'settings.json'), PERO_HISTORY_PATH: resolve(temp, 'history.jsonl') };
  // The suite validates a provisioned engine; opening must not install another one.
  await writeFile(env.PERO_SETTINGS_PATH, JSON.stringify({ app_python: { apps: { 'control-lab': pythonEnvironment.root } } }));
  delete env.ELECTRON_RUN_AS_NODE; delete env.PERO_APPS_ROOT;
  const launch = async () => {
    app = await electron.launch({ args: [...(process.platform === 'darwin' ? ['--use-mock-keychain'] : []), ...(process.env.PERO_CONTROL_LAB_HEADLESS === '1' ? ['--headless'] : []), resolve(root, 'clients/electron')], cwd: root, env });
    page = await app.firstWindow();
    page.on('pageerror', error => errors.push({ type: 'pageerror', message: error.message }));
    page.on('console', message => { if (message.type() === 'error') consoleErrors.push({ message: message.text(), location: message.location().url.split('?')[0] }); });
    page.on('request', request => {
      const url = new URL(request.url());
      if (url.protocol === 'pero-app:' && url.hostname === 'control-lab' && url.pathname.startsWith('/api/')) requests.push({ method: request.method(), path: url.pathname });
    });
    await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1488, 1086));
    await openLab();
  };
  await launch();
  const catalog = await read('/api/templates');
  expect(catalog.templates.map(item => item.id)).toEqual(expect.arrayContaining(['robust-pid', 'active-filter', 'p-golden', 'pi-golden']));
  expect(catalog.capabilities).toHaveLength(2);
  expect(catalog.capabilities.every(item => item.available)).toBe(true);
  expect((await read('/api/experiments')).experiments).toEqual([]);
  const finished = [];
  for (const template of catalog.templates) {
    if (finished.length) await frame.getByRole('button', { name: 'New experiment', exact: true }).click();
    await chooseSelect(frame, 'Template', template.id);
    const budget = frame.getByLabel('Candidate budget', { exact: true });
    await budget.fill('31');
    expect(await budget.evaluate(input => input.validity.valid)).toBe(false);
    const beforeInvalid = requests.filter(item => item.method === 'POST').length;
    await frame.getByRole('button', { name: 'Freeze specification', exact: true }).click();
    expect(requests.filter(item => item.method === 'POST')).toHaveLength(beforeInvalid);
    await budget.press('Enter');
    expect(requests.filter(item => item.method === 'POST')).toHaveLength(beforeInvalid);
    const candidateCount = template.id.endsWith('-golden') ? 1 : 2;
    await budget.fill(String(candidateCount));
    let frozen;
    if (template.id === 'pi-golden') {
      const created = page.waitForResponse(response => new URL(response.url()).pathname === '/api/experiments' && response.request().method() === 'POST');
      await budget.press('Enter');
      const response = await created; expect(response.status()).toBe(201); frozen = await response.json();
      checks.push('Invalid click/Enter creates no POST; valid Enter freezes PI specification through the explicit App action');
    } else frozen = await action('Freeze specification', '/api/experiments');
    expect(frozen.specHash).toMatch(/^[a-f0-9]{64}$/);
    expect(frozen.scenarios.filter(item => item.role === 'verification').length).toBeGreaterThan(0);
    await expect(frame.getByLabel('Template', { exact: true })).toHaveCount(0);
    expect(frozen.candidateBudget).toBe(candidateCount);
    await expect(frame.getByLabel('Candidate budget', { exact: true })).toHaveCount(0);
    await action('Run bounded search', `${experimentPath(frozen.id)}/search`);
    const searched = await settled(frozen.id);
    expect(searched.status).toBe('completed');
    expect(searched.candidates).toHaveLength(candidateCount);
    expect(searched.specHash).toBe(frozen.specHash);
    expect(searched.parameters).toEqual(frozen.parameters);
    expect(searched.criteria).toEqual(frozen.criteria);
    expect(searched.scenarios).toEqual(frozen.scenarios);
    expect(searched.trials).toHaveLength(candidateCount * frozen.scenarios.filter(item => item.role === 'search').length);
    const nominal = frozen.scenarios.find(item => item.role === 'search').id;
    const pair = searched.trials.filter(item => item.scenarioId === nominal);
    if (candidateCount > 1) expect(pair[0].observation.series).not.toEqual(pair[1].observation.series);
    for (const trial of searched.trials) {
      expect(trial.status).toBe('completed');
      expect(trial.observation.engine).toBe(template.engine);
      expect(trial.observation.engineVersion.length).toBeGreaterThan(0);
      expect(trial.observation.series.length).toBeGreaterThan(0);
      expect(trial.observation.artifacts.length).toBeGreaterThan(0);
      for (const series of trial.observation.series) {
        expect(series.x.length).toBeGreaterThan(1);
        expect(series.y.length).toBe(series.x.length);
        expect(series.x.every(Number.isFinite) && series.y.every(Number.isFinite)).toBe(true);
      }
      for (const artifact of trial.observation.artifacts) expect(artifact.sha256).toMatch(/^[a-f0-9]{64}$/);
    }
    await expect(frame.getByRole('img').first()).toBeVisible();
    await action('Lock candidate', `${experimentPath(frozen.id)}/lock`);
    await expect(frame.getByRole('button', { name: 'Run bounded search', exact: true })).toHaveCount(0);
    await action('Verify locked candidate', `${experimentPath(frozen.id)}/verify`);
    const verified = await settled(frozen.id);
    expect(verified.status).toBe('completed');
    expect(['PASS', 'FAIL', 'INCONCLUSIVE']).toContain(verified.report.verdict);
    if (template.id === 'p-golden') expect(verified.report.verdict).toBe('FAIL');
    if (template.id === 'pi-golden') expect(verified.report.verdict).toBe('PASS');
    const finalScenarios = frozen.scenarios.filter(item => item.role === 'verification');
    const finalTrials = verified.trials.filter(item => item.phase === 'verification');
    expect(finalTrials.map(item => item.scenarioId).sort()).toEqual(finalScenarios.map(item => item.id).sort());
    expect(finalTrials.every(item => item.candidateId === verified.lockedCandidateId)).toBe(true);
    const finalCheckCells = await assertFinalReport(verified);
    const lockedCandidate = verified.candidates.find(item => item.id === verified.lockedCandidateId);
    const candidates = frame.getByRole('table', { name: 'Candidates', exact: true });
    const lockedRow = candidates.getByRole('row').filter({
      has: frame.getByRole('rowheader', { name: `${lockedCandidate.label} (locked)`, exact: true }),
    });
    await expect(lockedRow).toBeVisible();
    const otherCandidate = verified.candidates.find(item => item.id !== verified.lockedCandidateId);
    if (otherCandidate) {
      const other = candidates.getByRole('row').filter({
        has: frame.getByRole('rowheader', { name: otherCandidate.label, exact: true }),
      }).getByRole('radio');
      await other.click();
      await expect(other).toBeChecked();
      await expect(lockedRow).toBeVisible();
      expect(await assertFinalReport(verified)).toEqual(finalCheckCells);
      expect((await read(experimentPath(frozen.id))).report).toEqual(verified.report);
      const locked = lockedRow.getByRole('radio');
      await locked.click();
      await expect(locked).toBeChecked();
      expect(await assertFinalReport(verified)).toEqual(finalCheckCells);
    }
    const reevaluated = await action('Re-evaluate evidence', `${experimentPath(frozen.id)}/reevaluate`);
    expect(reevaluated.trials).toEqual(verified.trials);
    expect(reevaluated.report.verdict).toBe(verified.report.verdict);
    const saved = await read(experimentPath(frozen.id));
    experiments[frozen.id] = saved; finished.push(saved);
    const exported = await exportEvidence(saved.id);
    expect(exported.experiment).toEqual(saved);
    for (const trial of saved.trials) for (const reference of trial.observation?.artifacts ?? []) {
      const artifact = exported.artifacts.find(item => item.trialId === trial.id && item.name === reference.name);
      expect(artifact, `Missing exported artifact ${trial.id}/${reference.name}`).toBeDefined();
      expect(artifact.sha256).toBe(reference.sha256);
      expect(createHash('sha256').update(artifact.text).digest('hex')).toBe(reference.sha256);
    }
    checks.push(`${template.engine}: real bounded search, numerical series/artifact hashes, immutable policy, locked separate verification, full denominator and saved-evidence reevaluation/export`);
    const searchScenarios = saved.scenarios.filter(item => item.role === 'search');
    await expectSelectOptionCount(frame, 'Response scenario', searchScenarios.length);
    for (const scenario of searchScenarios) {
      await chooseSelect(frame, 'Response scenario', scenario.id);
      await expect(frame.getByRole('img').first()).toBeVisible();
    }
    await chooseSelect(frame, 'Response scenario', searchScenarios[0].id);
    const signals = frame.getByRole('tablist', { name: 'Response signal', exact: true }).getByRole('tab');
    expect(await signals.count()).toBeGreaterThan(0);
    for (let index = 0; index < await signals.count(); index++) {
      await signals.nth(index).click();
      await expect(signals.nth(index)).toHaveAttribute('aria-selected', 'true');
      await expect(frame.getByRole('img').first()).toBeVisible();
    }
    await signals.first().click();
    const responseHeading = frame.getByRole('heading', { name: 'Response analysis', exact: true });
    await responseHeading.evaluate(element => element.scrollIntoView({ block: 'start' }));
    await expect(responseHeading).toBeInViewport();
    await page.screenshot({ path: resolve(out, `${template.id}-response.png`) });
    const verdictHeading = frame.getByRole('heading', { name: 'Final verification', exact: true });
    await verdictHeading.evaluate(element => element.scrollIntoView({ block: 'start' }));
    await expect(verdictHeading).toBeInViewport();
    await page.screenshot({ path: resolve(out, `${template.id}-verified.png`) });
  }
  const first = finished[0];
  await selectExperiment(first.id);
  await setAppearance(page, 'light');
  await expect.poll(() => frame.locator('html').evaluate(element => element.style.colorScheme)).toBe('light');
  await page.screenshot({ path: resolve(out, 'light.png') });
  await setAppearance(page, 'dark');
  await expect.poll(() => frame.locator('html').evaluate(element => element.style.colorScheme)).toBe('dark');
  await page.screenshot({ path: resolve(out, 'dark.png') });
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1000, 788));
  await painted();
  await expect.poll(() => frame.locator('html').evaluate(element => element.scrollWidth <= element.clientWidth + 1)).toBe(true);
  await page.screenshot({ path: resolve(out, 'narrow.png') });
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1488, 1086));
  const rerun = await action('Duplicate settings', '/api/experiments');
  expect(rerun.id).not.toBe(first.id);
  expect(rerun.specHash).toBe(first.specHash);
  expect(rerun.trials).toEqual([]);
  expect(await read(experimentPath(first.id))).toEqual(first);
  await frame.getByRole('button', { name: 'New experiment', exact: true }).click();
  await chooseSelect(frame, 'Template', first.templateId);
  // 15 candidates × 5 search cases + 2 final cases = 77 attempts / 38,577 sample-points,
  // within the real 40,000-point frozen plan limit at 0.01 s resolution.
  await frame.getByLabel('Observation window (s)', { exact: true }).fill('5');
  await frame.getByLabel('Samples', { exact: true }).fill('501');
  await frame.getByLabel('Candidate budget', { exact: true }).fill('15');
  const cancelTarget = await action('Freeze specification', '/api/experiments');
  const running = await action('Run bounded search', `${experimentPath(cancelTarget.id)}/search`);
  expect(running.status).toBe('running');
  await action('Cancel search', `${experimentPath(cancelTarget.id)}/cancel`);
  const cancelled = await settled(cancelTarget.id);
  expect(cancelled.status).toBe('cancelled');
  expect(cancelled.candidates.length).toBeLessThanOrEqual(15);
  expect(cancelled.report?.verdict ?? 'INCONCLUSIVE').not.toBe('PASS');
  expect(await read(experimentPath(first.id))).toEqual(first);
  checks.push('Light/dark/narrow, keyboard history, rerun fresh identity, immutable prior evidence, real in-flight bounded cancellation');
  const historyById = data => [...data.experiments].sort((a, b) => a.id.localeCompare(b.id));
  const savedHistory = historyById(await read('/api/experiments'));
  const posts = requests.filter(item => item.method === 'POST').length;
  await page.reload(); await openLab(); await selectExperiment(first.id);
  expect(historyById(await read('/api/experiments'))).toEqual(savedHistory);
  expect(requests.filter(item => item.method === 'POST')).toHaveLength(posts);
  await closeDesktop(); await launch(); await selectExperiment(first.id);
  expect(historyById(await read('/api/experiments'))).toEqual(savedHistory);
  expect(await read(experimentPath(first.id))).toEqual(first);
  expect(requests.filter(item => item.method === 'POST')).toHaveLength(posts);
  checks.push('Reload and actual Desktop/backend restart preserve history and old observations without implicit replay');
  // Remove executable discovery only in this disposable App environment. This
  // invokes the real unavailable-engine branch, not a fake solver implementation.
  await closeDesktop();
  const emptyPath = resolve(temp, 'empty-path'); await mkdir(emptyPath);
  env.PATH = emptyPath; env.PERO_APP_PYTHON = pythonPath;
  await launch();
  const unavailable = await read('/api/templates');
  expect(unavailable.capabilities.find(item => item.engine === 'ngspice').available).toBe(false);
  const filter = unavailable.templates.find(item => item.engine === 'ngspice');
  await chooseSelect(frame, 'Template', filter.id);
  await expect(frame.getByText(/ngspice is unavailable/)).toBeVisible();
  await frame.getByLabel('Candidate budget', { exact: true }).fill('1');
  const missing = await action('Freeze specification', '/api/experiments');
  await action('Run bounded search', `${experimentPath(missing.id)}/search`);
  const failedSearch = await settled(missing.id);
  expect(failedSearch.status).toBe('failed');
  expect(failedSearch.trials.every(trial => trial.status === 'failed' && trial.observation === null)).toBe(true);
  await expect(frame.getByRole('alert').filter({ hasText: 'One or more solver attempts failed' })).toBeVisible();
  await expect(frame.locator('.response-panel').getByRole('alert')).toContainText('EngineUnavailable');
  await action('Lock candidate', `${experimentPath(missing.id)}/lock`);
  await action('Verify locked candidate', `${experimentPath(missing.id)}/verify`);
  const failedVerification = await settled(missing.id);
  expect(failedVerification.status).toBe('failed');
  expect(failedVerification.report.verdict).toBe('INCONCLUSIVE');
  const full = failedVerification.scenarios.filter(item => item.role === 'verification');
  expect(failedVerification.trials.filter(item => item.phase === 'verification').map(item => item.scenarioId).sort()).toEqual(full.map(item => item.id).sort());
  await assertFinalReport(failedVerification);
  expect(failedVerification.trials.filter(item => item.phase === 'verification').every(item => item.report?.verdict !== 'PASS')).toBe(true);
  await page.screenshot({ path: resolve(out, 'engine-unavailable.png') });
  expect((await exportEvidence(missing.id)).experiment).toEqual(failedVerification);
  expect(await read(experimentPath(first.id))).toEqual(first);
  checks.push('Actual missing ngspice PATH: visible availability/error, failed execution with no invented observations, complete final denominator, INCONCLUSIVE and retained export');
  expect(errors).toEqual([]);
} catch (error) { failure = error; await captureFailure(error); }
finally {
  try { await closeDesktop(); } catch (error) { failure ||= error; await captureFailure(failure); }
  if (temp) try { await rm(temp, { recursive: true, force: true }); } catch (error) { failure ||= error; await captureFailure(failure); }
}
if (failure) throw failure;
await writeFile(resolve(out, 'result.json'), JSON.stringify({ status: 'passed', scope: 'real-local-numerical-development', realLLM: false,
  headless: process.env.PERO_CONTROL_LAB_HEADLESS === '1', checks, experiments, requests, errors, consoleErrors, cleanup, temporaryProfileRemoved: true }, null, 2));
console.log(JSON.stringify({ status: 'passed', checks }));
