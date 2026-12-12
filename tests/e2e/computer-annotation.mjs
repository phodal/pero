// Verify a real AX snapshot through the same loopback MCP endpoint used by agents.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { build } from 'esbuild';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { resolve } from 'node:path';
import { computerFixture, waitFor } from '../fixtures/computer-app.mjs';

assert(process.platform === 'darwin' && process.env.PERO_COMPUTER_NATIVE === '1');
const root = resolve(import.meta.dirname, '../..');
const run = await mkdtemp(resolve(tmpdir(), 'pero-annotation-'));
let fixture, desktop, bridge;
try {
  await build({
    entryPoints: ['computer', 'app-use-mcp'].map(name => resolve(root, 'clients/electron/src/main', name + '.ts')),
    outdir: run, outExtension: { '.js': '.mjs' }, bundle: true, platform: 'node', format: 'esm',
  });
  const { DesktopComputer } = await import(resolve(run, 'computer.mjs'));
  const { DesktopAppUse } = await import(resolve(run, 'app-use-mcp.mjs'));
  fixture = await computerFixture(root, run, false, { name: 'PeroAnnotation', background: true });
  desktop = new DesktopComputer(resolve(root, 'target/debug/pero-computer'), resolve(run, 'journal'), () => {});
  await desktop.restore(true, ['dev.pero.peroannotation']);
  const thread = 'annotation';
  bridge = new DesktopAppUse(() => ({ webContents: { mainFrame: { frames: [] }, executeJavaScript: async () => thread } }),
    () => {}, resolve(run, 'mcp'), undefined, desktop);
  const env = await bridge.start();
  for (const kind of ['session_created', 'turn_started']) {
    bridge.accept({ version: 1, kind, thread_id: thread, data: { agent: 'fixture' }, text: '', request_id: null });
  }
  const call = async args => {
    const response = await fetch(env.PERO_APP_USE_URL, {
      method: 'POST', signal: AbortSignal.timeout(15000),
      headers: { 'Content-Type': 'application/json', Authorization: 'Bearer ' + env.PERO_APP_USE_TOKEN, 'X-Pero-Thread': thread },
      body: JSON.stringify({ jsonrpc: '2.0', id: 1, method: 'tools/call', params: { name: 'computer_use', arguments: args } }),
    });
    const { result, error } = await response.json();
    assert(!error && !result.isError, JSON.stringify(error || result?.content[0]).slice(0, 400));
    return result.content;
  };
  const [inventory] = await call({ operation: 'targets' });
  const target = JSON.parse(inventory.text).targets.find(t => t.application_id === 'dev.pero.peroannotation').reference;
  // Decode the returned JPEG. Count blue ink around Increment in the
  // 600×472 window, centered on the 1280×800 model canvas.
  const ink = image => Number(execFileSync('swift', ['-e', `
    import AppKit
    let bitmap = NSBitmapImageRep(data: FileHandle.standardInput.readDataToEndOfFile())!
    var count = 0
    for x in 165..<390 {
      for y in 90..<170 {
        let c = bitmap.colorAt(x: x, y: y)!.usingColorSpace(.sRGB)!
        if c.blueComponent > 0.62 && c.redComponent < 0.28 && c.greenComponent < 0.5 { count += 1 }
      }
    }
    print(count)
  `], { input: Buffer.from(image.data, 'base64') }));
  const pixels = blocks => blocks.find(item => item.type === 'image');
  const plain = ink(pixels(await call({ operation: 'screenshot', target })));
  const [tree, frame, ...marked] = await call({ operation: 'screenshot', target, annotated: true });
  assert(ink(pixels(marked)) > plain + 60, 'No badge at the Increment button');
  assert.match(tree.text, /\[\d+\] AXButton name="Increment"/);
  assert.equal(JSON.parse(frame.text).ocr_status, 'not_requested');
  for (const want_image of [false, true]) {
    const [annotation, json, ...media] = await call({ operation: 'observe', target, options: { want_image, annotated: want_image, disable_diffing: !want_image } });
    const snapshot = JSON.parse(json.text);
    const button = snapshot.observation.elements.find(e => e.label === 'Increment');
    assert.equal(annotation.text, snapshot.annotation);
    assert(annotation.text.split('\n').some(line => line.includes('[' + button.id + ']') && line.includes('Increment')));
    assert(annotation.text.endsWith('snapshot_id=' + snapshot.observation.id));
    assert.equal(media.some(item => item.type === 'image' && item.data.length > 100), want_image);
    assert.equal((await fixture.state()).count, 0);
    if (want_image) {
      assert(ink(pixels(media)) > plain + 60);
      assert(annotation.text.includes('screenshot_id=' + snapshot.observation.screenshot.id));
      const element_id = annotation.text.match(/\[(\d+)\] AXButton name="Increment"/)[1];
      const [receipt] = await call({ operation: 'act', action: {
        request_id: 'annotation-press', target, observation_id: snapshot.observation.id, delivery: 'background',
        input: { kind: 'perform_action', element_id, action: 'press' },
      } });
      assert.equal(JSON.parse(receipt.text).receipt.outcome.status, 'executed', receipt.text);
      await waitFor(async () => (await fixture.state()).count === 1, 'annotated button increment');
    }
    console.log('Verified AX → MCP', { want_image, button: button.id });
  }
} finally {
  await bridge?.close();
  await desktop?.stop();
  await fixture?.close();
  await rm(run, { recursive: true, force: true });
}
