import React, { useEffect, useRef, useState } from 'react';
import cytoscape, { type Core, type ElementDefinition } from 'cytoscape';
import { useAppContext } from '@pero/app-sdk';
import { subscribeTheme } from '@pero/app-sdk/themes';
import { Icon, IconButton } from '@pero/app-sdk/ui';
import { claimRanks, layeredLayout, schemaColumns, segmentPlacement, type Box } from './graph-layout';
import { candidatePattern, dashOffset, mixHex, settleDone, settleRing, stepSettle, unalignedPattern } from './identity-motion';
import { mountLens, type Motion } from './lens';
import type { Translate, VerifiedAlignment } from './ontology';
import { maxStep, type Frame, type Spring } from './optics';
import { nodeReadings, tagLabels, type GraphData } from './relation-graph';
import type { Target } from './shared-motion';
import { conceptIcons, TypeGlyph } from './status';

const maxFitZoom = 1.2, minZoom = 0.125, maxZoom = 3;
const kindOrder = Object.keys(conceptIcons);

/** A node is drawn as an entity tag: glyph and name inside one pill, sized from the measured name. */
type TagMetrics = { font: number; line: number; padX: number; glyph: number; gap: number; maxText: number; minHeight: number; radius: number };
const tagMetrics: Record<'claims' | 'schema', TagMetrics> = {
  claims: {font: 12, line: 15, padX: 11, glyph: 14, gap: 6, maxText: 150, minHeight: 30, radius: 15},
  schema: {font: 13, line: 16, padX: 14, glyph: 15, gap: 7, maxText: 160, minHeight: 36, radius: 10},
};

let measureCanvas: HTMLCanvasElement | null = null;
const context2d = () => (measureCanvas ??= document.createElement('canvas')).getContext('2d')!;

/** Breaks at whitespace, as cytoscape's `text-wrap: wrap` does, so the box fits the drawn lines. */
function tagBox(label: string, family: string, metrics: TagMetrics): Box {
  const context = context2d();
  context.font = `600 ${metrics.font}px ${family}`;
  const lines: string[] = [];
  for (const word of label.split(/\s+/).filter(Boolean)) {
    const last = lines.at(-1);
    if (last !== undefined && context.measureText(last + ' ' + word).width <= metrics.maxText) lines[lines.length - 1] = last + ' ' + word;
    else lines.push(word);
  }
  const text = Math.max(...lines.map(line => context.measureText(line).width), 0);
  return {
    width: Math.ceil(metrics.padX * 2 + metrics.glyph + metrics.gap + text),
    height: Math.max(metrics.minHeight, lines.length * metrics.line + 14),
  };
}

/** A CSS colour as `#rrggbb`, the form cytoscape parses. */
function hex(value: string) {
  const context = context2d();
  context.fillStyle = '#000000';
  context.fillStyle = value;
  return context.fillStyle;
}

/** The zoom a button spring is heading for: the next press multiplies this, not the zoom still in flight. */
const pendingZoom = new WeakMap<Core, number>();

/** The reader or a fit takes the viewport, so the spring stops and its target is dropped. */
function stopZoomSpring(graph: Core) {
  graph.stop(true);
  pendingZoom.delete(graph);
}

/** A viewport animation still in flight would overwrite the fit on its next frame, so the fit stops it first. */
function fit(graph: Core) {
  stopZoomSpring(graph);
  graph.fit(graph.elements().not('.dimmed'), Math.min(48, graph.width() * 0.07, graph.height() * 0.08));
  if (graph.zoom() > maxFitZoom) {
    graph.zoom({level: maxFitZoom, renderedPosition: {x: graph.width() / 2, y: graph.height() / 2}});
  }
}

/** Keys that move the focus through the tags in reading order, row by row; `at` is -1 while nothing is focused. */
const forward = (at: number, count: number) => (at + 1) % count, backward = (at: number, count: number) => at <= 0 ? count - 1 : at - 1;
const focusSteps: Record<string, (at: number, count: number) => number> = {
  ArrowRight: forward, ArrowDown: forward, ArrowLeft: backward, ArrowUp: backward, Home: () => 0, End: (_, count) => count - 1,
};

/**
 * The Graph tab's canvas reads one entity at a time: the focused node, chosen with the pointer or with the arrow keys
 * on the focused canvas, carries the loupe and its readings. Schema draws classes and has no loupe.
 */
/** Where a tag is drawn now, in viewport pixels on the graph's stage: undefined while the stage is not laid out, null when there is no such tag. */
export type MeasureTag = (id: string) => Target;

export function GraphCanvas({ data, selected, focused, mode, anchor, settling, onSettled, measureRef, takeFocus, onSelectEdge, onSelectNode, onOpenNode, t }: {
  data: GraphData; selected?: string; focused?: string; mode?: 'schema'; anchor?: string;
  measureRef?: React.MutableRefObject<MeasureTag | null>; takeFocus?: () => boolean;
  /** A verified alignment whose node has yet to settle from its old dashes into the solid ring. */
  settling?: VerifiedAlignment; onSettled?: () => void;
  onSelectEdge: (id: string) => void; onSelectNode: (id: string) => void; onOpenNode?: (id: string) => void; t: Translate;
}) {
  const { active } = useAppContext();
  const section = useRef<HTMLElement>(null);
  const element = useRef<HTMLDivElement>(null);
  const glyphs = useRef<HTMLDivElement>(null);
  const controls = useRef<HTMLDivElement>(null);
  const lensHost = useRef<HTMLDivElement>(null);
  const dial = useRef<HTMLDivElement>(null);
  const loupe = useRef<HTMLDivElement>(null);
  const loupeHost = useRef<HTMLDivElement>(null);
  const reads = mode !== 'schema';
  const graph = useRef<Core | null>(null);
  const priorAnchor = useRef<string | undefined>(undefined);
  const lens = useRef<ReturnType<typeof mountLens> | null>(null);
  const translate = useRef(t);
  translate.current = t;
  const palette = useRef({candidate: '#000000', unaligned: '#000000', verified: '#000000'});
  const settle = useRef<{ alignment: VerifiedAlignment; progress: Spring } | null>(null);
  const settled = useRef(onSettled);
  settled.current = onSettled;
  const metrics = tagMetrics[mode === 'schema' ? 'schema' : 'claims'];

  useEffect(() => {
    if (!active || !element.current) return;
    const container = element.current;
    const cy = cytoscape({
      container, minZoom, maxZoom, boxSelectionEnabled: false,
      autounselectify: true, layout: {name: 'preset'},
    });
    const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
    /*
     * Identity motion rides the lens's frames and gates. A same-name candidate's dashes flow slowly while the loop may
     * run, and wait without a frame while it may not; reduced motion keeps them still. A verified alignment's node closes
     * its old dashes into the solid ring on one spring, then hands back to the stylesheet.
     */
    let flowed = 0, offset: number | null = null;
    function identityFrame(frame: Frame): Motion {
      const candidates = cy.nodes("[identity='candidate']");
      let motion: Motion = 'still';
      if (frame.still || candidates.empty()) {
        if (offset !== null) { cy.nodes().removeStyle('border-dash-offset'); offset = null; }
      } else if (!frame.loopAllowed) motion = 'waiting';
      else {
        flowed += Math.min(frame.dt, maxStep);
        const next = Math.round(dashOffset(flowed) * 2) / 2;
        if (next !== offset) candidates.style('border-dash-offset', offset = next);
        motion = 'moving';
      }
      const current = settle.current;
      if (!current) return motion;
      const node = cy.getElementById(current.alignment.into);
      current.progress = stepSettle(current.progress, frame.dt, frame.still);
      if (settleDone(current.progress) || !node.isNode()) {
        node.removeStyle('border-style border-dash-pattern border-dash-offset border-color border-cap');
        settle.current = null;
        settled.current?.();
        return motion;
      }
      const from = current.alignment.identity === 'unaligned' ? 'unaligned' : 'candidate';
      const ring = settleRing(current.progress.value, from === 'unaligned' ? unalignedPattern : candidatePattern);
      node.style({
        'border-style': 'dashed', 'border-dash-pattern': [ring.dash, ring.gap], 'border-dash-offset': offset ?? 0,
        'border-cap': from === 'unaligned' ? 'round' : 'butt', 'border-color': mixHex(palette.current[from], palette.current.verified, ring.solid),
      });
      return 'moving';
    }
    const glass = lens.current = mountLens({cy, section: section.current!, controls: controls.current!, host: lensHost.current!, dial: dial.current!,
      loupe: loupe.current && loupeHost.current ? {element: loupe.current, host: loupeHost.current} : undefined,
      reading: percent => translate.current('zoomReading', {percent}), onFrame: identityFrame});
    const themeSheet = () => {
      const style = getComputedStyle(container);
      const color = (name: string) => hex(style.getPropertyValue(name).trim());
      const text = color('--pero-text'), muted = color('--pero-text-muted'), surface = color('--ontology-stage');
      const page = color('--ontology-stage-muted'), accent = color('--ontology-accent'), focusFill = color('--ontology-accent-soft'), warning = color('--pero-warning');
      const line = color('--ontology-edge'), ring = color('--ontology-ring'), ink = color('--ontology-glyph-ink');
      palette.current = {candidate: warning, unaligned: muted, verified: ink};
      /* Hover and focus settle with a damped curve instead of jumping; a reduced-motion reader gets the end state at once. */
      const still = reducedMotion.matches;
      const motion = (properties: string) => still ? {} : {
        'transition-property': properties, 'transition-duration': 0.24, 'transition-timing-function': 'ease-out-expo',
      };
      const glyph = (kind: string, tint: string) => {
        const svg = glyphs.current?.querySelector(`[data-glyph="${kind}"] svg`)?.cloneNode(true) as SVGElement | undefined;
        if (!svg) return 'none';
        svg.setAttribute('color', tint);
        svg.setAttribute('width', String(metrics.glyph));
        svg.setAttribute('height', String(metrics.glyph));
        return 'data:image/svg+xml;utf8,' + encodeURIComponent(new XMLSerializer().serializeToString(svg));
      };
      /* Every type is drawn in the same ink on the same stage; the glyph alone names the type. */
      const images = kindOrder.map(kind => glyph(kind, ink));
      const sheet = [
        {selector: 'node', style: {
          shape: 'round-rectangle', width: 'data(width)', height: 'data(height)', 'corner-radius': metrics.radius,
          label: 'data(label)', 'text-valign': 'center', 'text-halign': 'center', 'text-margin-x': (metrics.glyph + metrics.gap) / 2,
          'text-wrap': 'wrap', 'text-max-width': metrics.maxText + 1 + 'px', 'line-height': metrics.line / metrics.font,
          'font-family': style.fontFamily, 'font-size': metrics.font, 'font-weight': 600, color: text, 'min-zoomed-font-size': 7,
          'background-color': surface, 'border-width': 1.5, 'border-color': ring,
          'background-fit': 'none', 'background-clip': 'none', 'background-width': metrics.glyph, 'background-height': metrics.glyph,
          'background-position-x': metrics.padX, 'background-position-y': '50%',
          'outline-width': 0, 'outline-offset': 3, 'outline-color': accent, ...motion('outline-width, outline-color, opacity'),
        }},
        ...kindOrder.map((kind, index) => ({selector: "node[kind='" + kind + "']", style: {'background-image': images[index]}})),
        /* Identity is the ring: solid and strong once verified, amber dashes for a same-name candidate, round dots for an unaligned name. */
        {selector: "node[identity='verified']", style: {'border-width': 2.5, 'border-color': ink}},
        {selector: "node[identity='candidate']", style: {'border-style': 'dashed', 'border-dash-pattern': [6, 3.5], 'border-color': warning, 'border-width': 2.5}},
        {selector: "node[identity='unaligned']", style: {
          'border-style': 'dashed', 'border-dash-pattern': [0.01, 4.5], 'border-cap': 'round', 'border-width': 2.25, 'border-color': muted,
        }},
        {selector: 'edge', style: {
          width: 1.25, 'curve-style': 'bezier', 'line-color': line, 'target-arrow-shape': 'triangle', 'target-arrow-color': line,
          'arrow-scale': 0.8, 'source-distance-from-node': 2, 'target-distance-from-node': 2,
          'font-family': style.fontFamily, 'font-size': 11, 'font-weight': 500, color: muted, 'min-zoomed-font-size': 8,
          'text-background-color': page, 'text-background-opacity': 0.92, 'text-background-padding': '3px', 'text-background-shape': 'roundrectangle',
          'control-point-step-size': 28, ...motion('line-color, target-arrow-color, width, opacity'),
        }},
        {selector: 'edge[weights]', style: {
          'curve-style': 'round-segments', 'edge-distances': 'node-position', 'segment-weights': 'data(weights)',
          'segment-distances': 'data(distances)', 'segment-radii': 14,
        }},
        {selector: 'edge:loop', style: {'loop-direction': '0deg', 'loop-sweep': '-64deg', 'control-point-step-size': 56}},
        {selector: 'edge[pending]', style: {'line-style': 'dashed', 'line-dash-pattern': [6, 4], 'line-color': warning, 'target-arrow-color': warning}},
        {selector: 'edge[rejected]', style: {'line-style': 'dashed', 'line-dash-pattern': [5, 4]}},
        {selector: 'edge[labelVisible], edge.hover, edge.neighbor, edge.current', style: {label: 'data(label)'}},
        {selector: 'edge.hover', style: {'line-color': muted, 'target-arrow-color': muted, color: text}},
        {selector: 'node.hover', style: {'outline-width': 2, 'outline-color': color('--ontology-hover-ring')}},
        {selector: 'node.faded', style: {opacity: 0.62}},
        {selector: 'edge.faded', style: {opacity: 0.45}},
        {selector: '.dimmed', style: {opacity: 0.14}},
        {selector: 'edge.faded, edge.dimmed', style: {label: ''}},
        /* The accent lights one thing at a time: the current relation and its ends, or the focused entity. */
        {selector: 'edge.current', style: {width: 2.25, 'line-color': accent, 'target-arrow-color': accent, color: accent, 'font-weight': 650, 'z-index': 10}},
        {selector: 'edge[pending].current', style: {'line-color': warning, 'target-arrow-color': warning, color: warning}},
        {selector: 'node.current', style: {'outline-width': 2, 'outline-color': accent}},
        {selector: 'node.neighborhood-anchor', style: {'background-color': focusFill}},
        {selector: 'node.focused', style: {'outline-width': 2.5, 'outline-color': accent, 'z-index': 10}},
      ] as cytoscape.StylesheetJson;
      return {sheet, images};
    };
    cy.style(themeSheet().sheet);
    /** A glyph swapped in while its SVG is still decoding can stay blank, so a theme change decodes first. */
    const applyTheme = () => {
      const {sheet, images} = themeSheet();
      glass.restyle();
      void Promise.allSettled(images.map(src => Object.assign(new Image(), {src}).decode()))
        .then(() => { if (!cy.destroyed()) cy.style(sheet); });
    };
    /* The Host context carries light/dark and its palette; an SDK theme switch (high contrast) and the motion preference arrive on their own. */
    window.addEventListener('pero:app:context-changed', applyTheme);
    const stopTheme = subscribeTheme(applyTheme);
    /* Turning reduced motion on lands a zoom spring still in flight on its target at the next frame. */
    const motionChanged = () => {
      if (reducedMotion.matches) {
        cy.stop(true, true);
        pendingZoom.delete(cy);
      }
      applyTheme();
    };
    reducedMotion.addEventListener('change', motionChanged);
    /* Cytoscape emits these only for the reader's own pan, wheel zoom and pinch; a spring left running would pull the viewport back. */
    cy.on('dragpan scrollzoom pinchzoom', () => stopZoomSpring(cy));
    cy.on('mouseover', 'node, edge', event => {
      event.target.addClass('hover');
      if (event.target.isNode()) event.target.connectedEdges().addClass('hover');
      container.style.cursor = 'pointer';
    });
    cy.on('mouseout', 'node, edge', () => {
      cy.elements('.hover').removeClass('hover');
      container.style.cursor = '';
    });
    let width = container.clientWidth, height = container.clientHeight;
    const size = new ResizeObserver(() => {
      if (!container.clientWidth || !container.clientHeight) return;
      if (width === container.clientWidth && height === container.clientHeight) return;
      width = container.clientWidth;
      height = container.clientHeight;
      cy.resize();
      if (cy.elements().nonempty()) fit(cy);
    });
    size.observe(container);
    graph.current = cy;
    if (measureRef) measureRef.current = id => {
      if (cy.destroyed()) return null;
      if (!container.clientWidth) return undefined;
      /* The tags are laid out in the same commit that mounts the graph, so a graph without this one does not have it. */
      const node = cy.getElementById(id);
      if (!node.isNode()) return null;
      const stage = container.getBoundingClientRect(), box = node.renderedBoundingBox(
        /* The focus outline is not the tag; cytoscape takes `includeOutlines`, its typings omit it. */
        {includeLabels: false, includeOverlays: false, includeOutlines: false} as cytoscape.BoundingBoxOptions);
      return {shape: {x: stage.left + box.x1, y: stage.top + box.y1, width: box.w, height: box.h, font: metrics.font * cy.zoom(), chrome: 1},
        stage: {x: stage.left, y: stage.top, width: stage.width, height: stage.height}};
    };
    if (takeFocus?.()) section.current?.focus({preventScroll: true});
    return () => {
      if (measureRef) measureRef.current = null;
      window.removeEventListener('pero:app:context-changed', applyTheme);
      stopTheme();
      reducedMotion.removeEventListener('change', motionChanged);
      size.disconnect();
      glass.destroy();
      cy.destroy();
      graph.current = lens.current = null;
    };
  }, [active, mode]);

  useEffect(() => { lens.current?.redraw(); }, [t]);

  useEffect(() => {
    const cy = graph.current;
    if (!cy || !element.current) return;
    const family = getComputedStyle(element.current).fontFamily;
    const labels = tagLabels(data.nodes, t);
    const boxes = new Map(data.nodes.map(node => [node.id, tagBox(labels.get(node.id)!, family, metrics)]));
    const showEdgeLabels = mode === 'schema'
      ? new Set(data.edges.map(edge => edge.predicate)).size > 1 && data.edges.length <= 12
      : data.edges.length <= 8;
    const elements: ElementDefinition[] = [
      ...data.nodes.map(node => ({data: {...node, label: labels.get(node.id), ...boxes.get(node.id)}})),
      ...data.edges.map(({id, source, target, predicate, evidenceCount, rejected, pending}) => ({data: {
        id, source, target, label: anchor && pending ? t('pendingEdgeLabel', {predicate: t(predicate)})
          : evidenceCount && evidenceCount > 1 ? t('graphEdgeLabel', {predicate: t(predicate), count: evidenceCount}) : t(predicate),
        ...(rejected ? {rejected: true} : {}), ...(anchor && pending ? {pending: true} : {}), ...(showEdgeLabels ? {labelVisible: true} : {}),
      }})),
    ];
    const topologyChanged = cy.elements().length !== elements.length || elements.some(entry => cy.getElementById(entry.data.id!).empty());
    cy.batch(() => {
      if (topologyChanged) {
        cy.elements().remove();
        cy.add(elements);
      } else {
        for (const {data} of elements) {
          const item = cy.getElementById(data.id!);
          item.removeData('rejected pending labelVisible');
          item.data(data);
        }
      }
    });
    if (topologyChanged || priorAnchor.current !== anchor) {
      priorAnchor.current = anchor;
      const {positions, routes} = mode === 'schema'
        ? layeredLayout(data, schemaColumns(data), boxes, 'columns') : layeredLayout(data, claimRanks(data, kindOrder), boxes, 'rows');
      if (anchor) {
        const incoming = new Set(data.edges.filter(edge => edge.target === anchor).map(edge => edge.source));
        const left = data.nodes.filter(node => node.id !== anchor && incoming.has(node.id));
        const right = data.nodes.filter(node => node.id !== anchor && !incoming.has(node.id));
        const centre = boxes.get(anchor)?.width ?? 0;
        positions[anchor] = {x: 0, y: 0};
        for (const [side, nodes] of [[-1, left], [1, right]] as const) {
          nodes.forEach((node, index) => {
            const width = boxes.get(node.id)?.width ?? 0;
            positions[node.id] = {x: side * (centre / 2 + width / 2 + 198), y: (index - (nodes.length - 1) / 2) * 145};
          });
        }
      }
      cy.layout({name: 'preset', positions, fit: false}).run();
      cy.edges().forEach(edge => {
        const route = routes[edge.id()];
        edge.removeData('weights distances');
        if (!anchor && route) edge.data(segmentPlacement(positions[edge.data('source')], positions[edge.data('target')], route));
      });
      fit(cy);
    }
  }, [active, data, mode, anchor, t]);

  useEffect(() => {
    const cy = graph.current;
    if (!cy) return;
    const edge = cy.getElementById(selected ?? ''), node = cy.getElementById(focused ?? '');
    cy.elements().removeClass('current focused neighborhood-anchor neighbor dimmed faded');
    if (node.isNode()) {
      const neighborhood = node.closedNeighborhood();
      cy.elements().difference(neighborhood).addClass('dimmed');
      node.connectedEdges().addClass('neighbor');
      node.addClass(anchor ? 'focused neighborhood-anchor' : 'focused');
    }
    edge.addClass('current');
    if (edge.isEdge()) {
      if (!anchor) edge.connectedNodes().addClass('current');
      if (!node.isNode()) cy.elements().difference(edge.union(edge.connectedNodes())).addClass('faded');
    }
    const tap = (event: cytoscape.EventObject) => {
      const item = event.target;
      if (item.isEdge()) onSelectEdge(item.id());
      else onSelectNode(item.id());
    };
    cy.on('tap', 'node, edge', tap);
    return () => { cy.off('tap', 'node, edge', tap); };
  }, [active, anchor, data, focused, mode, onSelectEdge, onSelectNode, selected]);

  useEffect(() => { lens.current?.focus(reads ? focused ?? '' : ''); }, [active, focused, mode]);

  /* The settle starts once its node is laid out as verified; with no such node in view there is nothing to settle. */
  useEffect(() => {
    const cy = graph.current;
    if (!cy || !settling || settle.current?.alignment.sequence === settling.sequence) return;
    if (cy.getElementById(settling.into).data('identity') !== 'verified') { onSettled?.(); return; }
    settle.current = {alignment: settling, progress: {value: 0, velocity: 0}};
    lens.current?.wake();
  }, [active, data, settling]);

  const keyDown = (event: React.KeyboardEvent) => {
    const cy = graph.current;
    if (!cy || event.target !== event.currentTarget) return;
    if (event.key === 'Enter' && focused && onOpenNode) onOpenNode(focused);
    else if (event.key === 'Escape' && focused) onSelectNode('');
    else {
      const move = focusSteps[event.key], order = cy.nodes().toArray()
        .sort((a, b) => a.position('y') - b.position('y') || a.position('x') - b.position('x')).map(node => node.id());
      if (!move || !order.length) return;
      onSelectNode(order[move(order.indexOf(focused ?? ''), order.length)]);
    }
    event.preventDefault();
  };
  const focusedNode = reads ? data.nodes.find(node => node.id === focused) : undefined;
  const readings = focusedNode && nodeReadings(data, focusedNode.id);
  /* The status announces a tag once, as the focus lands on it; the ruler keeps reading its counts as a filter changes them. */
  const [announced, setAnnounced] = useState({id: '', text: ''});
  if (announced.id !== (focusedNode?.id ?? '')) {
    setAnnounced({id: focusedNode?.id ?? '', text: focusedNode && readings ? t('focusReading', {name: focusedNode.label, ...readings}) : ''});
  }

  const zoom = (factor: number) => {
    const cy = graph.current;
    if (!cy) return;
    const level = Math.min(maxZoom, Math.max(minZoom, (pendingZoom.get(cy) ?? cy.zoom()) * factor));
    const target = {level, renderedPosition: {x: cy.width() / 2, y: cy.height() / 2}};
    cy.stop(true);
    /* The viewport settles on a spring with a slight overshoot; a reduced-motion reader gets the new zoom at once. */
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) {
      pendingZoom.delete(cy);
      cy.zoom(target);
      return;
    }
    pendingZoom.set(cy, level);
    /* cytoscape parses `spring(tension, friction)`; its typings list only the bare easing names. */
    cy.animate({
      zoom: target, duration: 420, easing: 'spring(400, 29)' as cytoscape.Css.TransitionTimingFunction,
      complete: () => { if (pendingZoom.get(cy) === level) pendingZoom.delete(cy); },
    });
  };
  const kinds = kindOrder.filter(kind => data.nodes.some(node => node.kind === kind));

  return <section ref={section} className="ontology-graph" data-neighborhood={anchor ? '' : undefined} aria-label={t(mode === 'schema' ? 'schemaCanvas' : 'canvas')}
    tabIndex={reads ? 0 : undefined} aria-keyshortcuts={reads ? 'ArrowLeft ArrowRight ArrowUp ArrowDown Home End Enter Escape' : undefined}
    onKeyDown={reads ? keyDown : undefined}>
    <div ref={element} className="ontology-canvas" data-graph aria-hidden="true"/>
    {reads && !anchor && <div className="ontology-loupe-layer" aria-hidden="true">
      <div ref={loupe} className="ontology-loupe">
        <div ref={loupeHost} className="ontology-loupe-glass"/>
        <span className="ontology-loupe-ring"/>
        {readings && <span className="ontology-loupe-ruler">
          <span className="ontology-loupe-reading" data-reading="relations"><span className="ontology-reading">{readings.relations}</span>{t('relationsReading')}</span>
          <span className="ontology-loupe-reading" data-reading="evidence"><span className="ontology-reading">{readings.evidence}</span>{t('evidenceReading')}</span>
        </span>}
      </div>
    </div>}
    {reads && <p className="pero-visually-hidden" role="status">{announced.text}</p>}
    <div ref={glyphs} hidden>{kindOrder.map(kind => <span key={kind} data-glyph={kind}><Icon name={conceptIcons[kind]} size={metrics.glyph}/></span>)}</div>
    {mode !== 'schema' && !anchor && <div className="ontology-legend" role="group" aria-label={t('legend')}>
      <ul aria-label={t('type')}>{kinds.map(kind => <li key={kind}><TypeGlyph kind={kind}/>{t(kind)}</li>)}</ul>
      <ul aria-label={t('legendNodes')}>
        {(['verified', 'candidate', 'unaligned'] as const).map(identity =>
          <li key={identity}><span className="ontology-legend-node" data-identity={identity}/>{t(identity)}</li>)}
      </ul>
      <ul aria-label={t('legendEdges')}>
        <li><span className="ontology-legend-edge"/>{t('legendReviewed')}</li>
        <li><span className="ontology-legend-edge" data-rejected/>{t('rejected')}</li>
      </ul>
    </div>}
    <div ref={controls} className="ontology-view-controls">
      <div ref={lensHost} className="ontology-lens" aria-hidden="true"/>
      <IconButton label={t(anchor ? 'zoomOut' : 'zoomIn')} onClick={() => zoom(anchor ? 1 / 1.2 : 1.2)}><Icon name={anchor ? 'minus' : 'plus'}/></IconButton>
      <div ref={dial} className="ontology-lens-dial" role="img"/>
      <IconButton label={t(anchor ? 'zoomIn' : 'zoomOut')} onClick={() => zoom(anchor ? 1.2 : 1 / 1.2)}><Icon name={anchor ? 'plus' : 'minus'}/></IconButton>
      <IconButton label={t('fit')} onClick={() => { if (graph.current) fit(graph.current); }}><Icon name="maximize"/></IconButton>
    </div>
  </section>;
}
