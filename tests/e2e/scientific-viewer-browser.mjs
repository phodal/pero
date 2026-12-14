// Browser acceptance against the shipped bundle, real IndexedDB and real local RDKit.
// No Electron/GPUI, signed installer, Agent review or scientific-validity claim.
import { createInterface } from 'node:readline';
import { createHash } from 'node:crypto';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { scientificViewerPreview } from '../fixtures/scientific-viewer-browser.mjs';

const root = resolve(import.meta.dirname, '../..');
const preview = await scientificViewerPreview();
if (process.argv.includes('--serve')) {
  console.log(JSON.stringify({ ...preview, close: undefined }));
  try { for await (const line of createInterface({ input: process.stdin })) if (line === 'stop') break; }
  finally { await preview.close(); process.stdin.pause(); }
} else {
  const { chromium, expect } = await import('@playwright/test');
  const out = resolve(process.env.PERO_VIEWER_TEST_OUTPUT || resolve(root, 'test-results/scientific-viewer-browser'));
  await mkdir(out, { recursive: true });
  const errors = [], checks = [];
  let browser, page, phase = 'launch';
  try {
    browser = await chromium.launch({ ...(process.env.PERO_CHROMIUM_PATH ? { executablePath: process.env.PERO_CHROMIUM_PATH } : {}), headless: true });
    page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    page.on('pageerror', error => errors.push(error.message));
    await page.route('**/*', route => route.request().url().startsWith(preview.url) ? route.continue() : route.abort());
    await page.goto(preview.url);
    const app = page.frameLocator('iframe[title="scientific-viewer"]');
    const example = async name => {
      await app.getByRole('button', { name: 'Examples', exact: true }).click();
      await app.getByRole('menuitem', { name, exact: true }).click();
      await expect(app.getByRole('button', { name: 'Current file', exact: true })).toHaveText(name);
      await expect(app.getByText('Synthetic example, unverified', { exact: true })).toBeVisible();
    };
    const capture = name => page.locator('iframe').screenshot({ path: resolve(out, `${name}.png`) });
    const noOverflow = async () => expect(await app.locator('html').evaluate(element => element.scrollWidth <= element.clientWidth + 1)).toBe(true);
    phase = 'pdf-preview';
    await example('sample.pdf');
    const pdf = app.getByRole('region', { name: 'sample.pdf', exact: true });
    const firstPage = pdf.getByLabel('sample.pdf, page 1', { exact: true });
    await expect(firstPage).toBeVisible();
    expect(await firstPage.evaluate(canvas => {
      const { data } = canvas.getContext('2d').getImageData(0, 0, canvas.width, canvas.height);
      return data.some((value, index) => index % 4 === 0 && value < 128 && data[index + 3] === 255);
    })).toBe(true);
    await expect(pdf.getByRole('navigation')).toHaveCount(0);
    await expect(pdf.locator('button, input, textarea, details')).toHaveCount(0);
    await capture('pdf-preview-light');
    await page.getByLabel('Theme').selectOption('dark');
    await page.setViewportSize({ width: 390, height: 760 });
    await expect.poll(async () => (await firstPage.boundingBox())?.width).toBeLessThan(390);
    await noOverflow();
    await capture('pdf-preview-narrow-dark');

    const printPage = await browser.newPage();
    await printPage.setContent('<p>First page</p><p style="break-before: page">Second page</p>');
    const twoPages = await printPage.pdf();
    await printPage.close();
    const importFile = app.getByLabel('Import file', { exact: true });
    await importFile.setInputFiles({ name: 'two-pages.pdf', mimeType: 'application/pdf', buffer: twoPages });
    const pages = app.getByRole('region', { name: 'two-pages.pdf', exact: true });
    const previous = pages.getByRole('button', { name: 'Previous', exact: true });
    const next = pages.getByRole('button', { name: 'Next', exact: true });
    await expect(pages.getByLabel('two-pages.pdf, page 1', { exact: true })).toBeVisible();
    await expect(previous).toBeDisabled();
    await next.press('Enter');
    await expect(pages.getByLabel('two-pages.pdf, page 2', { exact: true })).toBeVisible();
    await expect(next).toBeDisabled();
    await previous.press('Enter');
    await expect(pages.getByLabel('two-pages.pdf, page 1', { exact: true })).toBeVisible();
    await importFile.setInputFiles({ name: 'broken.pdf', mimeType: 'application/pdf', buffer: Buffer.from('%PDF-1.4\n') });
    await expect(app.getByRole('region', { name: 'broken.pdf', exact: true }).getByRole('alert')).toBeVisible();
    await example('sample.pdf');
    await expect(firstPage).toBeVisible();
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.getByLabel('Theme').selectOption('light');
    checks.push('PDF.js renders the single-page sample without controls, supports keyboard paging for multiple pages and recovers after an invalid PDF');

    phase = 'plasmid-maps';
    for (const [name, length, accession] of [['pACYC184', '4,245', 'X06403.1'], ['pUC19', '2,686', 'M77789.2'], ['pBR322', '4,361', 'J01749.1']]) {
      const filename = `${name}.gb`;
      await app.getByRole('button', { name: 'Examples', exact: true }).click();
      await app.getByRole('menuitem', { name: filename, exact: true }).click();
      await expect(app.getByRole('button', { name: 'Current file', exact: true })).toHaveText(filename);
      await expect(app.getByText(`${length} bp · ${accession}`)).toBeVisible();
      await expect(app.getByRole('group', { name: 'Circular plasmid map' })).toBeVisible();
    }
    const circularMap = app.getByRole('group', { name: 'Circular plasmid map' });
    await expect(circularMap.getByRole('button', { name: 'BspDI / ClaI · 24|25' })).toBeVisible();
    const hindIII = circularMap.getByRole('button', { name: 'HindIII · 29|30' });
    await hindIII.press('Enter');
    await expect(app.getByRole('status').filter({ hasText: 'HindIII · 5′ 29|30 · 3′ 33|34' })).toBeVisible();
    await expect(app.getByText('29–34 · + · 6 bp')).toBeVisible();
    await expect(circularMap.getByRole('button', { name: 'EcoRI · 4359|4360' })).toBeVisible();
    const displayedTet = await app.locator('.sequence-residue[data-protein="tet"]').allTextContents();
    expect(displayedTet.join('').replace(/\s/g, '')).toMatch(/^MKSNNALIVILGTVTLDAVGIGLVMPVLPGLLRD/);
    const cutToggle = app.getByRole('button', { name: 'Predicted cut sites' });
    await cutToggle.click();
    await expect(hindIII).toHaveCount(0);
    await cutToggle.click();
    await expect(hindIII).toBeVisible();
    const proteinToggle = app.getByRole('button', { name: 'CDS translation' });
    await proteinToggle.click();
    await expect(app.locator('.sequence-residue')).toHaveCount(0);
    await proteinToggle.click();
    await expect(app.locator('.sequence-residue[data-protein="tet"]').first()).toHaveText('M');
    await capture('pbr322-benchling-comparison');
    await circularMap.getByRole('button', { name: 'bla', exact: true }).filter({ hasText: 'bla · CDS' }).press('Enter');
    await expect(app.getByText('3293–4153 · − · 861 bp')).toBeVisible();
    await expect(circularMap.locator('.sequence-map-selection')).toHaveCount(1);
    const find = app.getByRole('searchbox', { name: 'Find bases, coordinates or annotations' });
    await find.fill('1–12');
    await find.press('Enter');
    await expect(app.getByText('1–12 · + · 12 bp')).toBeVisible();
    const line = app.locator('.sequence-base-text[data-base-start="0"][data-strand="+"]');
    const box = await line.boundingBox();
    if (!box) throw new Error('First sequence row was not revealed');
    const char = box.width / Number(await line.getAttribute('data-base-count'));
    await page.mouse.move(box.x + char * 2.5, box.y + box.height / 2);
    await page.mouse.down();
    await page.mouse.move(box.x + char * 8.5, box.y + box.height / 2, { steps: 6 });
    await page.mouse.up();
    await expect(app.getByText('3–9 · + · 7 bp')).toBeVisible();
    await expect(circularMap.locator('.sequence-map-selection')).toHaveCount(1);
    await capture('pbr322-plasmid');
    await app.getByRole('radio', { name: 'Linear map' }).click();
    await expect(app.getByRole('group', { name: 'Linear sequence map' }).locator('.sequence-map-selection')).toHaveCount(1);
    await page.getByLabel('Theme').selectOption('dark');
    await page.setViewportSize({ width: 390, height: 760 });
    await app.getByRole('radio', { name: 'Plasmid' }).click();
    await expect(app.locator('.sequence-split')).toHaveAttribute('data-stacked', '');
    await noOverflow();
    await app.locator('#sequence-map').evaluate(pane => pane.scrollIntoView({ block: 'end' }));
    await capture('pbr322-plasmid-narrow-dark');
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.getByLabel('Theme').selectOption('light');
    checks.push('Three public GenBank examples; pBR322 cut-site and translation tracks, reverse-strand map navigation, coordinate search, drag selection, map switching and narrow dark preview');

    phase = 'molecules';
    await example('solvents.smi');
    await expect(app.getByRole('img', { name: 'Molecule 1', exact: true })).toBeVisible({ timeout: 30000 });
    await expect(app.getByRole('button', { name: /^Select Molecule / })).toHaveCount(3);
    // Shared illustration CSS must never position imported structures over the workbench.
    for (let index = 1; index <= 3; index++) {
      const card = await app.getByRole('button', { name: `Select Molecule ${index}`, exact: true }).boundingBox();
      const image = await app.getByRole('img', { name: `Molecule ${index}`, exact: true }).boundingBox();
      expect(image.x).toBeGreaterThanOrEqual(card.x);
      expect(image.y).toBeGreaterThanOrEqual(card.y);
      expect(image.x + image.width).toBeLessThanOrEqual(card.x + card.width + 1);
      expect(image.y + image.height).toBeLessThanOrEqual(card.y + card.height + 1);
    }
    await app.getByRole('button', { name: 'Select Molecule 3', exact: true }).click();
    const ethanol = app.getByRole('button', { name: 'Select Molecule 2', exact: true });
    await ethanol.focus(); await page.keyboard.press('Enter');
    await expect(ethanol).toHaveAttribute('aria-pressed', 'true');
    const details = app.getByRole('complementary', { name: 'Molecule details', exact: true });
    await expect(details.getByRole('heading', { name: 'Molecule 2', exact: true })).toBeVisible();
    await expect(details.getByText('CCO', { exact: true })).toBeVisible();
    await expect(details).toContainText('Molar mass');
    await expect(details).toContainText(/46\.0[67]/);
    const separator = app.getByRole('separator', { name: 'Resize molecule details', exact: true });
    await separator.focus(); const before = await separator.getAttribute('aria-valuenow');
    await page.keyboard.press('ArrowLeft');
    await expect(separator).not.toHaveAttribute('aria-valuenow', before);
    await ethanol.click();
    await noOverflow(); await capture('molecules-light');
    checks.push('Real RDKit structures and selected ethanol descriptors; keyboard selection and SDK splitter');

    phase = 'numeric-chart';
    await example('diffraction.csv');
    await expect(app.getByRole('tab', { name: 'Chart', exact: true })).toHaveAttribute('aria-selected', 'true');
    await expect(app.getByRole('img', { name: 'Chart of intensity against 2theta[deg]', exact: true })).toBeVisible();
    await expect(app.locator('.numeric-point')).toHaveCount(4);
    await app.getByRole('img', { name: 'Chart of intensity against 2theta[deg]', exact: true }).focus();
    await page.keyboard.press('ArrowRight');
    await expect(app.locator('.numeric-chart-caption output')).toHaveText('Row 2: 2theta[deg] 20, intensity 8');
    await capture('diffraction-chart');
    await app.getByRole('tab', { name: 'Table', exact: true }).click();
    await expect(app.getByRole('table', { name: 'diffraction.csv data', exact: true }).locator('tbody tr')).toHaveCount(4);
    await expect(app.getByText('Showing up to 200 rows', { exact: true })).toHaveCount(0);
    await example('voltage-gaps.csv');
    await expect(app.locator('.numeric-point')).toHaveCount(2);
    const path = await app.locator('.numeric-series').getAttribute('d');
    expect(path.match(/M/g)).toHaveLength(2); expect(path).not.toMatch(/L/);
    await expect(app.locator('.numeric-metadata')).toContainText('1 missing value');
    await expect(app.getByRole('alert')).toContainText('1 missing or nonnumeric pairs; gaps are not interpolated.');
    await expect(app.locator('.numeric-chart-caption')).toContainText('2 of 3 numeric pairs');
    await capture('voltage-gaps-chart');
    await app.getByRole('tab', { name: 'Table', exact: true }).click();
    await expect(app.getByRole('cell', { name: 'Missing', exact: true })).toHaveCount(1);
    await capture('voltage-missing-table');
    await app.getByRole('tab', { name: 'Chart', exact: true }).click();
    await app.getByRole('button', { name: 'X axis', exact: true }).click();
    await app.getByRole('listbox', { name: 'X axis', exact: true }).getByRole('option', { name: 'voltage[V]', exact: true }).click();
    await app.getByRole('button', { name: 'Y axis', exact: true }).click();
    await app.getByRole('listbox', { name: 'Y axis', exact: true }).getByRole('option', { name: 'time[s]', exact: true }).click();
    await expect(app.getByRole('img', { name: 'Chart of time[s] against voltage[V]', exact: true })).toBeVisible();
    await app.getByRole('tab', { name: 'Table', exact: true }).click();
    await app.getByRole('tab', { name: 'Chart', exact: true }).click();
    await expect(app.getByRole('button', { name: 'X axis', exact: true })).toHaveText('voltage[V]');
    await expect(app.getByRole('button', { name: 'Y axis', exact: true })).toHaveText('time[s]');
    checks.push('Labeled chart from exact numeric inputs; missing rows remain discontinuities and visible table cells; axis selection retained');

    phase = 'import-and-pagination';
    const long = 'time[s],signal[V]\n' + Array.from({ length: 205 }, (_, i) => `${i},${i / 10}`).join('\n') + '\n';
    await app.locator('input[type=file][aria-label="Import file"]').setInputFiles({ name: '205-observations.csv', mimeType: 'text/csv', buffer: Buffer.from(long) });
    await expect(app.getByRole('button', { name: 'Current file', exact: true })).toHaveText('205-observations.csv');
    await app.getByRole('tab', { name: 'Table', exact: true }).click();
    await expect(app.getByRole('table').locator('tbody tr')).toHaveCount(100);
    await app.getByRole('button', { name: 'Next page', exact: true }).click();
    await app.getByRole('button', { name: 'Next page', exact: true }).click();
    await expect(app.getByRole('table').locator('tbody tr')).toHaveCount(5);
    await expect(app.getByText('Rows 201–205 of 205', { exact: true })).toBeVisible();
    await expect(app.getByRole('button', { name: 'Next page', exact: true })).toBeDisabled();
    await page.reload();
    await app.getByRole('button', { name: 'Current file', exact: true }).click();
    await app.getByRole('option', { name: '205-observations.csv', exact: true }).click();
    await expect(app.locator('.numeric-point')).toHaveCount(205);
    checks.push('Native file import persists exact 205 rows through IndexedDB reload; every row reachable by pagination');

    phase = 'invalid-and-recovery';
    await example('invalid-molecules.smi');
    await expect(app.getByRole('alert')).toContainText('Invalid molecule', { timeout: 30000 });
    await expect(app.getByRole('img', { name: 'Molecule 1', exact: true })).toBeVisible();
    await app.locator('input[type=file][aria-label="Import file"]').setInputFiles({ name: 'empty.smi', mimeType: 'text/plain', buffer: Buffer.from(' \n\t\n') });
    await expect(app.getByRole('alert')).toContainText('No molecule records');
    await expect(app.getByRole('button', { name: 'Retry molecule preview', exact: true })).toBeVisible();
    await example('solvents.smi');
    await expect(app.getByRole('img', { name: 'Molecule 3', exact: true })).toBeVisible({ timeout: 30000 });
    checks.push('Per-record RDKit failure remains visible; empty-file error and subsequent import recovery');

    phase = 'notebook-math';
    const mathNotebook = {
      nbformat: 4, nbformat_minor: 5, metadata: {},
      cells: [{ id: 'math', cell_type: 'markdown', metadata: {}, source: ['$$1 + 1 = 2$$'] }],
    };
    await importFile.setInputFiles({
      name: 'math.ipynb', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(mathNotebook)),
    });
    const math = app.getByRole('region', { name: 'Notebook preview', exact: true }).locator('mjx-container');
    await expect(math).toBeVisible({ timeout: 30000 });
    await expect(math.locator('math')).toHaveText('1+1=2');
    checks.push('The isolated production bundle typesets notebook TeX with no external network');

    phase = 'theme-and-narrow';
    await app.getByRole('button', { name: 'Current file', exact: true }).click();
    await app.getByRole('option', { name: 'solvents.smi', exact: true }).click();
    const molecule = app.getByRole('img', { name: 'Molecule 3', exact: true });
    await expect(molecule).toBeVisible({ timeout: 30000 });
    await page.getByLabel('Theme', { exact: true }).selectOption('dark');
    await expect(app.locator('html')).toHaveAttribute('data-theme', 'pero-dark');
    await expect(separator).toBeVisible();
    await capture('molecules-dark');
    await page.setViewportSize({ width: 390, height: 844 });
    await expect(molecule).toBeVisible();
    await expect(app.getByRole('separator')).toHaveCount(0);
    await noOverflow(); await capture('molecules-dark-narrow');
    await example('voltage-gaps.csv');
    await expect(app.locator('.numeric-point')).toHaveCount(2);
    await noOverflow(); await capture('chart-dark-narrow');
    await app.getByRole('tab', { name: 'Table', exact: true }).click();
    await expect(app.getByRole('cell', { name: 'Missing', exact: true })).toBeVisible();
    await noOverflow(); await capture('table-dark-narrow');
    checks.push('Real SDK dark theme; 390px stacked molecule panes, chart/table and no document overflow');
    expect(errors).toEqual([]);
    await writeFile(resolve(out, 'result.json'), JSON.stringify({ scope: 'Production App bundle in Chromium with real local RDKit and IndexedDB; Desktop transport replaced by fixture', engine: preview.engine, checks, errors,
      bundleSha256: createHash('sha256').update(await readFile(resolve(root, 'apps/scientific-viewer/dist/index.js'))).digest('hex'),
      exclusions: ['Electron/GPUI integration', 'PDF/Agent/evidence workflow', 'scientific validity', 'signed package or cross-platform certification'] }, null, 2));
    console.log(JSON.stringify({ passed: checks.length, engine: preview.engine, output: out }));
  } catch (error) {
    if (page) await page.screenshot({ path: resolve(out, 'failure.png') }).catch(() => {});
    await writeFile(resolve(out, 'failure.json'), JSON.stringify({ phase, checks, errors, error: String(error.stack || error) }, null, 2));
    throw error;
  } finally { await browser?.close(); await preview.close(); }
}
