import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Button, Feedback, Icon, Input, Popover, Toolbar, ToggleGroup, ToggleGroupItem } from '@pero/app-sdk/ui';
import { useAppI18n } from '@pero/app-sdk';
import { createPluginRegistration } from '@embedpdf/core';
import { EmbedPDF, useStoreState } from '@embedpdf/core/react';
import { usePdfiumEngine } from '@embedpdf/engines/react';
import { DocumentContent, DocumentManagerPluginPackage } from '@embedpdf/plugin-document-manager/react';
import { Viewport, ViewportPluginPackage, useViewportCapability } from '@embedpdf/plugin-viewport/react';
import { Scroller, ScrollPluginPackage, useScroll, useScrollCapability } from '@embedpdf/plugin-scroll/react';
import { RenderLayer, RenderPluginPackage } from '@embedpdf/plugin-render/react';
import { PagePointerProvider, InteractionManagerPluginPackage } from '@embedpdf/plugin-interaction-manager/react';
import { SelectionLayer, SelectionPluginPackage, useSelectionCapability, type SelectionState } from '@embedpdf/plugin-selection/react';
import { ZoomPluginPackage, ZoomMode, useZoom } from '@embedpdf/plugin-zoom/react';
import { CapturePluginPackage, MarqueeCapture, useCapture } from '@embedpdf/plugin-capture/react';
import wasmUrl from '@embedpdf/pdfium/pdfium.wasm';
import type { Api, Paper, PdfAnnotation, PdfDocument, PdfFocus, PdfReading, PdfSource, ReaderLocation } from './types';
import type { Translator } from './i18n';
import { Reproduction, reproductionPolicy } from './reproduction';
import { FisherReproduction, FISHER_PDF_SHA256, isFisherSource } from './fisher-reproduction';
import { PdfReaderNavigation } from './pdf-reader-navigation';
import { loadReaderState, persistedSelection, saveReaderState, type PdfReaderState } from './reader-state';
import { TexReader } from './tex-reader';
import { FigureSourceDialog, type FigureTarget } from './figure-reference';
import { NumericValues } from './numeric-values';
import { PdfActions } from './pdf-actions';

type ReadingView = 'text' | 'pdf' | 'tex' | 'original';
type ReadingPoint = Pick<PdfReaderState, 'page' | 'position'>;

// EmbedPDF reports viewport pixels; retain coordinates in the unscaled page.
function readingPoint(page: { pageNumber: number; viewportX: number; viewportY: number; original: { pageX: number; pageY: number } }, scale: number): ReadingPoint {
  return { page: page.pageNumber, position: { x: page.original.pageX - page.viewportX / scale, y: page.original.pageY - page.viewportY / scale } };
}

export type ReaderChrome = { figure?: FigureTarget | null; texPreviewId?: string; onSourcePoint?(page: number, x: number, y: number): void; onLocation?(value: ReaderLocation): void; toolbar: HTMLElement | null; preserveView: React.MutableRefObject<(() => void) | null>; onNavigate(): void; onSave(format?: 'pdf' | 'tex'): void; back?: () => void };

export function PdfReader({ paper, api, focus, lockText, t, onDiscuss, onMatrixAdded, children, chrome, readLabel, readRequest = 0, pdfReloadToken = 0, sourceUrl, openToken = 0 }: {
  paper: Paper; api: Api; focus?: PdfFocus | null; lockText?: boolean; t: Translator; children: React.ReactNode; chrome: ReaderChrome; readLabel?: string; readRequest?: number; pdfReloadToken?: number;
  onDiscuss?(text: string, source?: PdfSource): void;
  onMatrixAdded(): Promise<void>;
  sourceUrl?: string; openToken?: number;
}) {
  const { t: copy } = useAppI18n({
    unmatched: { zh: '未找到此图片在当前文档中的唯一位置。', en: 'No unique location for this figure in this document.' },
    source: { zh: '查看图片与源码', en: 'View figure and source' },
  });
  const [figureSourceOpen, setFigureSourceOpen] = useState(false);
  // The resolver binds both targets to the same explicit source revision.
  // Separate saved snapshots of that revision need not share a paperId.
  const figurePdf = chrome.figure?.pdf ?? null;
  const pdfFocus = focus ?? figurePdf;
  const figureView = chrome.figure?.preview?.paperId === paper.id ? 'tex' : figurePdf ? 'pdf' : null;
  const [reading, setReading] = useState<PdfReading>({ document: null, annotations: [] });
  const pdfLoadEpoch = useRef(0);
  const [lookupAttempt, setLookupAttempt] = useState(0);
  const [mode, setMode] = useState<ReadingView>('text'), [busy, setBusy] = useState(false), [error, setError] = useState('');
  const [visitedTex, setVisitedTex] = useState(false);
  useEffect(() => {
    setFigureSourceOpen(false);
    if (chrome.figure?.preview?.paperId === paper.id) { setVisitedTex(true); setMode(current => current === 'pdf' && figurePdf ? 'pdf' : 'tex'); }
    else if (figurePdf) setMode('pdf');
  }, [chrome.figure?.token]);
  useEffect(() => {
    if (lockText) return;
    // Clearing a citation reveal is reader input, not a document switch.
    // Retain the mounted viewer, including its current page and selection.
    if (reading.document && (!pdfFocus || reading.document.id === pdfFocus.documentId)) return;
    let alive = true; const version = ++pdfLoadEpoch.current;
    setReading({ document: null, annotations: [] }); setMode(figureView ?? 'text'); setError('');
    setBusy(!!paper.pdfUrl);
    api.get<PdfReading>(pdfFocus ? `/api/pdf/${pdfFocus.documentId}` : `/api/pdf?paperId=${paper.id}`).then(value => {
      if (alive && version === pdfLoadEpoch.current) { setReading(value); if (value.document) setMode(figureView ?? (focus ? 'pdf' : loadReaderState(value.document)?.mode ?? 'pdf')); }
    }).catch(e => { if (alive && version === pdfLoadEpoch.current) setError(String(e.message ?? e)); }).finally(() => { if (alive && version === pdfLoadEpoch.current) setBusy(false); });
    return () => { alive = false; };
  }, [api, paper.id, pdfFocus?.documentId, lockText, lookupAttempt, chrome.figure?.token]);
  // Export may attach a PDF to a metadata paper. Refresh that missing document
  // only; existing PDF/Read views and annotations keep their mounted owners.
  const seenPdfReload = useRef(pdfReloadToken);
  useEffect(() => {
    if (lockText || seenPdfReload.current === pdfReloadToken) return;
    seenPdfReload.current = pdfReloadToken;
    if (focus || reading.document) return;
    let alive = true; const version = ++pdfLoadEpoch.current;
    api.get<PdfReading>(`/api/pdf?paperId=${paper.id}`).then(value => {
      if (!alive || version !== pdfLoadEpoch.current || !value.document) return;
      setReading(value); setMode(loadReaderState(value.document)?.mode ?? 'pdf');
    }).catch(error => { if (alive && version === pdfLoadEpoch.current) setError(error instanceof Error ? error.message : String(error)); })
      .finally(() => { if (alive && version === pdfLoadEpoch.current) setBusy(false); });
    return () => { alive = false; };
  }, [api, paper.id, pdfReloadToken, lockText, reading.document, focus?.documentId]);
  useEffect(() => { if (lockText) setMode('text'); else if (focus) setMode('pdf'); }, [focus, lockText]);
  useEffect(() => { if (readRequest) setMode('text'); }, [readRequest]);
  const view = lockText ? 'text' : mode;
  useEffect(() => {
    if (view === 'text' || view === 'original') chrome.onLocation?.({ representation: view === 'text' ? 'read' : 'original', paperId: paper.id });
  }, [view, paper.id, chrome.onLocation]);
  const textLabel = readLabel ?? 'Read';
  const originalUrl = sourceUrl ?? paper.arxivUrl ?? paper.fullTextUrl ?? paper.metadataUrl ?? (paper.source === 'local-pdf' ? reading.originalUrl ?? reading.document?.sourceUrl : paper.url);
  const modes = <ToggleGroup type="single" className="pa-reader-modes" value={view} aria-label={t('readerView')} onValueChange={value => {
    if (!value) return;
    if (value === 'pdf') { open(); return; }
    if (value === 'tex') setVisitedTex(true);
    if (value === 'text') setError('');
    setMode(value as ReadingView);
  }}>
    <ToggleGroupItem value="text">{textLabel}</ToggleGroupItem>
    <ToggleGroupItem value="pdf" disabled={!paper.pdfUrl && !paper.pdfCandidateUrl && !reading.document}>PDF</ToggleGroupItem>
    <ToggleGroupItem value="tex">TeX</ToggleGroupItem>
    <ToggleGroupItem value="original" title={originalUrl} disabled={!originalUrl?.startsWith('https://')}>{t('readerOriginal')}</ToggleGroupItem>
  </ToggleGroup>;
  function open() {
    if (reading.document) { setMode('pdf'); return; }
    chrome.onSave();
  }
  return <PdfReaderNavigation view={view} receiptId={pdfFocus?.verification?.receipt?.id} onNavigate={chrome.onNavigate}>
    {!lockText && (chrome.toolbar ? createPortal(modes, chrome.toolbar) : <Toolbar>{modes}</Toolbar>)}
    {error && <Feedback kind="error"><span>{error}</span><Button onClick={() => setLookupAttempt(value => value + 1)} disabled={busy}>{t('retry')}</Button>{paper.pdfUrl && <a href={paper.pdfUrl} target="_blank" rel="noreferrer">{t('original')}</a>}</Feedback>}
    {busy && <p className="pa-loading" role="status">{t('loading')}</p>}
    <div className="pa-reader-views" style={{ display: 'grid', gridTemplateColumns: 'minmax(0, 1fr)', flex: 1, minHeight: 0, minWidth: 0 }}>
      {reading.document && <div className="pa-pdf-view-slot" aria-hidden={view !== 'pdf'} inert={view !== 'pdf'} style={{ gridArea: '1 / 1', display: 'flex', flexDirection: 'column', minHeight: 0, minWidth: 0, height: '100%', visibility: view === 'pdf' ? 'visible' : 'hidden' }}>
        <PdfViewer visit={openToken} chrome={{ ...chrome, toolbar: view === 'pdf' ? chrome.toolbar : null }} active={view === 'pdf'} readLabel={textLabel} onText={() => setMode('text')} key={`${reading.document.id}:${reading.document.fileDigest}`} document={reading.document} annotations={reading.annotations} api={api} focus={pdfFocus} t={t} onDiscuss={onDiscuss} onMatrixAdded={onMatrixAdded} onSaved={annotation => setReading(prior => ({ ...prior, annotations: [...prior.annotations.filter(item => item.id !== annotation.id), annotation] }))}/>
      </div>}
      <div className="pa-text-view-slot" aria-hidden={view !== 'text'} inert={view !== 'text'} style={{ gridArea: '1 / 1', display: view === 'text' ? 'flex' : 'none', flexDirection: 'column', minHeight: 0, minWidth: 0, height: '100%' }}>{children}</div>
      {visitedTex && <div className="pa-tex-view-slot" aria-hidden={view !== 'tex'} inert={view !== 'tex'} style={{ gridArea: '1 / 1', display: 'flex', flexDirection: 'column', minHeight: 0, minWidth: 0, height: '100%', visibility: view === 'tex' ? 'visible' : 'hidden' }}><TexReader api={api} paper={paper} active={view === 'tex'} openToken={openToken} reloadToken={pdfReloadToken} onDiscuss={onDiscuss} chrome={chrome} t={t}/></div>}
      {view === 'original' && originalUrl?.startsWith('https://') && <section className="pa-original-view" style={{ gridArea: '1 / 1', minHeight: 0, height: '100%' }} aria-label={t('readerOriginal')}><div className="pa-original-location"><a href={originalUrl} target="_blank" rel="noreferrer"><Icon name="external-link"/>{originalUrl}</a></div><iframe title={t('readerOriginal')} src={originalUrl} sandbox="allow-same-origin allow-popups" referrerPolicy="no-referrer"/></section>}
    </div>
    {chrome.figure && ((view === 'pdf' && !figurePdf) || (view === 'tex' && !chrome.figure.preview)) && <Feedback kind="status"><span>{copy('unmatched')}</span><Button onClick={() => setFigureSourceOpen(true)}>{copy('source')}</Button></Feedback>}
    {figureSourceOpen && chrome.figure && <FigureSourceDialog api={api} reference={chrome.figure} onClose={() => setFigureSourceOpen(false)}/>}
  </PdfReaderNavigation>;
}

export function PdfViewer({ document, annotations, api, focus, t, onSaved, onDiscuss, onMatrixAdded, chrome, onText, active, readLabel, fileUrl, readOnly = false, trailingActions, visit = 0 }: {
  document: PdfDocument; annotations: PdfAnnotation[]; api: Api; focus?: PdfFocus | null; t: Translator; chrome: ReaderChrome; onText(): void; active: boolean; readLabel: string; fileUrl?: string; readOnly?: boolean; trailingActions?: React.ReactNode; visit?: number;
  onSaved(annotation: PdfAnnotation): void; onDiscuss?(text: string, source?: PdfSource): void;
  onMatrixAdded(): Promise<void>;
}) {
  const { engine, isLoading, error } = usePdfiumEngine({ wasmUrl: new URL(wasmUrl, location.href).href, fontFallback: null });
  const initial = useMemo(() => loadReaderState(document), [document.id, document.fileDigest]);
  const plugins = useMemo(() => [
    createPluginRegistration(DocumentManagerPluginPackage, { initialDocuments: [{ documentId: document.id, url: new URL(fileUrl ?? `/api/pdf/${document.id}/file`, location.href).href, mode: 'full-fetch' as const }] }),
    createPluginRegistration(ViewportPluginPackage), createPluginRegistration(ScrollPluginPackage),
    createPluginRegistration(RenderPluginPackage), createPluginRegistration(InteractionManagerPluginPackage),
    createPluginRegistration(SelectionPluginPackage), createPluginRegistration(ZoomPluginPackage, { defaultZoomLevel: ZoomMode.FitPage }),
    createPluginRegistration(CapturePluginPackage, { scale: 2, withAnnotations: false }),
  ], [document.id, document.fileDigest, fileUrl]);
  if (error) return <Feedback kind="error">{error.message}{trailingActions}</Feedback>;
  if (isLoading || !engine) return <><p role="status">{t('loading')}</p>{trailingActions}</>;
  return <EmbedPDF engine={engine} plugins={plugins}>{({ activeDocumentId }) => activeDocumentId && <DocumentContent documentId={activeDocumentId}>{({ isLoaded, isError }) => isError ? <Feedback kind="error">{t('pdfLoadError')}{trailingActions}</Feedback> : isLoaded ? <PdfPages visit={visit} chrome={chrome} onText={onText} active={active} readLabel={readLabel} initial={initial} document={document} documentId={activeDocumentId} annotations={annotations} api={api} focus={focus} t={t} onSaved={onSaved} onDiscuss={onDiscuss} onMatrixAdded={onMatrixAdded} readOnly={readOnly} trailingActions={trailingActions}/> : <><p role="status">{t('loading')}</p>{trailingActions}</>}</DocumentContent>}</EmbedPDF>;
}

function PdfPages({ document, documentId, annotations, api, focus, t, onSaved, onDiscuss, onMatrixAdded, chrome, onText, active, readLabel, initial, readOnly, trailingActions, visit }: {
  visit: number; readOnly?: boolean; trailingActions?: React.ReactNode; initial: PdfReaderState | null; document: PdfDocument; documentId: string; annotations: PdfAnnotation[]; api: Api; focus?: PdfFocus | null; t: Translator; chrome: ReaderChrome; onText(): void; active: boolean; readLabel: string;
  onSaved(annotation: PdfAnnotation): void; onDiscuss?(text: string, source?: PdfSource): void;
  onMatrixAdded(): Promise<void>;
}) {
  const { state: scrollState } = useScroll(documentId), { provides: scrollCapability } = useScrollCapability();
  const { provides: viewportCapability } = useViewportCapability();
  // Memoize: forDocument() returns a fresh object each call and would retrigger restore.
  const scroll = useMemo(() => scrollCapability?.forDocument(documentId) ?? null, [scrollCapability, documentId]);
  const { provides: zoom, state: zoomState } = useZoom(documentId);
  const { provides: selection } = useSelectionCapability(), { provides: capture, state: captureState } = useCapture(documentId);
  const selectionState = useStoreState()?.plugins.selection as SelectionState | undefined;
  const [hasSelection, setHasSelection] = useState(false), [selecting, setSelecting] = useState(false), [note, setNote] = useState(''), [busy, setBusy] = useState(false);
  const selectedText = useRef('');
  useEffect(() => {
    if (!active) return;
    const page = document.pages[(scrollState.currentPage || 1) - 1];
    if (page) chrome.onLocation?.({ representation: chrome.texPreviewId ? 'tex-preview' : 'pdf', paperId: document.paperId,
      documentId: document.id, fileDigest: document.fileDigest, page: page.number,
      ...(chrome.texPreviewId ? { texPreviewId: chrome.texPreviewId } : {}), excerpt: page.text.slice(0, 4800) });
  }, [active, scrollState.currentPage, document, chrome.texPreviewId, chrome.onLocation]);
  const [error, setError] = useState(''), [status, setStatus] = useState(''), [notes, setNotes] = useState(false), [target, setTarget] = useState('');
  const [pageText, setPageText] = useState(false);
  const layoutReady = useRef(false);
  const appliedFocus = useRef<PdfFocus | null>(null);
  const fitPageAnchor = useRef<number | null>(null);
  const viewerElement = useRef<HTMLElement>(null);
  const [readingOrigin, setReadingOrigin] = useState<(ReadingPoint & { visit: number }) | null>(null);
  useEffect(() => {
    if (!active || !zoom || !scroll || !scrollCapability || !viewerElement.current) return;
    let scroller: Element | null = null;
    const resize = new ResizeObserver(() => {
      const pageNumber = fitPageAnchor.current;
      // Scroll only after the fitted pages have actually resized. Before
      // this, the browser can clamp a page jump to the old scroll range.
      if (pageNumber !== null && scroller?.clientHeight && zoom.getState().zoomLevel === ZoomMode.FitPage
        && scroll.getMetrics().currentPage !== pageNumber) {
        scroll.scrollToPage({ pageNumber, behavior: 'auto' });
      }
      persistView.current();
    });
    const observePages = () => {
      const next = viewerElement.current?.querySelector('.pa-pdf-scroller') ?? null;
      if (next === scroller) return;
      resize.disconnect();
      scroller = next;
      if (scroller) resize.observe(scroller);
    };
    const stop = scrollCapability.onLayoutReady(event => { if (event.documentId === documentId) observePages(); });
    observePages();
    return () => { stop(); resize.disconnect(); };
  }, [active, zoom, scroll, scrollCapability, documentId]);
  const [matrixAnnotation, setMatrixAnnotation] = useState(''), [column, setColumn] = useState(t('pdfEvidenceColumn'));
  const [verificationAnnotation, setVerificationAnnotation] = useState('');
  const [fisherAnnotation, setFisherAnnotation] = useState('');
  const { t: fisherT } = useAppI18n({ select: { zh: '选择 Fisher 表 III 结果', en: 'Select Fisher Table III result' }, verify: { zh: '复现这个结果', en: 'Reproduce this result' } });
  const [numericAnnotation, setNumericAnnotation] = useState('');
  const [layoutSource, setLayoutSource] = useState<PdfSource | null>(null);
  const { t: numericT } = useAppI18n({ values: { zh: '数值', en: 'Values' } });
  const fail = (e: unknown) => setError(e instanceof Error ? e.message : String(e));
  useEffect(() => scrollCapability?.onLayoutReady(event => { if (event.documentId === documentId) layoutReady.current = true; }), [scrollCapability, documentId]);
  // Subscribe before restoration: cached geometry can emit synchronously.
  // Also read the current scope, since a selection may predate this observer.
  useEffect(() => {
    if (!selection) return;
    const scope = selection.forDocument(documentId);
    let alive = true, revision = 0;
    const update = (value: unknown) => {
      const current = ++revision;
      setHasSelection(!!value);
      if (!value) setSelecting(false);
      selectedText.current = '';
      if (!value) return;
      void scope.getSelectedText().toPromise().then(parts => {
        if (alive && current === revision) selectedText.current = parts.join('\n');
      }).catch(() => { if (alive && current === revision) selectedText.current = ''; });
    };
    const stop = scope.onSelectionChange(update);
    // The selection bar is in normal flow. Mounting it on the first pointer
    // move shifts the page and the rest of the drag misses the line.
    const stopBegin = scope.onBeginSelection(() => setSelecting(true));
    const stopEnd = scope.onEndSelection(() => setSelecting(false));
    update(scope.getState().selection);
    return () => { alive = false; stop(); stopBegin(); stopEnd(); };
  }, [selection, documentId]);

  const activeNow = useRef(active), focusNow = useRef(focus), restored = useRef(false), stateReady = useRef(false);
  activeNow.current = active; focusNow.current = focus;
  const persistView = useRef<() => void>(() => {});
  // Flushing the reading position must not turn responsive Fit page into a
  // fixed scale when records or Chat change the available reading space.
  useEffect(() => {
    if (!active) return;
    chrome.preserveView.current = () => persistView.current();
    return () => { chrome.preserveView.current = null; };
  }, [chrome.preserveView, active]);
  // EmbedPDF clears selection when the pointer handler deactivates (Back to
  // library, mode switches). Only explicit discardSelection() may persist null.
  const discardPersistedSelection = useRef(false);
  const discardSelection = () => {
    discardPersistedSelection.current = true;
    selection?.forDocument(documentId).clear();
    persistView.current();
    discardPersistedSelection.current = false;
  };
  useEffect(() => {
    if (!scroll || !zoom || !selection || !scrollCapability) return;
    const selected = selection.forDocument(documentId);
    let alive = true, restorePage: number | null = null, restoreFrom: number | null = null;
    const persist = () => {
      if (!alive || !stateReady.current) return;
      const metrics = scroll.getMetrics(), pluginZoom = zoom.getState();
      // scrollToPage is asynchronous. Keep the saved page until the viewport
      // lands on the requested page, or the user navigates somewhere else.
      if (restorePage !== null && metrics.currentPage !== restorePage && metrics.currentPage === restoreFrom) return;
      if (restorePage !== null) { restorePage = null; restoreFrom = null; }
      // useZoom's React state lags one render behind the plugin. Persist the
      // live getter so a synchronous onStateChange or restore cannot write the
      // previous zoom or zoomMode. Fit page still re-persists after React
      // publishes the settled currentZoomLevel.
      const scale = pluginZoom.currentZoomLevel;
      const zoomLevel = pluginZoom.zoomLevel;
      const page = metrics.pageVisibilityMetrics.find(item => item.pageNumber === metrics.currentPage);
      if (!page || !scale) return;
      const live = selected.getState().selection;
      // Handler deactivation emits null without user intent; keep the last saved
      // selection so Desktop restart can restore the Highlight toolbar.
      const selectionValue = persistedSelection(live, discardPersistedSelection.current, loadReaderState(document)?.selection);
      if (live) discardPersistedSelection.current = false;
      const value: PdfReaderState = { schema: 1, documentId: document.id, fileDigest: document.fileDigest,
        ...readingPoint(page, scale), zoom: scale, mode: activeNow.current ? 'pdf' : 'text',
        ...(zoomLevel === ZoomMode.FitPage ? { zoomMode: 'fit-page' as const } : {}),
        selection: selectionValue };
      if (!saveReaderState(document, value)) setError('Reading position could not be saved.');
    };
    persistView.current = persist;
    const restore = () => {
      if (restored.current || !scroll.getMetrics().pageVisibilityMetrics.length) return;
      restored.current = true;
      // Numeric plugin defaults never release EmbedPDF's initial viewport gate.
      // Boot with FitPage. Legacy snapshots stored only a numeric scale;
      // keep those fixed, but let saved Fit page adapt to the new viewport.
      if (initial && !focusNow.current && initial.zoomMode !== 'fit-page') zoom.requestZoom(initial.zoom);
      if (!initial || focusNow.current) { stateReady.current = true; persist(); return; }
      if (initial.zoomMode === 'fit-page') fitPageAnchor.current = initial.page;
      restoreFrom = scroll.getMetrics().currentPage;
      restorePage = initial.page;
      scroll.scrollToPage({ pageNumber: initial.page, behavior: 'auto',
        ...(initial.zoomMode !== 'fit-page' ? { pageCoordinates: initial.position, alignX: 0, alignY: 0 } : {}) });
      // Enable writes before selection restore finishes. Fit page can settle
      // while setSelection is still in flight, and persistedSelection keeps
      // the saved range until the live selection returns.
      stateReady.current = true; persist();
      // A freshly opened viewer already has no selection. Avoid waiting for
      // the plugin's clear-selection task before enabling position writes.
      if (!initial.selection) return;
      const focusAtRestore = focusNow.current;
      void selected.setSelection(initial.selection).toPromise().then(() => {
        if (!alive) return;
        // An explicit citation received while geometry was loading wins over a
        // saved selection; it never inherits a different historical selection.
        if (focusNow.current !== focusAtRestore) {
          discardPersistedSelection.current = true;
          selected.clear();
          persist();
          discardPersistedSelection.current = false;
          return;
        }
        persist();
      }, () => {
        if (!alive) return;
        setError('Saved selection could not be restored. The PDF remains readable.');
      });
    };
    const forgetOnEmptySpace = selected.onEmptySpaceClick(() => { discardPersistedSelection.current = true; });
    const unsubscribe = [scroll.onScroll(persist), zoom.onStateChange(persist), selected.onSelectionChange(persist), forgetOnEmptySpace,
      scrollCapability.onLayoutReady(event => { if (event.documentId === documentId) restore(); })];
    restore();
    return () => {
      // Persist before alive=false so teardown-cleared live selection still
      // falls back to the last saved range. Then drop listeners.
      if (stateReady.current) persist();
      alive = false;
      unsubscribe.forEach(stop => stop());
      persistView.current = () => {};
    };
  }, [scroll, zoom, selection, scrollCapability, documentId, document.id, document.fileDigest]);
  // Fit page can change the painted scale after restore or a viewport resize
  // without another scroll/selection event. Persist the live Fit page scale.
  useEffect(() => { persistView.current(); }, [active, zoomState.currentZoomLevel, zoomState.zoomLevel]);

  useEffect(() => {
    const copy = (event: ClipboardEvent) => {
      if (!activeNow.current) return;
      const target = event.target;
      if (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement || (target instanceof HTMLElement && target.isContentEditable)) return;
      const text = selectedText.current.trim();
      if (!text || window.getSelection()?.toString()) return;
      event.preventDefault();
      event.clipboardData?.setData('text/plain', text);
    };
    window.document.addEventListener('copy', copy);
    return () => window.document.removeEventListener('copy', copy);
  }, []);
  useEffect(() => {
    if (!active) { appliedFocus.current = null; return; }
    if (!scrollCapability || !scroll || !viewportCapability || !focus || focus.documentId !== document.id) return;
    const viewport = viewportCapability.forDocument(documentId);
    const apply = () => {
      // The reader stays mounted behind the library. Its previous layout can
      // still be marked ready while the hidden viewport has no usable geometry.
      const { clientWidth, clientHeight } = viewport.getMetrics();
      if (appliedFocus.current === focus || !layoutReady.current || !clientWidth || !clientHeight || viewport.isGated() || !scroll.getMetrics().pageVisibilityMetrics.length) return;
      const rect = focus.rects?.[0], page = document.pages[focus.page - 1];
      if (!page) { setReadingOrigin(null); return; }
      const metrics = scroll.getMetrics();
      const visible = metrics.pageVisibilityMetrics.find(item => item.pageNumber === metrics.currentPage);
      const scale = zoom?.getState().currentZoomLevel;
      if (focus.returnFromVisit === visit && visible && scale && Number.isFinite(scale)) {
        const origin = readingPoint(visible, scale);
        setReadingOrigin(previous => previous?.visit === visit ? previous : { ...origin, visit });
      } else {
        setReadingOrigin(null);
      }
      appliedFocus.current = focus;
      fitPageAnchor.current = focus.page;
      scroll.scrollToPage({ pageNumber: focus.page, behavior: 'auto', ...(rect ? { pageCoordinates: { x: rect.x * page.width, y: rect.y * page.height }, alignY: 50 } : {}) });
      setTarget(focus.annotationId ?? '');
      if (focus.verification && focus.annotationId) { setNotes(true); if (focus.verification.recipe) { setVerificationAnnotation(''); setFisherAnnotation(focus.annotationId); } else { setFisherAnnotation(''); setVerificationAnnotation(focus.annotationId); } }
      setLayoutSource(null);
    };
    const stopLayout = scrollCapability.onLayoutReady(event => { if (event.documentId === documentId) apply(); });
    const stopViewport = viewport.onViewportChange(apply);
    apply();
    return () => { stopLayout(); stopViewport(); };
  }, [active, scroll, scrollCapability, viewportCapability, zoom, focus, document.id, documentId, visit]);
  async function save(value: Record<string, unknown>) {
    setBusy(true); setError(''); setStatus('');
    try {
      const annotation = await api.post<PdfAnnotation>('/api/annotations', { documentId: document.id, fileDigest: document.fileDigest, note, ...value });
      onSaved(annotation); setNotes(true); setTarget(annotation.id); setStatus(t('pdfSaved')); setNote('');
      discardSelection();
    } catch (e) { fail(e); }
    finally { setBusy(false); }
  }
  useEffect(() => capture?.onCaptureArea(event => {
    const page = document.pages[event.pageIndex], { origin, size } = event.rect;
    capture.disableMarqueeCapture();
    void save({ kind: 'figure', page: event.pageIndex + 1, rects: [{ x: origin.x / page.width, y: origin.y / page.height, width: size.width / page.width, height: size.height / page.height }] });
  }), [capture, document, note]);
  async function selected(action: 'save' | 'discuss') {
    try {
      const scope = selection?.forDocument(documentId), parts = scope?.getFormattedSelection() ?? [];
      if (parts.length !== 1) throw new Error(t('pdfOnePage'));
      const quote = (await scope!.getSelectedText().toPromise()).join('\n');
      const part = parts[0], page = document.pages[part.pageIndex];
      const rects = part.segmentRects.map(rect => ({ x: Math.max(0, rect.origin.x / page.width), y: Math.max(0, rect.origin.y / page.height), width: rect.size.width / page.width, height: rect.size.height / page.height }));
      if (action === 'discuss') { onDiscuss?.(quote, { documentId: document.id, fileDigest: document.fileDigest, paperId: document.paperId, page: part.pageIndex + 1, rects, ...(chrome.texPreviewId ? { texPreviewId: chrome.texPreviewId } : {}) }); return; }
      await save({ kind: 'highlight', page: part.pageIndex + 1, quote, rects });
    } catch (e) { fail(e); }
  }
  function go(annotation: PdfAnnotation, retainFocus = false) {
    setLayoutSource(null);
    if (!retainFocus) chrome.onNavigate();
    fitPageAnchor.current = annotation.page;
    const rect = annotation.rects[0], page = document.pages[annotation.page - 1];
    scroll?.scrollToPage({ pageNumber: annotation.page, behavior: 'auto', ...(rect ? { pageCoordinates: { x: rect.x * page.width, y: rect.y * page.height }, alignY: 50 } : {}) });
    setTarget(annotation.id);
  }
  function goLayout(source: PdfSource) {
    const page = document.pages[source.page - 1], rect = source.rects?.[0];
    if (source.documentId !== document.id || source.fileDigest !== document.fileDigest || !page || !rect) return;
    chrome.onNavigate();
    fitPageAnchor.current = source.page;
    scroll?.scrollToPage({ pageNumber: source.page, behavior: 'auto', pageCoordinates: { x: rect.x * page.width, y: rect.y * page.height }, alignY: 50 });
    setTarget('');
    setLayoutSource(source);
  }
  async function selectFisher() {
    if (busy) return;
    setBusy(true); setError('');
    try {
      const { annotation } = await api.post<{ annotation: PdfAnnotation }>('/api/fisher/step', { action: 'select', documentId: document.id });
      onSaved(annotation); go(annotation); setNotes(true); setFisherAnnotation(annotation.id);
    } catch (e) { fail(e); }
    finally { setBusy(false); }
  }
  async function copyImage(annotation: PdfAnnotation) {
    try {
      const blob = await (await fetch(`/api/annotations/${annotation.id}/image`)).blob();
      await navigator.clipboard.write([new ClipboardItem({ 'image/png': blob })]); setStatus(t('pdfCopied'));
    } catch { setError(t('pdfCopyError')); }
  }
  async function addToMatrix() {
    setBusy(true); setError('');
    try { await api.post('/api/matrix', { annotationId: matrixAnnotation, column }); setMatrixAnnotation(''); await onMatrixAdded(); setNotes(false); }
    catch (e) { fail(e); }
    finally { setBusy(false); }
  }
  const jump = (pageNumber: number) => {
    if (!scroll || pageNumber < 1 || pageNumber > document.pages.length) return;
    chrome.onNavigate();
    fitPageAnchor.current = pageNumber;
    scroll.scrollToPage({ pageNumber, behavior: 'auto' });
  };
  function returnToReading() {
    if (!scroll || !viewportCapability || readingOrigin?.visit !== visit) return;
    // The saved point is in displayed-page coordinates, without viewport
    // padding. scrollToPage adds a gap meant for jumps to new content.
    const location = scroll.getRectPositionForPage(readingOrigin.page - 1,
      { origin: readingOrigin.position, size: { width: 0, height: 0 } }, undefined, 0);
    if (!location) return;
    chrome.onNavigate();
    setReadingOrigin(null);
    setTarget('');
    setLayoutSource(null);
    fitPageAnchor.current = readingOrigin.page;
    viewportCapability.forDocument(documentId).scrollTo({ ...location.origin, behavior: 'auto' });
    viewerElement.current?.focus({ preventScroll: true });
  }
  const pager = <div className="pa-reader-pager" onPointerDownCapture={chrome.onNavigate} onClickCapture={chrome.onNavigate} onKeyDownCapture={chrome.onNavigate} onChangeCapture={chrome.onNavigate}>
      {chrome.back && <Button variant="ghost" aria-label={t('backToLibrary')} onClick={chrome.back}>‹</Button>}
      <Button variant="ghost" aria-label={t('pdfPrevious')} disabled={!scroll || scrollState.currentPage <= 1} onClick={() => { jump(scrollState.currentPage - 1); }}>‹</Button>
      <label className="pa-pdf-page-input"><span className="pa-sr-only">{t('pdfPage')}</span><Input aria-label={t('pdfPage')} type="number" min={1} max={document.pages.length} value={scrollState.currentPage || 1} onChange={event => jump(Number(event.target.value))}/><span>/ {document.pages.length}</span></label>
      <Button variant="ghost" aria-label={t('pdfNext')} disabled={!scroll || scrollState.currentPage >= document.pages.length} onClick={() => { jump(scrollState.currentPage + 1); }}>›</Button>
      <Button className="pa-pdf-zoom-inline" variant="ghost" aria-label={t('pdfZoomOut')} onClick={() => zoom?.zoomOut()}>−</Button><Button className="pa-pdf-zoom-inline" variant="ghost" aria-label={t('pdfFitPage')} onClick={() => zoom?.requestZoom(ZoomMode.FitPage)}>{Math.round((zoomState.currentZoomLevel || 1) * 100)}%</Button><Button className="pa-pdf-zoom-inline" variant="ghost" aria-label={t('pdfZoomIn')} onClick={() => zoom?.zoomIn()}>+</Button>
      <Popover className="pa-pdf-zoom-menu" label={t('pdfZoom')} trigger={`${Math.round((zoomState.currentZoomLevel || 1) * 100)}%`} triggerVariant="ghost" contentClassName="pa-pdf-zoom-panel">{() => <><Button variant="ghost" aria-label={t('pdfZoomOut')} onClick={() => zoom?.zoomOut()}>−</Button><Button variant="ghost" onClick={() => zoom?.requestZoom(ZoomMode.FitPage)}>{t('pdfFitPage')}</Button><Button variant="ghost" aria-label={t('pdfZoomIn')} onClick={() => zoom?.zoomIn()}>+</Button></>}</Popover>
      {!readOnly && document.fileDigest === FISHER_PDF_SHA256 && <Button variant="ghost" disabled={busy} onClick={() => void selectFisher()}>{fisherT('select')}</Button>}
      {trailingActions}
    </div>;
  return <PdfActions disabled={!!readOnly} documentId={document.id} annotationCount={annotations.length} readLabel={readLabel} t={t}
    onCapture={() => capture?.toggleMarqueeCapture()} onNotes={() => setNotes(value => !value)} onPageText={() => setPageText(value => !value)} onSave={() => chrome.onSave()} onText={onText}>
    <section ref={viewerElement} className="pa-pdf-viewer" aria-label={readOnly ? 'TeX preview' : t('pdfReader')} tabIndex={0}>
    {chrome.toolbar ? createPortal(pager, chrome.toolbar) : <div className="pa-pdf-inline-toolbar">{pager}</div>}
    {active && readingOrigin?.visit === visit && <div className="pa-pdf-context-action pa-pdf-return">
      <Button variant="ghost" onClick={returnToReading}><Icon family="shell" name="back" size={14}/>{t('pdfReturnToReading')}</Button>
    </div>}
    {captureState.isMarqueeCaptureActive && <div className="pa-pdf-context-action"><Button onClick={() => capture?.disableMarqueeCapture()}>{t('pdfCancelCapture')}</Button></div>}
    {active && hasSelection && !selecting && (!readOnly || onDiscuss) && <div className="pa-pdf-selection" role="toolbar" aria-label={t('pdfSelection')} onKeyDown={event => { if (event.key === 'Escape') discardSelection(); }}>{!readOnly && <Input aria-label={t('pdfNote')} placeholder={t('pdfNote')} maxLength={4000} value={note} onChange={event => setNote(event.target.value)}/>}<div className="pa-pdf-selection-actions">{!readOnly && <Button className="pa-pdf-selection-save" variant="ghost" disabled={busy} onClick={() => void selected('save')}>{t('pdfHighlight')}</Button>}{onDiscuss && <Button variant="ghost" disabled={busy} onClick={() => void selected('discuss')}>{t('discussSelection')}</Button>}<Button className="pa-pdf-selection-close" variant="ghost" onClick={() => discardSelection()}>{t('close')}</Button></div></div>}
    {error && <Feedback kind="error">{error}<Button variant="ghost" onClick={() => setError('')}>{t('dismiss')}</Button></Feedback>}
    {(busy || status) && <div role="status" className="pa-pdf-status">{busy ? t('pdfSaving') : status}</div>}
    <div className="pa-pdf-body" data-notes={notes}>
      <Viewport documentId={documentId} className="pa-pdf-viewport"
        onWheelCapture={() => { fitPageAnchor.current = null; }}
        onPointerDownCapture={() => { fitPageAnchor.current = null; }}
        onKeyDownCapture={event => {
          if (['ArrowUp', 'ArrowDown', 'PageUp', 'PageDown', 'Home', 'End', ' '].includes(event.key)) fitPageAnchor.current = null;
        }} style={{ height: '100%', minHeight: 0, background: 'var(--pero-surface-muted)' }}>
        <Scroller className="pa-pdf-scroller" documentId={documentId} renderPage={({ width, height, pageIndex }) => <div className="pa-pdf-page" data-page-number={pageIndex + 1} data-selection-ready={!!selectionState?.documents[documentId]?.geometry[pageIndex]} style={{ width, height, position: 'relative', background: 'white' }} onClick={event => {
          if (!chrome.onSourcePoint || !(event.metaKey || event.ctrlKey)) return;
          event.preventDefault(); const bounds = event.currentTarget.getBoundingClientRect();
          chrome.onSourcePoint(pageIndex + 1, (event.clientX - bounds.left) / bounds.width, (event.clientY - bounds.top) / bounds.height);
        }}>
          {/* RenderLayer, source overlays, and backend crops use the unrotated
              page. Default PagePointerProvider applies the PDF's intrinsic
              rotation again, putting gestures in a different coordinate space. */}
          <PagePointerProvider documentId={documentId} pageIndex={pageIndex} rotation={0}>
            <RenderLayer documentId={documentId} pageIndex={pageIndex} draggable={false}/>
            <div className="pa-pdf-marks" aria-hidden="true">{layoutSource?.page === pageIndex + 1 && layoutSource.rects?.map((rect, i) => <span key={`layout:${i}`} data-layout-region="true" data-focused="true" style={{ left: `${rect.x * 100}%`, top: `${rect.y * 100}%`, width: `${rect.width * 100}%`, height: `${rect.height * 100}%` }}/>)}{focus?.page === pageIndex + 1 && focus.rects?.map((rect, i) => <span key={`citation:${i}`} data-citation-region="true" data-focused="true" style={{ left: `${rect.x * 100}%`, top: `${rect.y * 100}%`, width: `${rect.width * 100}%`, height: `${rect.height * 100}%` }}/>) }{annotations.filter(item => item.page === pageIndex + 1).flatMap(item => item.rects.map((rect, i) => <span key={`${item.id}:${i}`} data-annotation-id={item.id} data-kind={item.kind} data-focused={target === item.id} style={{ left: `${rect.x * 100}%`, top: `${rect.y * 100}%`, width: `${rect.width * 100}%`, height: `${rect.height * 100}%` }}/>))}</div>
            <SelectionLayer documentId={documentId} pageIndex={pageIndex}/><MarqueeCapture documentId={documentId} pageIndex={pageIndex}/>
          </PagePointerProvider>
        </div>}/>
      </Viewport>
      {notes && <aside className="pa-pdf-notes" aria-label={t('pdfNotes')}><Toolbar><h2>{t('pdfNotes')}</h2><Button variant="ghost" aria-label={t('closeAnnotations')} onClick={() => setNotes(false)}>×</Button></Toolbar>{!annotations.length && <p>{t('pdfNoNotes')}</p>}{annotations.map(annotation => <article key={annotation.id} data-note-id={annotation.id}><Button variant="ghost" onClick={() => go(annotation)}>{t('pdfPage')} {annotation.page} ↗</Button>{annotation.kind === 'figure' ? <><img src={`/api/annotations/${annotation.id}/image`} alt={`${t('pdfFigure')} · ${t('pdfPage')} ${annotation.page}`}/><div className="pa-actions"><Button onClick={() => void copyImage(annotation)}>{t('pdfCopyImage')}</Button><a href={`/api/annotations/${annotation.id}/image`} download={`figure-${annotation.page}.png`}>{t('pdfDownload')}</a></div></> : <blockquote>{annotation.quote}</blockquote>}{annotation.note && <p>{annotation.note}</p>}<div className="pa-actions"><Button variant="ghost" onClick={() => setMatrixAnnotation(annotation.id)}>{t('pdfAddMatrix')}</Button>{annotation.kind === 'figure' && <Button variant="ghost" aria-expanded={numericAnnotation === annotation.id} onClick={() => { go(annotation); setNumericAnnotation(current => current === annotation.id ? '' : annotation.id); }}>{numericT('values')}</Button>}{isFisherSource(annotation, document.fileDigest) && <Button variant="ghost" aria-expanded={fisherAnnotation === annotation.id} onClick={() => { go(annotation); setFisherAnnotation(current => current === annotation.id ? '' : annotation.id); }}>{fisherT('verify')}</Button>}{annotation.kind === 'highlight' && reproductionPolicy(annotation.quote) && <Button variant="ghost" aria-expanded={verificationAnnotation === annotation.id} onClick={() => setVerificationAnnotation(current => current === annotation.id ? '' : annotation.id)}>{t('reproductionVerify')}</Button>}</div>{fisherAnnotation === annotation.id && <FisherReproduction key={focus?.annotationId === annotation.id ? focus.verification?.attemptId ?? annotation.id : annotation.id} initial={focus?.annotationId === annotation.id && focus.verification?.recipe ? focus.verification : undefined} api={api} annotation={annotation} onSource={() => go(annotation, focus?.annotationId === annotation.id && !!focus.verification?.receipt)}/>} {numericAnnotation === annotation.id && <NumericValues key={annotation.id} api={api} annotation={annotation} onSource={() => go(annotation)} onLayoutSource={goLayout}/>} {verificationAnnotation === annotation.id && <Reproduction key={focus?.annotationId === annotation.id ? focus.verification?.attemptId ?? annotation.id : annotation.id} api={api} annotation={annotation} initial={focus?.annotationId === annotation.id ? focus.verification : undefined} t={t}/>} {matrixAnnotation === annotation.id && <div className="pa-pdf-matrix-field" role="group" aria-label={t('pdfColumn')} onKeyDown={event => { if (event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229) return; if (event.key === 'Enter' && column.trim() && !busy) { event.preventDefault(); void addToMatrix(); } if (event.key === 'Escape') setMatrixAnnotation(''); }}><Input aria-label={t('pdfColumn')} value={column} maxLength={80} onChange={event => setColumn(event.target.value)}/><Button onClick={() => void addToMatrix()} disabled={busy || !column.trim()}>{t('pdfAddMatrix')}</Button></div>}</article>)}</aside>}
    </div>
    {pageText && <div className="pa-pdf-page-text"><Toolbar><h2>{t('pdfPageText')}</h2>{onDiscuss && <Button onClick={() => { const page = document.pages[(scrollState.currentPage || 1) - 1]; setPageText(false); onDiscuss(page.text, { documentId: document.id, fileDigest: document.fileDigest, page: page.number }); }}>{t('discussPage')}</Button>}<Button onClick={() => setPageText(false)}>{t('close')}</Button></Toolbar><pre tabIndex={0}>{document.pages[(scrollState.currentPage || 1) - 1]?.text}</pre></div>}
  </section></PdfActions>;
}
