import { t } from 'nsh/i18n';
export type HighlightRect = { x: number; y: number; width: number; height: number };
export type Highlight = { id: string; page: number; quote: string; note: string; rects: HighlightRect[] };
export type HighlightPage = { documentId: string; revision: string; page: number; pages: number; text: string; annotations: Highlight[] };
export type HighlightRequest = { action: 'read' | 'create'; page: number; start?: number; end?: number; note?: string };

export function highlightDocument(page: HighlightPage) {
  const payload = JSON.stringify(page).replaceAll('<', '\\u003c');
  return `<!doctype html><html lang="${t('document_language')}"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none';script-src 'unsafe-inline';style-src 'unsafe-inline';form-action 'none';base-uri 'none'">
<style>:root{color-scheme:light dark}body{max-width:50rem;margin:0 auto;padding:12px 18px 32px;font:16px/1.5 system-ui;color:CanvasText;background:Canvas}
nav{display:flex;align-items:center;justify-content:space-between}button,textarea{font:inherit}button{min-height:44px}
#text{white-space:pre-wrap;overflow-wrap:anywhere;font-family:Georgia,serif;user-select:text}textarea{display:block;width:100%;box-sizing:border-box}
h2{font-size:1.05rem;margin:20px 0 8px}.entry{border:0;background:transparent;color:inherit;text-align:left;display:block;padding:8px 0;width:100%}
small{display:block;color:GrayText}button:disabled{opacity:.5}</style>
<nav><button id="prev">${t('previous_page')}</button><span id="number"></span><button id="next">${t('next_page')}</button></nav>
<h2>${t('page_text')}</h2><p id="text" tabindex="0"></p>
<label>${t('optional_note')}<textarea id="note" rows="2" maxlength="4000"></textarea></label>
<button id="save" disabled>${t('save_highlight')}</button><p id="selection" role="status">${t('select_passage')}</p>
<h2>${t('saved_highlights')}</h2><div id="list"></div><script type="application/json" id="value">${payload}</script>
<script>
const byId = id => document.getElementById(id);
const page = JSON.parse(byId('value').textContent);
const send = message => window.nsh.postMessage(JSON.stringify(message));
byId('number').textContent = ${JSON.stringify(t('pdf_page_counter', { page: page.page, total: page.pages }))};
byId('prev').disabled = page.page === 1;
byId('next').disabled = page.page === page.pages;
byId('prev').onclick = () => send({ action: 'read', page: page.page - 1 });
byId('next').onclick = () => send({ action: 'read', page: page.page + 1 });

const text = byId('text');
text.textContent = page.text;
if (!page.text.trim()) byId('selection').textContent = ${JSON.stringify(t('no_selectable_text'))};
let selected;
document.addEventListener('selectionchange', () => {
  const selection = window.getSelection();
  if (!selection.rangeCount || selection.isCollapsed) return;
  const range = selection.getRangeAt(0);
  if (range.startContainer !== text.firstChild || range.endContainer !== text.firstChild) return;
  const quote = range.toString();
  if (!quote.trim()) return;
  // DOM ranges count UTF-16 units. Paper Agent's offsets count Unicode code points.
  selected = {
    start: [...page.text.slice(0, range.startOffset)].length,
    end: [...page.text.slice(0, range.endOffset)].length,
  };
  byId('save').disabled = [...quote].length > 4000;
  byId('selection').textContent = byId('save').disabled ? ${JSON.stringify(t('selection_limit'))} : quote;
});
byId('save').onclick = () => {
  if (selected) send({ action: 'create', page: page.page, ...selected, note: byId('note').value });
};

for (const annotation of page.annotations) {
  const button = document.createElement('button');
  button.className = 'entry';
  button.textContent = annotation.quote;
  const detail = document.createElement('small');
  detail.textContent = ${JSON.stringify(t('page_number', { page: '{page}' }))}.replace('{page}', String(annotation.page)) + (annotation.note ? ' · ' + annotation.note : '');
  button.append(detail);
  button.onclick = () => send({ action: 'show', id: annotation.id });
  byId('list').append(button);
}
if (!page.annotations.length) byId('list').textContent = ${JSON.stringify(t('no_highlights'))};
</script></html>`;
}
