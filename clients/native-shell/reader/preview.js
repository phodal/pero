import { getDocument } from 'pdfjs-dist/legacy/build/pdf.mjs';
import { WorkerMessageHandler } from 'pdfjs-dist/legacy/build/pdf.worker.mjs';

// Keep the PDF renderer in the isolated document. The iframe has no credentials.
globalThis.pdfjsWorker = { WorkerMessageHandler };
const canvas = document.querySelector('canvas');
const status = document.querySelector('[role=status]');
const pageText = document.querySelector('#page-text');
const messages = document.querySelector('nav').dataset;
const previous = document.querySelector('#previous');
const next = document.querySelector('#next');

async function open() {
  const data = Uint8Array.from(atob(document.querySelector('#source').textContent), char => char.charCodeAt(0));
  const pdf = await getDocument({ data, isEvalSupported: false, useSystemFonts: true, enableXfa: false }).promise;
  const highlight = JSON.parse(document.querySelector('#highlight').textContent);
  let number = highlight?.page ?? 1;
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
      if (highlight?.page === number) {
        const [left, bottom, right, top] = page.view;
        const context = canvas.getContext('2d');
        context.fillStyle = 'rgba(243, 185, 39, .36)';
        for (const rect of highlight.rects) {
          const x = left + rect.x * (right - left);
          const y = top - rect.y * (top - bottom);
          const [x1, y1] = viewport.convertToViewportPoint(x, y);
          const [x2, y2] = viewport.convertToViewportPoint(x + rect.width * (right - left), y - rect.height * (top - bottom));
          context.fillRect(scale * Math.min(x1, x2), scale * Math.min(y1, y2),
            scale * Math.abs(x1 - x2), scale * Math.abs(y1 - y2));
        }
      }
      window.nsh?.postMessage(JSON.stringify({ type: 'paper-page', page: number }));
      const text = await page.getTextContent().catch(() => undefined);
      pageText.textContent = text?.items.map(item => 'str' in item ? item.str + (item.hasEOL ? '\n' : ' ') : '').join('') ?? '';
      status.textContent = messages.pageCount.replace('{page}', String(number)).replace('{total}', String(pdf.numPages));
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
  status.textContent = messages.renderError;
}

open().catch(fail);
