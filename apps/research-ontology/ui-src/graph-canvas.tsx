import React, { useEffect, useRef } from 'react';
import cytoscape, { type Core, type ElementDefinition, type Position } from 'cytoscape';
import { useAppContext } from '@pero/app-sdk';
import { Icon, IconButton } from '@pero/app-sdk/ui';
import type { Translate } from './ontology';
import type { GraphData } from './relation-graph';
import { conceptIcons, TypeGlyph } from './status';

const maxFitZoom = 1.2;
const kindOrder = Object.keys(conceptIcons);
/** Where a claim's concepts sit when read top to bottom: study, method, data and metrics, result. */
const claimRank: Record<string, number> = {study: 0, method: 1, research_domain: 2, dataset: 2, metric: 2, result: 3};
const columnGap = 112, rowGap = 26;
/** An edge that skips a rank bends around the node in its way only when a short detour clears it. */
const maxDetour = 40;

/** A node is drawn as an entity tag: glyph and name inside one pill, sized from the measured name. */
type TagMetrics = { font: number; line: number; padX: number; glyph: number; gap: number; maxText: number; minHeight: number; radius: number };
const tagMetrics: Record<'claims' | 'schema', TagMetrics> = {
  claims: {font: 12, line: 15, padX: 11, glyph: 14, gap: 6, maxText: 150, minHeight: 30, radius: 15},
  schema: {font: 13, line: 16, padX: 14, glyph: 15, gap: 7, maxText: 160, minHeight: 36, radius: 10},
};
type Box = { width: number; height: number };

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

/** A CSS colour as `#rrggbb`, so it can be mixed for an opaque tint that hides edges passing underneath. */
function hex(value: string) {
  const context = context2d();
  context.fillStyle = '#000000';
  context.fillStyle = value;
  return context.fillStyle;
}
function mix(color: string, base: string, amount: number) {
  const channels = (value: string) => [1, 3, 5].map(at => parseInt(hex(value).slice(at, at + 2), 16));
  const [a, b] = [channels(color), channels(base)];
  return '#' + a.map((channel, index) => Math.round(channel * amount + b[index] * (1 - amount)).toString(16).padStart(2, '0')).join('');
}

function fit(graph: Core) {
  graph.fit(graph.elements().not('.dimmed'), Math.min(48, graph.width() * 0.07, graph.height() * 0.08));
  if (graph.zoom() > maxFitZoom) {
    graph.zoom({level: maxFitZoom, renderedPosition: {x: graph.width() / 2, y: graph.height() / 2}});
  }
}

/** Schema columns by role: classes that only send, classes that send and receive, classes that only receive. */
function schemaColumns(data: GraphData) {
  const sources = new Set<string>(), targets = new Set<string>();
  for (const {source, target} of data.edges) {
    if (source === target) continue;
    sources.add(source);
    targets.add(target);
  }
  const columns: string[][] = [[], [], []];
  for (const {id} of data.nodes) {
    const sends = sources.has(id), receives = targets.has(id);
    columns[sends === receives ? 1 : sends ? 0 : 2].push(id);
  }
  return columns;
}

function claimRanks(data: GraphData) {
  const ranks: string[][] = [[], [], [], []];
  const sorted = [...data.nodes].sort((a, b) => kindOrder.indexOf(a.kind) - kindOrder.indexOf(b.kind) || a.label.localeCompare(b.label));
  for (const node of sorted) ranks[claimRank[node.kind] ?? 2].push(node.id);
  return ranks;
}

/**
 * Places ranks in reading order (columns left to right for Schema, rows top to bottom for claims) and
 * orders each rank by the mean position of its neighbours in the ranks already placed, in two
 * barycentre sweeps, so most edges run forward without crossing.
 */
function layoutRanks(graph: Core, data: GraphData, ranks: string[][], boxes: Map<string, Box>, direction: 'columns' | 'rows') {
  const occupied = ranks.filter(rank => rank.length > 0);
  const along = (id: string) => direction === 'columns' ? boxes.get(id)!.height : boxes.get(id)!.width;
  const across = (id: string) => direction === 'columns' ? boxes.get(id)!.width : boxes.get(id)!.height;
  const [alongGap, acrossGap] = direction === 'columns' ? [rowGap, columnGap] : [columnGap / 4, columnGap * 0.7];
  const neighbors = new Map<string, string[]>();
  for (const {source, target} of data.edges) {
    if (source === target) continue;
    neighbors.set(source, [...neighbors.get(source) ?? [], target]);
    neighbors.set(target, [...neighbors.get(target) ?? [], source]);
  }
  const offset = new Map<string, number>();
  const stack = (rank: string[]) => {
    let start = -(rank.reduce((sum, id) => sum + along(id), 0) + alongGap * (rank.length - 1)) / 2;
    for (const id of rank) {
      offset.set(id, start + along(id) / 2);
      start += along(id) + alongGap;
    }
  };
  occupied.forEach(stack);
  const reorder = (index: number, from: number[]) => {
    const placed = new Set(from.flatMap(at => occupied[at]));
    const centre = (id: string) => {
      const known = (neighbors.get(id) ?? []).filter(other => placed.has(other)).map(other => offset.get(other)!);
      return known.length ? known.reduce((sum, value) => sum + value, 0) / known.length : offset.get(id)!;
    };
    const keyed = occupied[index].map((id, at) => ({id, at, key: centre(id)}));
    occupied[index] = keyed.sort((a, b) => a.key - b.key || a.at - b.at).map(entry => entry.id);
    stack(occupied[index]);
  };
  const range = (from: number, to: number) => Array.from({length: Math.max(0, to - from)}, (_, at) => from + at);
  for (let sweep = 0; sweep < 2; sweep++) {
    for (let index = 1; index < occupied.length; index++) reorder(index, range(0, index));
    for (let index = occupied.length - 2; index >= 0; index--) reorder(index, range(index + 1, occupied.length));
  }
  const positions: Record<string, Position> = {};
  const rankOf = new Map<string, number>();
  let line = 0;
  occupied.forEach((ids, index) => {
    const size = Math.max(...ids.map(across));
    if (index > 0) line += size / 2;
    for (const id of ids) {
      positions[id] = direction === 'columns' ? {x: line, y: offset.get(id)!} : {x: offset.get(id)!, y: line};
      rankOf.set(id, index);
    }
    line += size / 2 + acrossGap;
  });
  graph.layout({name: 'preset', positions, fit: false}).run();
  graph.edges().forEach(edge => {
    const source: string = edge.data('source'), target: string = edge.data('target');
    const [from, to] = [rankOf.get(source)!, rankOf.get(target)!].sort((a, b) => a - b);
    edge.removeData('bow').removeClass('arc');
    if (source === target || to - from === 1) return;
    if (from === to) return void edge.data('bow', 54).addClass('arc');
    const [a, b] = [positions[source], positions[target]];
    const length = Math.hypot(b.x - a.x, b.y - a.y);
    const [nx, ny] = [-(b.y - a.y) / length, (b.x - a.x) / length];
    const middle = {x: (a.x + b.x) / 2, y: (a.y + b.y) / 2};
    const clearance = occupied.slice(from + 1, to).flat().map(id => {
      const side = (positions[id].x - middle.x) * nx + (positions[id].y - middle.y) * ny;
      return {side, need: Math.abs(nx) * boxes.get(id)!.width / 2 + Math.abs(ny) * boxes.get(id)!.height / 2 + 20 - Math.abs(side)};
    }).filter(entry => entry.need > 0).sort((x, y) => y.need - x.need)[0];
    if (clearance && clearance.need <= maxDetour) edge.data('bow', (clearance.side > 0 ? -2 : 2) * clearance.need).addClass('arc');
  });
}

export function GraphCanvas({ data, selected, focused, mode, onSelectEdge, onSelectNode, t }: {
  data: GraphData; selected?: string; focused?: string; mode?: 'schema';
  onSelectEdge: (id: string) => void; onSelectNode: (id: string) => void; t: Translate;
}) {
  const { active } = useAppContext();
  const element = useRef<HTMLDivElement>(null);
  const glyphs = useRef<HTMLDivElement>(null);
  const graph = useRef<Core | null>(null);
  const metrics = tagMetrics[mode === 'schema' ? 'schema' : 'claims'];

  useEffect(() => {
    if (!active || !element.current) return;
    const container = element.current;
    const cy = cytoscape({
      container, minZoom: 0.12, maxZoom: 3, boxSelectionEnabled: false,
      autounselectify: true, layout: {name: 'preset'},
    });
    const themeSheet = () => {
      const style = getComputedStyle(container);
      const color = (name: string) => hex(style.getPropertyValue(name).trim());
      const text = color('--pero-text'), muted = color('--pero-text-muted'), surface = color('--pero-surface');
      const page = color('--pero-bg'), accent = color('--pero-accent-text'), warning = color('--pero-warning');
      const dark = parseInt(surface.slice(1, 3), 16) < 96;
      const line = mix(muted, page, dark ? 0.6 : 0.5);
      const glyph = (kind: string, tint: string) => {
        const svg = glyphs.current?.querySelector(`[data-glyph="${kind}"] svg`)?.cloneNode(true) as SVGElement | undefined;
        if (!svg) return 'none';
        svg.setAttribute('color', tint);
        svg.setAttribute('width', String(metrics.glyph));
        svg.setAttribute('height', String(metrics.glyph));
        return 'data:image/svg+xml;utf8,' + encodeURIComponent(new XMLSerializer().serializeToString(svg));
      };
      const images = kindOrder.map(kind => glyph(kind, mix(color('--ontology-' + kind), text, dark ? 0.75 : 0.85)));
      const sheet = [
        {selector: 'node', style: {
          shape: 'round-rectangle', width: 'data(width)', height: 'data(height)', 'corner-radius': metrics.radius,
          label: 'data(label)', 'text-valign': 'center', 'text-halign': 'center', 'text-margin-x': (metrics.glyph + metrics.gap) / 2,
          'text-wrap': 'wrap', 'text-max-width': metrics.maxText + 1 + 'px', 'line-height': metrics.line / metrics.font,
          'font-family': style.fontFamily, 'font-size': metrics.font, 'font-weight': 600, color: text, 'min-zoomed-font-size': 7,
          'background-color': surface, 'border-width': 1.5, 'border-color': muted,
          'background-fit': 'none', 'background-clip': 'none', 'background-width': metrics.glyph, 'background-height': metrics.glyph,
          'background-position-x': metrics.padX, 'background-position-y': '50%',
          'outline-width': 0, 'outline-offset': 3, 'outline-color': accent,
        }},
        ...kindOrder.map((kind, index) => {
          const hue = color('--ontology-' + kind);
          return {selector: "node[kind='" + kind + "']", style: {
            'background-color': mix(hue, surface, dark ? 0.24 : 0.12), 'border-color': hue, 'background-image': images[index],
          }};
        }),
        ...(mode === 'schema' ? [] : [
          {selector: "node[identity='candidate']", style: {'border-style': 'dashed', 'border-dash-pattern': [5, 3], 'border-color': warning, 'border-width': 2}},
          {selector: "node[identity='unaligned']", style: {'border-style': 'dashed', 'border-dash-pattern': [1.5, 2.5]}},
        ]),
        {selector: 'edge', style: {
          width: 1.25, 'curve-style': 'bezier', 'line-color': line, 'target-arrow-shape': 'triangle', 'target-arrow-color': line,
          'arrow-scale': 0.8, 'source-distance-from-node': 2, 'target-distance-from-node': 2,
          'font-family': style.fontFamily, 'font-size': 11, 'font-weight': 500, color: muted, 'min-zoomed-font-size': 8,
          'text-background-color': page, 'text-background-opacity': 1, 'text-background-padding': '3px', 'text-background-shape': 'roundrectangle',
          'loop-direction': '-30deg', 'loop-sweep': '-50deg', 'control-point-step-size': 28,
        }},
        {selector: 'edge.arc', style: {'curve-style': 'unbundled-bezier', 'control-point-distances': 'data(bow)', 'control-point-weights': 0.5}},
        {selector: 'edge[rejected]', style: {'line-style': 'dashed', 'line-dash-pattern': [5, 4]}},
        {selector: 'edge[labelVisible], edge.hover, edge.neighbor, edge.current', style: {label: 'data(label)'}},
        {selector: 'edge.hover', style: {'line-color': muted, 'target-arrow-color': muted, color: text}},
        {selector: 'node.hover', style: {'outline-width': 2, 'outline-color': line}},
        {selector: 'node.faded', style: {opacity: 0.62}},
        {selector: 'edge.faded', style: {opacity: 0.45}},
        {selector: '.dimmed', style: {opacity: 0.14}},
        {selector: 'edge.faded, edge.dimmed', style: {label: ''}},
        {selector: 'edge.current', style: {width: 2.5, 'line-color': accent, 'target-arrow-color': accent, color: accent, 'font-weight': 650, 'z-index': 10}},
        {selector: 'node.current', style: {'outline-width': 2, 'outline-color': accent}},
        {selector: 'node.focused', style: {'outline-width': 3, 'outline-color': accent, 'z-index': 10}},
      ] as cytoscape.StylesheetJson;
      return {sheet, images};
    };
    cy.style(themeSheet().sheet);
    /** A glyph swapped in while its SVG is still decoding can stay blank, so a theme change decodes first. */
    const applyTheme = () => {
      const {sheet, images} = themeSheet();
      void Promise.allSettled(images.map(src => Object.assign(new Image(), {src}).decode()))
        .then(() => { if (!cy.destroyed()) cy.style(sheet); });
    };
    window.addEventListener('pero:app:context-changed', applyTheme);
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
    return () => {
      window.removeEventListener('pero:app:context-changed', applyTheme);
      size.disconnect();
      cy.destroy();
      graph.current = null;
    };
  }, [active, mode]);

  useEffect(() => {
    const cy = graph.current;
    if (!cy || !element.current) return;
    const family = getComputedStyle(element.current).fontFamily;
    const boxes = new Map(data.nodes.map(node => [node.id, tagBox(node.label, family, metrics)]));
    const showEdgeLabels = mode === 'schema'
      ? new Set(data.edges.map(edge => edge.predicate)).size > 1 && data.edges.length <= 12
      : data.edges.length <= 8;
    const elements: ElementDefinition[] = [
      ...data.nodes.map(node => ({data: {...node, ...boxes.get(node.id)}})),
      ...data.edges.map(({id, source, target, predicate, evidenceCount, rejected}) => ({data: {
        id, source, target, label: evidenceCount && evidenceCount > 1 ? t('graphEdgeLabel', {predicate: t(predicate), count: evidenceCount}) : t(predicate),
        ...(rejected ? {rejected: true} : {}), ...(showEdgeLabels ? {labelVisible: true} : {}),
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
          item.removeData('rejected labelVisible');
          item.data(data);
        }
      }
    });
    if (topologyChanged) {
      if (mode === 'schema') layoutRanks(cy, data, schemaColumns(data), boxes, 'columns');
      else layoutRanks(cy, data, claimRanks(data), boxes, 'rows');
      fit(cy);
    }
  }, [active, data, mode, t]);

  useEffect(() => {
    const cy = graph.current;
    if (!cy) return;
    const edge = cy.getElementById(selected ?? ''), node = cy.getElementById(focused ?? '');
    cy.elements().removeClass('current focused neighbor dimmed faded');
    if (node.isNode()) {
      const neighborhood = node.closedNeighborhood();
      cy.elements().difference(neighborhood).addClass('dimmed');
      node.connectedEdges().addClass('neighbor');
      node.addClass('focused');
    }
    edge.addClass('current');
    if (edge.isEdge()) {
      edge.connectedNodes().addClass('current');
      if (!node.isNode()) cy.elements().difference(edge.union(edge.connectedNodes())).addClass('faded');
    }
    const tap = (event: cytoscape.EventObject) => {
      const item = event.target;
      if (item.isEdge()) onSelectEdge(item.id());
      else onSelectNode(item.id());
    };
    cy.on('tap', 'node, edge', tap);
    return () => { cy.off('tap', 'node, edge', tap); };
  }, [active, data, focused, mode, onSelectEdge, onSelectNode, selected]);

  const zoom = (factor: number) => {
    const cy = graph.current;
    if (!cy) return;
    cy.zoom({level: cy.zoom() * factor, renderedPosition: {x: cy.width() / 2, y: cy.height() / 2}});
  };
  const kinds = kindOrder.filter(kind => data.nodes.some(node => node.kind === kind));

  return <section className="ontology-graph" aria-label={t(mode === 'schema' ? 'schemaCanvas' : 'canvas')}>
    <div ref={element} className="ontology-canvas" data-graph aria-hidden="true"/>
    <div ref={glyphs} hidden>{kindOrder.map(kind => <span key={kind} data-glyph={kind}><Icon name={conceptIcons[kind]} size={metrics.glyph}/></span>)}</div>
    {mode !== 'schema' && <div className="ontology-legend" role="group" aria-label={t('legend')}>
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
    <div className="ontology-view-controls">
      <IconButton label={t('zoomIn')} onClick={() => zoom(1.2)}><Icon name="plus"/></IconButton>
      <IconButton label={t('zoomOut')} onClick={() => zoom(1 / 1.2)}><Icon name="minus"/></IconButton>
      <IconButton label={t('fit')} onClick={() => { if (graph.current) fit(graph.current); }}><Icon name="maximize"/></IconButton>
    </div>
  </section>;
}
