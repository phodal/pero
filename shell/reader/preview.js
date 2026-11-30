import { getDocument } from 'pdfjs-dist/legacy/build/pdf.mjs';
import { WorkerMessageHandler } from 'pdfjs-dist/legacy/build/pdf.worker.mjs';

// Keep the PDF renderer in the isolated document. The iframe has no credentials.
globalThis.pdfjsWorker = { WorkerMessageHandler };
const canvas = document.querySelector('canvas');
const status = document.querySelector('[role=status]');
const pageText = document.querySelector('#page-text');
const previous = document.querySelector('#previous');
const next = document.querySelector('#next');

async function open() {
  const data = Uint8Array.from(atob(document.querySelector('#source').textContent), char => char.charCodeAt(0));
  const pdf = await getDocument({ data, isEvalSupported: false, useSystemFonts: true, enableXfa: false }).promise;
  let number = 1;
  let renderedWidth = 0;
  let rendering = false;
  const width = () => document.documentElement.clientWidth;

  async function render() {
    if (rendering || width() <= 24) return;
    renderedWidth = width();
    rendering = true;
    previous.disabled = next.disabled = true;
    pageText.textContent = '';
    try {
      const page = await pdf.getPage(number);
      const original = page.getViewport({ scale: 1 });
      const viewport = page.getViewport({ scale: Math.min(renderedWidth - 24, 1200) / original.width });
      const scale = window.devicePixelRatio || 1;
      canvas.width = Math.ceil(viewport.width * scale);
      canvas.height = Math.ceil(viewport.height * scale);
      canvas.style.width = viewport.width + 'px';
      canvas.style.height = viewport.height + 'px';
      await page.render({ canvas, viewport, transform: [scale, 0, 0, scale, 0, 0] }).promise;
      const text = await page.getTextContent().catch(() => undefined);
      pageText.textContent = text?.items.map(item => 'str' in item ? item.str + (item.hasEOL ? '\n' : ' ') : '').join('') ?? '';
      status.textContent = `Page ${number} of ${pdf.numPages}`;
      previous.disabled = number === 1;
      next.disabled = number === pdf.numPages;
    } catch {
      fail();
    } finally {
      rendering = false;
      if (width() !== renderedWidth) void render();
    }
  }

  previous.onclick = () => { number--; void render(); };
  next.onclick = () => { number++; void render(); };
  const observer = new ResizeObserver(() => {
    if (width() !== renderedWidth) void render();
  });
  observer.observe(document.documentElement);
  await render();
}

function fail() {
  status.textContent = 'Unable to render this PDF.';
}

open().catch(fail);
