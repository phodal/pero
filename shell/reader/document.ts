import runtime from './runtime.generated';

export function paperDocument(bytes: Uint8Array) {
  const parts: string[] = [];
  for (let offset = 0; offset < bytes.length; offset += 8190) {
    parts.push(btoa(String.fromCharCode(...bytes.subarray(offset, offset + 8190))));
  }
  return `<!doctype html><html lang="en"><meta charset="utf-8">
    <meta name="viewport" content="width=device-width,initial-scale=1">
    <meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data: blob:; font-src data: blob:">
    <title>Paper source</title>
    <style>
      :root{color-scheme:light dark}
      body{margin:0;background:Canvas;color:CanvasText;font:14px system-ui;text-align:center}
      header{position:sticky;top:0;background:Canvas;display:flex;align-items:center;justify-content:center;flex-wrap:wrap;gap:12px;padding:8px}
      button{font:inherit;min-width:44px;min-height:44px}
      .page-text{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)}
      canvas{background:white;max-width:100%;height:auto;margin:0 auto 12px}
    </style>
    <header>
      <button id="previous" disabled>Previous</button>
      <span role="status">Opening PDF…</span>
      <button id="next" disabled>Next</button>
    </header>
    <canvas aria-label="Paper page"></canvas>
    <p class="page-text" id="page-text" aria-label="Page text"></p>
    <script id="source" type="application/octet-stream">${parts.join('')}</script>
    <script>${runtime}</script>
  </html>`;
}
