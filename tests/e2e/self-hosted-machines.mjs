// Scoped Desktop -> Go/PostgreSQL -> enrolled independent Worker acceptance.
// ACP fixture proves transport/execution controls, not scientific acceptance.
import { expect } from '@playwright/test';
import { electron } from './electron.mjs';
import { writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { setupSelfHostedMachines } from './self-hosted-machines-fixture.mjs';

export async function setup(database) {
  const installed = process.env.PERO_TEST_INSTALLED_ELECTRON_EXECUTABLE;
  const fixture = await setupSelfHostedMachines(database, {
    workerBinary: process.env.PERO_WORKER_BIN,
    serverBinary: process.env.PERO_TEST_SERVER_BINARY,
  });
  const { root, out, temp, url, client, agents } = fixture;
  const env = { ...fixture.env, PERO_CLOUD_URL: url, PERO_CLIENT_TOKEN: client.token,
    PERO_DESKTOP_DATA_DIR: resolve(temp, 'profile'), PERO_SETTINGS_PATH: resolve(temp, 'settings.json'),
    PERO_HISTORY_PATH: resolve(temp, 'history.jsonl'), PERO_AGENTS_FILE: agents, PERO_LOCALE: 'zh-CN' };
  let app;
  const close = async () => {
    try { if (app) await app.close(); }
    finally { await fixture.close(); }
  };
  try {
    app = await electron.launch({
      executablePath: installed || process.env.PERO_TEST_ELECTRON_EXECUTABLE,
      args: installed ? ['--use-mock-keychain'] : [resolve(root, 'clients/electron')],
      cwd: installed ? temp : root,
      env,
    });
    await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1280, 900));
    const page = await app.firstWindow();
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    const state = () => page.evaluate(() => window.peroDiagnostics ? JSON.parse(window.peroDiagnostics.snapshot()) : { ready: false });
    await expect.poll(async () => (await state()).ready, { timeout: 60000 }).toBe(true);
    await page.locator('#loading').waitFor({ state: 'detached', timeout: 60000 });
    await app.evaluate(({ Menu }) => Menu.getApplicationMenu().getMenuItemById('remote-tasks').click());
    await expect.poll(async () => (await state()).remote.state.workers.length, { timeout: 15000 }).toBe(3);
    expect((await state()).remote.state.identity.role).toBe('client');
    const frame = () => page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
    const screenshot = async name => { await frame(); return page.screenshot({ path: resolve(out, `${name}.png`), scale: 'css' }); };
    return { ...fixture, app, page, state, screenshot, close, frame, errors };
  } catch (error) {
    console.error(fixture.logs());
    await close();
    throw error;
  }
}

export async function run(database) {
  const test = await setup(database);
  const { page, app, state, screenshot } = test;
  const click = async (x,y) => { await page.mouse.click(x,y); await test.frame(); };
  const until = fn => expect.poll(async () => fn(await state()), { timeout: 30000 });
  const waitForStableFrame = async () => {
    let previous;
    await expect.poll(async () => {
      const pixels = await page.screenshot({ scale: 'css' });
      const unchanged = previous?.equals(pixels) ?? false;
      previous = pixels;
      return unchanged;
    }, { timeout: 5000, intervals: [100] }).toBe(true);
  };
  const create = async (title, prompt, retry = false) => {
    await click(1228, 138);
    await until(s => s.remote.creating).toBe(true);
    await test.frame();
    await page.keyboard.insertText(title);
    await click(800, 300); await page.keyboard.insertText(prompt);
    await until(s => s.remote.prompt).toBe(prompt);
    await click(800, 455); await page.keyboard.insertText('返回回复并保留执行事件');
    await until(s => s.remote.acceptance).toBe('返回回复并保留执行事件');
    await click(1050, 545);
    await page.keyboard.press('ControlOrMeta+a');
    await page.keyboard.insertText('repo');
    await until(s => s.remote.workspace).toBe('repo');
    await click(670, 600);
    await until(s => s.remote.agent).toBe('fixture');
    await click(805, 656);
    await until(s => s.remote.target_worker).toBe(test.chosen.worker.id);
    expect((await state()).remote.workspace).toBe('repo');
    expect((await state()).remote.agent).toBe('fixture');
    await screenshot('create-form');
    await click(665, 692);
    if (retry) {
      await until(s => !!s.remote.state.error).toBe(true);
      expect((await state()).remote.creating).toBe(true);
      expect((await state()).remote.title).toBe(title);
      expect((await state()).remote.prompt).toBe(prompt);
      await screenshot('creation-retry');
      await click(665, (await state()).remote.state.error ? 731 : 692);
    }
    await until(s => s.remote.creating).toBe(false);
    await until(s => s.remote.state.detail?.task.title).toBe(title);
    const created = (await state()).remote.state.detail.task;
    expect(created.claimed_by.id).toBe((await state()).remote.state.identity.id);
    // Open the real task tab; creation itself leaves the task list visible.
    await click(400, 283);
    await test.frame();
    await screenshot('target-detail');
    return created;
  };
  try {
    await screenshot('initial');
    const completed = await create('自托管机器验收', '你好，请返回 fixture 回复', true);
    expect(test.creationAttempts.length).toBe(2);
    expect(test.creationAttempts[0]).toEqual(test.creationAttempts[1]);
    expect((await state()).remote.state.tasks.length).toBe(1);
    await click(815, 400);
    await until(s => s.remote.target_worker).toBe(test.chosen.worker.id);
    await click(848, 428);
    await until(s => s.remote.state.detail?.task.state).toBe('queued');
    await test.assertTarget();
    const worker = test.startWorker();
    await until(s => s.remote.state.detail?.task.state).toBe('succeeded');
    let detail = (await state()).remote.state.detail;
    expect(detail.run.worker_id).toBe(test.chosen.worker.id);
    expect(detail.events.some(event => event.kind === 'session_update')).toBe(true);
    await screenshot('completed');
    await test.stop(worker);
    await click(1252, 147);
    await test.frame();
    await create('停止自托管任务', 'wait');
    await click(815, 400);
    await click(848, 428);
    await until(s => s.remote.state.detail?.task.state).toBe('queued');
    test.startWorker();
    await until(s => s.remote.state.detail?.task.state).toBe('running');
    await screenshot('running');
    await until(s => s.remote.state.workers.find(w => w.id === test.chosen.worker.id)?.occupied).toBe(true);
    await click(668, 379);
    await until(s => s.remote.confirm_cancel !== null).toBe(true);
    await screenshot('cancel-confirmation');
    await click(938, 379);
    await until(s => s.remote.state.detail?.task.state).toBe('cancelled');
    await screenshot('cancelled');
    await click(58, 842);
    await click(91, 805);
    await until(s => s.settingsOpen).toBe(true);
    await waitForStableFrame();
    await click(331, 312);
    await waitForStableFrame();
    await screenshot('workers-idle');
    await app.evaluate(({ Menu }) => Menu.getApplicationMenu().getMenuItemById('locale-en').click());
    await until(s => s.locale).toBe('en');
    await page.evaluate(preferences => window.pero.sessionCommand({ method: 'settings.workbench', preferences }), { ...(await state()).preferences, appearance: 'dark' });
    await until(s => s.dark).toBe(true);
    await screenshot('workers-dark');
    await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].setSize(1000, 788));
    await screenshot('workers-narrow');
    await page.keyboard.press('Escape'); await until(s => s.settingsOpen).toBe(false); await test.frame();
    await app.evaluate(({ Menu }) => Menu.getApplicationMenu().getMenuItemById('remote-tasks').click());
    await test.frame();
    await waitForStableFrame();
    await screenshot('tasks-narrow');
    expect(test.errors).toEqual([]);
    const final = (await state()).remote;
    expect(final.state.tasks.length).toBe(2);
    await writeFile(resolve(test.out, 'result.json'), JSON.stringify({ checks: [
      'scoped client creation and atomic claim', 'lost creation response retry with same receipt',
      'explicit target excludes compatible spare', 'independent Worker ACP events',
      'online occupied and unknown observation', 'confirmed cancellation', 'light/dark/narrow',
    ], remote: final, errors: test.errors }, null, 2));
    console.log(JSON.stringify({ completed: completed.id, tasks: final.state.tasks.length, errors: test.errors }));
  } catch (error) {
    await screenshot('failure');
    console.error(JSON.stringify((await state()).remote));
    console.error(test.logs());
    throw error;
  } finally {
    await test.close();
  }
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) await run(process.env.PERO_TEST_DATABASE_URL);
