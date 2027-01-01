import { test } from 'node:test';
import assert from 'node:assert/strict';
import { paperComponents, drain } from './paper-component-harness.mjs';

// Exercise the complete production Viewer/Pages through the public plugin seams.
// The pinned plugin's viewport gate is checked separately in build/apps.test.mjs.
for (const mode of ['saved', 'fit-page', 'focus', 'focus-before-layout']) {
  test(`PDF restoration honors saved zoom intent and citation priority: ${mode}`, async () => {
    const document = { id: 'pdf', fileDigest: 'digest', paperId: 'paper', pages: [{ number: 1, text: '', width: 100, height: 200 }, { number: 2, text: '', width: 100, height: 200 }] };
    const initial = { schema: 1, documentId: 'pdf', fileDigest: 'digest', page: 1, zoom: 1.75, position: { x: 3, y: 7 }, selection: mode === 'fit-page' ? null : { start: { page: 0, index: 1 }, end: { page: 0, index: 4 } }, mode: 'pdf', ...(mode === 'fit-page' ? { zoomMode: 'fit-page' } : {}) };
    const focus = { documentId: 'pdf', page: 2, rects: [{ x: 0.2, y: 0.3 }] };
    const zooms = [], jumps = [], selections = [], listeners = new Set();
    let ready = false;
    const stop = () => () => {};
    const scroll = { getMetrics: () => ({ currentPage: 1, pageVisibilityMetrics: ready ? [{ pageNumber: 1, original: { pageX: 0, pageY: 0 }, viewportX: 0, viewportY: 0 }] : [] }), onScroll: stop, scrollToPage: value => jumps.push(value) };
    const scrollCapability = { forDocument: () => scroll, onLayoutReady: callback => { listeners.add(callback); return () => listeners.delete(callback); } };
    let zoomLevel = 'fit-page';
    const zoom = { requestZoom: value => { zooms.push(value); zoomLevel = value; }, getState: () => ({ currentZoomLevel: 1, zoomLevel }), onStateChange: stop };
    const selected = { getState: () => ({ selection: null }), onSelectionChange: stop, onBeginSelection: stop, onEndSelection: stop, onEmptySpaceClick: stop, setSelection: value => { selections.push(value); return { toPromise: () => Promise.resolve() }; } };
    const components = paperComponents({}, { modules: {
      '@embedpdf/pdfium/pdfium.wasm': '/pdfium.wasm',
      '@embedpdf/core': { createPluginRegistration: (plugin, config) => ({ plugin, config }) },
      '@embedpdf/core/react': { EmbedPDF: 'EmbedPDF', useStoreState: () => ({ plugins: {} }) },
      '@embedpdf/engines/react': { usePdfiumEngine: () => ({ engine: {} }) },
      '@embedpdf/plugin-scroll/react': { useScroll: () => ({ state: { currentPage: 1 } }), useScrollCapability: () => ({ provides: scrollCapability }) },
      '@embedpdf/plugin-zoom/react': { ZoomMode: { FitPage: 'fit-page' }, useZoom: () => ({ provides: zoom, state: { currentZoomLevel: 1 } }) },
      '@embedpdf/plugin-selection/react': { useSelectionCapability: () => ({ provides: { forDocument: () => selected } }) },
      '@embedpdf/plugin-capture/react': { useCapture: () => ({ state: {} }) },
      '@embedpdf/plugin-viewport/react': { useViewportCapability: () => ({ provides: { forDocument: () => ({ getMetrics: () => ({ clientWidth: 800, clientHeight: 600 }), isGated: () => false, onViewportChange: stop }) } }) },
    }, globals: { URL, location: { href: 'https://reader.example/' }, window: { document: { addEventListener() {}, removeEventListener() {} } } } });
    components.storage.set('pero.paper.pdf-view:pdf:digest', JSON.stringify(initial));
    const viewer = components.mount(components.PdfViewer, { document, annotations: [], api: {}, t: key => key, active: true, focus: mode === 'focus' ? focus : null, chrome: { toolbar: null, preserveView: { current: null }, onNavigate() {} }, onText() {} });
    assert.ok(viewer.tree.props.plugins.some(plugin => plugin.config?.defaultZoomLevel === 'fit-page'));
    const content = viewer.tree.props.children[0]({ activeDocumentId: 'pdf' });
    const pages = content.props.children[0]({ isLoaded: true, isError: false });
    const host = components.mount(pages.type, pages.props);
    assert.deepEqual(zooms, [], 'saved zoom waits for real page geometry');
    if (mode === 'focus-before-layout') host.render({ ...host.props, focus });
    ready = true;
    for (const callback of listeners) callback({ documentId: 'pdf' });
    await drain();
    if (mode === 'saved' || mode === 'fit-page') {
      const expectedZoomRequests = mode === 'saved' ? [1.75] : [];
      assert.deepEqual(zooms, expectedZoomRequests);
      host.props.chrome.preserveView.current();
      assert.deepEqual(zooms, expectedZoomRequests, 'changing surrounding UI must not silently change zoom intent');
      const persisted = JSON.parse(components.storage.get('pero.paper.pdf-view:pdf:digest'));
      assert.equal(persisted.zoomMode, mode === 'fit-page' ? 'fit-page' : undefined);
      assert.equal(jumps.length, 1); assert.equal(jumps[0].pageNumber, 1);
      assert.equal(JSON.stringify(jumps[0].pageCoordinates), JSON.stringify(mode === 'fit-page' ? undefined : initial.position));
      assert.deepEqual(selections.map(value => JSON.stringify(value)), mode === 'fit-page' ? [] : [JSON.stringify(initial.selection)]);
    } else {
      assert.deepEqual(zooms, [], 'explicit focus must not inherit saved zoom');
      assert.deepEqual(selections, [], 'explicit focus must not restore an old selection');
      assert.equal(jumps.length, 1); assert.equal(jumps[0].pageNumber, 2);
      assert.equal(JSON.stringify(jumps[0].pageCoordinates), JSON.stringify({ x: 20, y: 60 }));
    }
    for (const callback of listeners) callback({ documentId: 'pdf' });
    assert.equal(jumps.length, 1, 'initial restoration must not run twice');
    host.unmount(); viewer.unmount();
  });
}

test('PDF persist reads live plugin zoom when React zoomState lags', async () => {
  const document = { id: 'pdf', fileDigest: 'digest', paperId: 'paper', pages: [{ number: 1, text: '', width: 100, height: 200 }] };
  const initial = { schema: 1, documentId: 'pdf', fileDigest: 'digest', page: 1, zoom: 1.75, position: { x: 3, y: 7 }, selection: null, mode: 'pdf' };
  const listeners = new Set(), zoomListeners = new Set();
  let ready = false;
  const stop = () => () => {};
  const scroll = { getMetrics: () => ({ currentPage: 1, pageVisibilityMetrics: ready ? [{ pageNumber: 1, original: { pageX: 0, pageY: 0 }, viewportX: 0, viewportY: 0 }] : [] }), onScroll: stop, scrollToPage() {} };
  const scrollCapability = { forDocument: () => scroll, onLayoutReady: callback => { listeners.add(callback); return () => listeners.delete(callback); } };
  // React useZoom starts from Fit page and only updates after a later render.
  // The plugin getter and onStateChange already hold the restored numeric zoom.
  let pluginZoom = { currentZoomLevel: 1.15, zoomLevel: 'fit-page' };
  const zoom = {
    requestZoom: value => { pluginZoom = { currentZoomLevel: value, zoomLevel: value }; for (const listener of zoomListeners) listener(pluginZoom); },
    getState: () => pluginZoom,
    onStateChange: callback => { zoomListeners.add(callback); return () => zoomListeners.delete(callback); },
  };
  const selected = { getState: () => ({ selection: null }), onSelectionChange: stop, onBeginSelection: stop, onEndSelection: stop, onEmptySpaceClick: stop, setSelection: () => ({ toPromise: () => Promise.resolve() }) };
  const components = paperComponents({}, { modules: {
    '@embedpdf/pdfium/pdfium.wasm': '/pdfium.wasm',
    '@embedpdf/core': { createPluginRegistration: (plugin, config) => ({ plugin, config }) },
    '@embedpdf/core/react': { EmbedPDF: 'EmbedPDF', useStoreState: () => ({ plugins: {} }) },
    '@embedpdf/engines/react': { usePdfiumEngine: () => ({ engine: {} }) },
    '@embedpdf/plugin-scroll/react': { useScroll: () => ({ state: { currentPage: 1 } }), useScrollCapability: () => ({ provides: scrollCapability }) },
    '@embedpdf/plugin-zoom/react': { ZoomMode: { FitPage: 'fit-page' }, useZoom: () => ({ provides: zoom, state: { currentZoomLevel: 1.15, zoomLevel: 'fit-page' } }) },
    '@embedpdf/plugin-selection/react': { useSelectionCapability: () => ({ provides: { forDocument: () => selected } }) },
    '@embedpdf/plugin-capture/react': { useCapture: () => ({ state: {} }) },
    '@embedpdf/plugin-viewport/react': { useViewportCapability: () => ({ provides: { forDocument: () => ({ getMetrics: () => ({ clientWidth: 800, clientHeight: 600 }), isGated: () => false, onViewportChange: stop }) } }) },
  }, globals: { URL, location: { href: 'https://reader.example/' }, window: { document: { addEventListener() {}, removeEventListener() {} } } } });
  components.storage.set('pero.paper.pdf-view:pdf:digest', JSON.stringify(initial));
  const viewer = components.mount(components.PdfViewer, { document, annotations: [], api: {}, t: key => key, active: true, focus: null, chrome: { toolbar: null, preserveView: { current: null }, onNavigate() {} }, onText() {} });
  const content = viewer.tree.props.children[0]({ activeDocumentId: 'pdf' });
  const pages = content.props.children[0]({ isLoaded: true, isError: false });
  const host = components.mount(pages.type, pages.props);
  ready = true;
  for (const callback of listeners) callback({ documentId: 'pdf' });
  await drain();
  host.props.chrome.preserveView.current();
  const persisted = JSON.parse(components.storage.get('pero.paper.pdf-view:pdf:digest'));
  assert.equal(persisted.zoom, 1.75);
  assert.equal(persisted.zoomMode, undefined, 'stale Fit page React state must not overwrite a restored numeric zoom');
  pluginZoom = { currentZoomLevel: 1.14, zoomLevel: 'fit-page' };
  for (const listener of zoomListeners) listener(pluginZoom);
  const fitted = JSON.parse(components.storage.get('pero.paper.pdf-view:pdf:digest'));
  assert.equal(fitted.zoom, 1.14, 'Fit page persist must use the live plugin scale');
  assert.equal(fitted.zoomMode, 'fit-page');
  host.unmount(); viewer.unmount();
});

test('PDF restore does not persist the previous page before the saved page is current', async () => {
  const document = { id: 'pdf', fileDigest: 'digest', paperId: 'paper', pages: [{ number: 1, text: '', width: 100, height: 200 }, { number: 2, text: '', width: 100, height: 200 }] };
  const initial = { schema: 1, documentId: 'pdf', fileDigest: 'digest', page: 2, zoom: 1.75, position: { x: 3, y: 7 }, selection: null, mode: 'pdf' };
  const listeners = new Set(), scrollListeners = new Set();
  let ready = false, currentPage = 1;
  const stop = () => () => {};
  const metrics = () => ({ currentPage, pageVisibilityMetrics: ready ? [{ pageNumber: currentPage, original: { pageX: 0, pageY: 0 }, viewportX: 0, viewportY: 0 }] : [] });
  const scroll = { getMetrics: metrics, onScroll: callback => { scrollListeners.add(callback); return () => scrollListeners.delete(callback); }, scrollToPage() {} };
  const scrollCapability = { forDocument: () => scroll, onLayoutReady: callback => { listeners.add(callback); return () => listeners.delete(callback); } };
  const zoom = { requestZoom() {}, getState: () => ({ currentZoomLevel: 1.75, zoomLevel: 1.75 }), onStateChange: stop };
  const selected = { getState: () => ({ selection: null }), onSelectionChange: stop, onBeginSelection: stop, onEndSelection: stop, onEmptySpaceClick: stop, setSelection: () => ({ toPromise: () => Promise.resolve() }) };
  const components = paperComponents({}, { modules: {
    '@embedpdf/pdfium/pdfium.wasm': '/pdfium.wasm',
    '@embedpdf/core': { createPluginRegistration: (plugin, config) => ({ plugin, config }) },
    '@embedpdf/core/react': { EmbedPDF: 'EmbedPDF', useStoreState: () => ({ plugins: {} }) },
    '@embedpdf/engines/react': { usePdfiumEngine: () => ({ engine: {} }) },
    '@embedpdf/plugin-scroll/react': { useScroll: () => ({ state: { currentPage: 1 } }), useScrollCapability: () => ({ provides: scrollCapability }) },
    '@embedpdf/plugin-zoom/react': { ZoomMode: { FitPage: 'fit-page' }, useZoom: () => ({ provides: zoom, state: { currentZoomLevel: 1.75, zoomLevel: 1.75 } }) },
    '@embedpdf/plugin-selection/react': { useSelectionCapability: () => ({ provides: { forDocument: () => selected } }) },
    '@embedpdf/plugin-capture/react': { useCapture: () => ({ state: {} }) },
    '@embedpdf/plugin-viewport/react': { useViewportCapability: () => ({ provides: { forDocument: () => ({ getMetrics: () => ({ clientWidth: 800, clientHeight: 600 }), isGated: () => false, onViewportChange: stop }) } }) },
  }, globals: { URL, location: { href: 'https://reader.example/' }, window: { document: { addEventListener() {}, removeEventListener() {} } } } });
  components.storage.set('pero.paper.pdf-view:pdf:digest', JSON.stringify(initial));
  const viewer = components.mount(components.PdfViewer, { document, annotations: [], api: {}, t: key => key, active: true, focus: null, chrome: { toolbar: null, preserveView: { current: null }, onNavigate() {} }, onText() {} });
  const content = viewer.tree.props.children[0]({ activeDocumentId: 'pdf' });
  const pages = content.props.children[0]({ isLoaded: true, isError: false });
  const host = components.mount(pages.type, pages.props);
  ready = true;
  for (const callback of listeners) callback({ documentId: 'pdf' });
  await drain();
  host.props.chrome.preserveView.current();
  assert.equal(JSON.parse(components.storage.get('pero.paper.pdf-view:pdf:digest')).page, 2, 'restore must not overwrite the saved page while the viewport is still on page 1');
  currentPage = 2;
  for (const callback of scrollListeners) callback();
  assert.equal(JSON.parse(components.storage.get('pero.paper.pdf-view:pdf:digest')).page, 2, 'persistence resumes once the restored page is current');
  host.unmount();
  viewer.unmount();
});

test('PDF restore teardown keeps the saved page while the viewport is still leaving page 1', async () => {
  const document = { id: 'pdf', fileDigest: 'digest', paperId: 'paper', pages: [{ number: 1, text: '', width: 100, height: 200 }, { number: 2, text: '', width: 100, height: 200 }] };
  const initial = { schema: 1, documentId: 'pdf', fileDigest: 'digest', page: 2, zoom: 1.15, position: { x: 0, y: 0 }, selection: null, mode: 'pdf', zoomMode: 'fit-page' };
  const listeners = new Set();
  let ready = false;
  const stop = () => () => {};
  const scroll = { getMetrics: () => ({ currentPage: 1, pageVisibilityMetrics: ready ? [{ pageNumber: 1, original: { pageX: 0, pageY: 0 }, viewportX: 0, viewportY: 0 }] : [] }), onScroll: stop, scrollToPage() {} };
  const scrollCapability = { forDocument: () => scroll, onLayoutReady: callback => { listeners.add(callback); return () => listeners.delete(callback); } };
  const zoom = { requestZoom() {}, getState: () => ({ currentZoomLevel: 1.15, zoomLevel: 'fit-page' }), onStateChange: stop };
  const selected = { getState: () => ({ selection: null }), onSelectionChange: stop, onBeginSelection: stop, onEndSelection: stop, onEmptySpaceClick: stop, setSelection: () => ({ toPromise: () => Promise.resolve() }) };
  const components = paperComponents({}, { modules: {
    '@embedpdf/pdfium/pdfium.wasm': '/pdfium.wasm',
    '@embedpdf/core': { createPluginRegistration: (plugin, config) => ({ plugin, config }) },
    '@embedpdf/core/react': { EmbedPDF: 'EmbedPDF', useStoreState: () => ({ plugins: {} }) },
    '@embedpdf/engines/react': { usePdfiumEngine: () => ({ engine: {} }) },
    '@embedpdf/plugin-scroll/react': { useScroll: () => ({ state: { currentPage: 1 } }), useScrollCapability: () => ({ provides: scrollCapability }) },
    '@embedpdf/plugin-zoom/react': { ZoomMode: { FitPage: 'fit-page' }, useZoom: () => ({ provides: zoom, state: { currentZoomLevel: 1.15, zoomLevel: 'fit-page' } }) },
    '@embedpdf/plugin-selection/react': { useSelectionCapability: () => ({ provides: { forDocument: () => selected } }) },
    '@embedpdf/plugin-capture/react': { useCapture: () => ({ state: {} }) },
    '@embedpdf/plugin-viewport/react': { useViewportCapability: () => ({ provides: { forDocument: () => ({ getMetrics: () => ({ clientWidth: 800, clientHeight: 600 }), isGated: () => false, onViewportChange: stop }) } }) },
  }, globals: { URL, location: { href: 'https://reader.example/' }, window: { document: { addEventListener() {}, removeEventListener() {} } } } });
  components.storage.set('pero.paper.pdf-view:pdf:digest', JSON.stringify(initial));
  const viewer = components.mount(components.PdfViewer, { document, annotations: [], api: {}, t: key => key, active: true, focus: null, chrome: { toolbar: null, preserveView: { current: null }, onNavigate() {} }, onText() {} });
  const content = viewer.tree.props.children[0]({ activeDocumentId: 'pdf' });
  const pages = content.props.children[0]({ isLoaded: true, isError: false });
  const host = components.mount(pages.type, pages.props);
  ready = true;
  for (const callback of listeners) callback({ documentId: 'pdf' });
  await drain();
  host.unmount();
  const persisted = JSON.parse(components.storage.get('pero.paper.pdf-view:pdf:digest'));
  assert.equal(persisted.page, 2, 'teardown during a pending Fit page restore must keep the saved page');
  assert.equal(persisted.zoomMode, 'fit-page');
  viewer.unmount();
});
