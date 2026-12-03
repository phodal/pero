// The plan bar must render real Markdown steps: numbered pending markers,
// completed checks, wrapped step text, a scrolled long list, and one Execute
// prompt per plan path. Everything asserted here is observable from the app.
import { expect } from '@playwright/test';
import { electron } from './electron.mjs';
import { mkdir, mkdtemp, readFile, realpath, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { resolve } from 'node:path';

const root = resolve(process.env.PERO_CONTENT_TEST_ROOT || resolve(import.meta.dirname, '../..'));
const out = resolve(import.meta.dirname, '../../test-results/plan-step-marker/web');
const temp = await realpath(await mkdtemp(resolve(tmpdir(), 'pero-plan-marker-')));
const workspace = resolve(temp, 'workspace');
const plans = resolve(workspace, 'docs/exec-plans');
const capture = resolve(temp, 'acp-prompts.jsonl');
const planFile = resolve(plans, 'plan-fixture.md');
const longFile = resolve(plans, 'long-plan.md');
await mkdir(plans, { recursive: true });
await mkdir(out, { recursive: true });
await rm(resolve(out, 'failure.png'), { force: true });
await rm(resolve(out, 'failure.json'), { force: true });

const longStep = 'BETA: keep the existing source path stable during this deliberately long step, '
  + 'read the archived document before editing the workspace, then retain its audit evidence, '
  + 'the exact input digest and the final check marker OMEGA without truncating a word.';
const first = `# Fixture Plan To-dos\n\nDeliver the fixture plan in the workspace.\n\n`
  + `- [x] ALPHA: keep the existing source path stable.\n- [ ] ${longStep}\n`;
const editedStep = `${longStep} Edited after reopening.`;
const edited = `# Fixture Plan To-dos\n\nDeliver the reopened fixture plan.\n\n`
  + `- [x] ALPHA: keep the existing source path stable.\n- [x] ${editedStep}\n`;
await writeFile(planFile, first);
await writeFile(longFile, `# Long Plan\n\nFifty steps.\n\n${Array.from({ length: 50 }, (_, index) =>
  `- [${index < 12 ? 'x' : ' '}] Step ${index + 1}: review receipt ${index + 1} and retain its anchor.`).join('\n')}\n`);
await writeFile(resolve(temp, 'agents.json'), JSON.stringify([{ id: 'fixture', name: 'Plan fixture', command: process.execPath,
  args: [resolve(root, 'tests/fixtures/acp-agent.mjs'), '--composer', `--capture=${capture}`] }]));
await writeFile(resolve(temp, 'settings.json'), JSON.stringify({ chat_agent: 'fixture' }));
const env = {
  ...process.env,
  PERO_DESKTOP_DATA_DIR: resolve(temp, 'desktop'), PERO_LOCALE: 'en', PERO_APPS_ROOT: resolve(temp, 'apps'),
  PERO_SETTINGS_PATH: resolve(temp, 'settings.json'), PERO_HISTORY_PATH: resolve(temp, 'history.jsonl'),
  PERO_AGENTS_FILE: resolve(temp, 'agents.json'),
};
delete env.ELECTRON_RUN_AS_NODE;
const app = await electron.launch({ args: ['--use-mock-keychain', resolve(root, 'clients/electron')], cwd: root, env });
let page;
try {
  page = await app.firstWindow();
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  const state = () => page.evaluate(() => JSON.parse(window.peroDiagnostics.snapshot()));
  const plan = async () => (await state()).plan;
  const controls = async () => (await state()).planControls;
  const reader = async path => (await state()).documents.find(open => open.reader?.id === path)?.reader;
  const prompts = async () => (await readFile(capture, 'utf8').catch(() => ''))
    .split('\n').filter(Boolean).map(line => JSON.parse(line));
  const active = async () => { const value = await state(); return value.chats[value.activeChat]; };
  const paint = () => page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
  const open = async path => {
    // Workbench has no Open File entry point; citations issue this exact Host
    // command, and the opened File document is what renders the plan bar.
    await page.evaluate(target => window.pero.sessionCommand({
      method: 'documents', action: 'open', request_id: 'plan-fixture', path: target,
    }), path);
    await expect.poll(async () => !!(await reader(path))).toBe(true);
  };
  await page.waitForFunction(() => window.peroDiagnostics
    && JSON.parse(window.peroDiagnostics.snapshot()).connected && !document.getElementById('loading'), undefined, { timeout: 60000 });
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1000, 788));
  await paint();
  await app.evaluate(({ dialog }, target) => {
    dialog.showOpenDialog = async () => ({ canceled: false, filePaths: [target] });
  }, workspace);
  await page.evaluate(() => window.pero.chooseWorkspace());
  await expect.poll(async () => (await state()).workspace).toBe(workspace);

  await open(planFile);
  await expect.poll(async () => (await plan())?.total).toBe(2);
  await paint();
  expect(await plan()).toMatchObject({
    path: 'docs/exec-plans/plan-fixture.md', title: 'Fixture Plan To-dos', done: 1, total: 2,
  });
  expect((await plan()).rows).toEqual([
    { text: 'ALPHA: keep the existing source path stable.', done: true },
    { text: longStep, done: false },
  ]);
  let bounds = await controls();
  expect(bounds.bar.height).toBeLessThan(320);
  expect(bounds.todos.height).toBeLessThanOrEqual(181);
  expect(bounds['row-0'].y).toBeGreaterThanOrEqual(bounds.todos.y - 1);
  // The long step wraps, so it is taller than the single-line one above it.
  expect(bounds['row-1'].height).toBeGreaterThan(bounds['row-0'].height + 4);
  expect(bounds.execute.width).toBeGreaterThan(20);
  expect(bounds.execute.x + bounds.execute.width)
    .toBeLessThanOrEqual(await page.evaluate(() => innerWidth));
  const opened = await reader(planFile);
  expect(opened.bounds.y).toBeGreaterThanOrEqual(bounds.bar.y + bounds.bar.height - 1);
  expect(opened.bounds.height).toBeGreaterThan(200);
  await page.screenshot({ scale: 'css', path: resolve(out, 'wrapped-outline.png') });

  await writeFile(planFile, edited);
  await open(planFile);
  await expect.poll(async () => (await plan())?.done).toBe(2);
  await expect.poll(async () => (await plan())?.rows?.[1]?.text).toBe(editedStep);
  expect((await plan()).rows[0]).toEqual({ text: 'ALPHA: keep the existing source path stable.', done: true });
  expect((await reader(planFile)).id).toBe(opened.id);
  await page.screenshot({ scale: 'css', path: resolve(out, 'reopened-outline.png') });

  const execute = async () => {
    await expect.poll(async () => !!(await controls()).execute).toBe(true);
    const current = await controls();
    await page.mouse.click(current.execute.x + current.execute.width / 2, current.execute.y + current.execute.height / 2);
  };
  await execute();
  await expect.poll(async () => (await prompts()).length, { timeout: 15000 }).toBe(1);
  expect((await prompts())[0][0].text).toBe(
    `Execute the plan in docs/exec-plans/plan-fixture.md. Edit the workspace to carry it out. `
    + `Do not commit or push.\n\n${edited}`);
  await expect.poll(async () => (await active())?.state, { timeout: 15000 }).toBe('idle');
  const executed = await active();
  const chats = (await state()).chats.length;
  // Executing focuses the conversation, so the plan bar is only back after the
  // document is selected again.
  await open(planFile);
  await execute();
  await expect.poll(async () => (await active())?.id).toBe(executed.id);
  expect((await state()).chats.length).toBe(chats);
  expect((await prompts()).length).toBe(1);

  await open(longFile);
  await expect.poll(async () => (await plan())?.total).toBe(50);
  await paint();
  expect(await plan()).toMatchObject({
    path: 'docs/exec-plans/long-plan.md', title: 'Long Plan', done: 12, total: 50,
  });
  bounds = await controls();
  const bar = bounds.bar;
  const shown = row => !!row && row.y >= bar.y - 1 && row.y + row.height <= bar.y + bar.height + 1;
  expect(bounds.todos.height).toBeLessThanOrEqual(181);
  expect(bar.height).toBeLessThan(320);
  expect(bounds['row-0'].y).toBeGreaterThanOrEqual(bar.y - 1);
  expect(shown(bounds['row-49'])).toBe(false);
  const longReader = await reader(longFile);
  const geometry = longReader.bounds;
  expect(geometry.y).toBeGreaterThanOrEqual(bar.y + bar.height - 1);
  // Probes translate with the scrolled content, so visibility is read against
  // the bar's fixed frame rather than the list's own moving origin.
  const wheel = async delta => {
    await page.mouse.move(bounds.todos.x + bounds.todos.width / 2, bar.y + bar.height - 40);
    await page.mouse.wheel(0, delta);
    await paint();
  };
  for (let attempt = 0; attempt < 20 && !shown((await controls())['row-49']); attempt++) await wheel(400);
  expect(shown((await controls())['row-49'])).toBe(true);
  await page.screenshot({ scale: 'css', path: resolve(out, 'long-plan-end.png') });
  for (let attempt = 0; attempt < 20 && (await controls())['row-0'].y < bounds['row-0'].y - 1; attempt++) await wheel(-400);
  expect((await controls())['row-0'].y).toBeGreaterThanOrEqual(bounds['row-0'].y - 1);
  expect(shown((await controls())['row-49'])).toBe(false);
  expect((await reader(longFile)).bounds).toEqual(geometry);
  expect((await reader(longFile)).id).toBe(longReader.id);
  expect(errors).toEqual([]);
  await writeFile(resolve(out, 'result.json'), JSON.stringify({
    passed: true,
    workspace,
    plan: planFile,
    outline: await plan(),
    prompt: (await prompts())[0][0].text,
    promptCount: (await prompts()).length,
    chats: (await state()).chats.length,
    longList: { todoCount: 50, bar: bounds.bar, todos: bounds.todos },
    checks: [
      'plan bar renders title, progress and mixed step markers',
      'long step wraps above the retained reader',
      'reopening updated Markdown refreshes the outline',
      'visible Execute sends the reopened document over ACP',
      'same plan reopens the same conversation',
      '50-step list scrolls to the last step and back',
      'reader geometry and document identity survive list scrolling',
    ],
    errors,
  }, null, 2));
  console.log('Plan markers passed: wrapped steps, refreshed outline, one Execute prompt per plan, scrolled 50-step list.');
} catch (error) {
  if (page) {
    await page.screenshot({ scale: 'css', path: resolve(out, 'failure.png') });
    await writeFile(resolve(out, 'failure.json'), JSON.stringify({
      state: JSON.parse(await page.evaluate(() => window.peroDiagnostics.snapshot()).catch(() => '{}')),
    }));
  }
  throw error;
} finally {
  await app.close();
}
