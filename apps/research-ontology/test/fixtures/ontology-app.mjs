/** Bundles the real App once per test file and opens it in Chromium against a fake Host, as the Desktop frames it. */
import assert from 'node:assert/strict';
import { after, before } from 'node:test';
import { mkdir, mkdtemp, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { resolve } from 'node:path';
import { build } from 'esbuild';
import { chromium, expect } from '@playwright/test';
import { appSdkAliases } from '../../../../scripts/build/app-sdk.mjs';
import { NOW, PROJECT_ID, ontologyHost, serveOntology } from './ontology-host.mjs';

const root = resolve(import.meta.dirname, '../../../..'), appRoot = resolve(root, 'apps/research-ontology');
export const screenshots = process.env.PERO_ONTOLOGY_SCREENSHOTS ?? resolve(root, 'test-results/research-ontology');

/** Registers the file's build and browser hooks; `open` is usable from the file's tests. */
export function ontologyApp() {
  let browser, directory, bundle, css, themes;
  before(async () => {
    await mkdir(screenshots, { recursive: true });
    directory = await mkdtemp(resolve(tmpdir(), 'pero-research-ontology-'));
    await build({ entryPoints: [resolve(appRoot, 'ui-src/frame.tsx')], outfile: resolve(directory, 'app.js'),
      bundle: true, platform: 'browser', format: 'esm', jsx: 'automatic', alias: appSdkAliases(root),
      nodePaths: [resolve(appRoot, 'node_modules')], loader: { '.woff2': 'dataurl', '.woff': 'dataurl', '.ttf': 'dataurl', '.svg': 'dataurl' },
      plugins: [{ name: 'app-react-runtime', setup(builder) {
        builder.onResolve({ filter: /^(react|react-dom)(\/|$)/ }, args => args.resolveDir === appRoot ? undefined : builder.resolve(args.path, { kind: args.kind, resolveDir: appRoot }));
      } }] });
    [bundle, css] = await Promise.all(['app.js', 'app.css'].map(name => readFile(resolve(directory, name))));
    /* The Host context only says light or dark; any other SDK theme reaches an App through the SDK's own `applyTheme`. */
    themes = (await build({ stdin: { contents: "import { applyTheme } from '@pero/app-sdk/themes'; globalThis.peroThemes = { applyTheme };", resolveDir: appRoot },
      bundle: true, platform: 'browser', format: 'iife', alias: appSdkAliases(root), write: false })).outputFiles[0].text;
    browser = await chromium.launch({ ...(process.env.PERO_CHROMIUM_EXECUTABLE ? { executablePath: process.env.PERO_CHROMIUM_EXECUTABLE } : {}), headless: true });
  });
  after(async () => { await browser?.close(); if (directory) await rm(directory, { recursive: true, force: true }); });

  /**
   * Opens the App as the Desktop does: an appearance context, then a Project (and optionally dataset) location.
   * `clock` installs Playwright's fake timers (frames included) instead of only fixing the date; `init` runs before the App.
   */
  async function open(t, { location = 'project/' + PROJECT_ID, locale = 'zh-CN', dark = false, host = ontologyHost(), waitForData = true, clock = false, init, scale = 1, touch = false } = {}) {
    const errors = [], consoleErrors = [];
    const server = await serveOntology({ bundle, css, host });
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: scale, locale, timezoneId: 'Asia/Shanghai', hasTouch: touch });
    const page = await context.newPage();
    page.on('pageerror', error => errors.push(error.message));
    page.on('console', message => { if (message.type() === 'error') consoleErrors.push(message.text()); });
    t.after(async () => { await context.close(); await server.close(); assert.deepEqual(errors, []); });
    if (clock) await page.clock.install({ time: NOW });
    else await page.clock.setFixedTime(NOW);
    await page.addInitScript({ content: themes });
    if (init) await page.addInitScript({ content: init });
    await page.goto(server.url);
    await expect(page.locator('.ontology-app')).toBeVisible();
    const post = message => page.evaluate(message => window.postMessage(message, '*'), message);
    const appearance = async (locale, dark) => {
      await post({ type: 'pero:app:context', context: { locale, dark, active: true } });
      await expect(page.locator('html')).toHaveAttribute('data-theme', dark ? 'pero-dark' : 'pero-light');
      await expect(page.locator('html')).toHaveAttribute('lang', locale);
    };
    await appearance(locale, dark);
    await post({ type: 'pero:app:location', location });
    if (waitForData) await expect(page.getByRole('tab', { name: locale === 'en' ? 'Graph' : '关系图' })).toBeVisible();
    /** An SDK theme id, or null to drop the html theme as `applyTheme(null)` does. */
    const theme = async id => { await page.evaluate(id => window.peroThemes.applyTheme(id), id); };
    /**
     * Cytoscape paints on animation frames, so a capture waits until every canvas has taken the current stage colour
     * (a theme change restyles it asynchronously) and its style transitions have finished, then two frames.
     */
    const shot = async (name, options = {}) => {
      await page.waitForFunction(() => [...document.querySelectorAll('[data-graph]')].every(node => {
        const cy = node._cyreg?.cy;
        if (!cy) throw new Error('No cytoscape instance on a mounted [data-graph]; the capture cannot wait for the canvas');
        const context = document.createElement('canvas').getContext('2d');
        const normal = value => { context.fillStyle = '#000000'; context.fillStyle = value; return context.fillStyle; };
        const stage = normal(getComputedStyle(node).getPropertyValue('--ontology-stage').trim());
        return cy.nodes().every(item => item.hasClass('neighborhood-anchor') || normal(item.style('background-color')) === stage) && !cy.elements().some(item => item.animated());
      }));
      await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
      await page.screenshot({ path: resolve(screenshots, name), animations: 'disabled', ...options });
    };
    return { page, host, post, appearance, theme, shot, consoleErrors };
  }
  return { open, browserVersion: () => browser.version() };
}
