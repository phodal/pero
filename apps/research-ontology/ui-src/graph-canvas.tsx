import React, { useEffect, useRef } from 'react';
import cytoscape, { type Core, type ElementDefinition, type Position } from 'cytoscape';
import { useAppContext } from '@pero/app-sdk';
import { Icon, IconButton } from '@pero/app-sdk/ui';
import type { Translate } from './ontology';
import type { GraphData } from './relation-graph';

const maxFitZoom = 1.32;

function fit(graph: Core) {
  graph.fit(graph.elements().not('.dimmed'), Math.min(54, graph.width() * 0.08, graph.height() * 0.08));
  if (graph.zoom() > maxFitZoom) {
    graph.zoom({level: maxFitZoom, renderedPosition: {x: graph.width() / 2, y: graph.height() / 2}});
  }
}

function layoutSchema(graph: Core, data: GraphData) {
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
  const occupied = columns.filter(column => column.length > 0);
  if (occupied.length < 2) {
    graph.layout({name: 'grid', cols: 3, fit: false, avoidOverlapPadding: 58,
      boundingBox: {x1: 0, y1: 0, w: 630, h: 240}}).run();
    return;
  }
  const positions: Record<string, Position> = {};
  occupied.forEach((column, x) => column.forEach((id, y) => {
    positions[id] = {x: x * 250, y: (y - (column.length - 1) / 2) * 116};
  }));
  graph.layout({name: 'preset', positions, fit: false}).run();
}

export function GraphCanvas({ data, selected, focused, mode, onSelectEdge, onSelectNode, t }: {
  data: GraphData; selected?: string; focused?: string; mode?: 'schema';
  onSelectEdge: (id: string) => void; onSelectNode: (id: string) => void; t: Translate;
}) {
  const { active } = useAppContext();
  const element = useRef<HTMLDivElement>(null);
  const graph = useRef<Core | null>(null);

  useEffect(() => {
    if (!active || !element.current) return;
    const container = element.current;
    const cy = cytoscape({
      container, minZoom: 0.12, maxZoom: 3, boxSelectionEnabled: false,
      autounselectify: true, layout: {name: 'preset'},
    });
    const applyTheme = () => {
      const style = getComputedStyle(container);
      const color = (name: string) => style.getPropertyValue(name).trim();
      const text = color('--pero-text');
      const surface = color('--pero-surface');
      const accent = color('--pero-accent-text');
      const muted = color('--pero-text-muted');
      cy.style([
        {selector: 'node', style: {
          width: 29, height: 29, label: 'data(label)', 'background-color': muted,
          'border-width': 2, 'border-color': surface, color: text, 'font-size': 11, 'font-weight': 600,
          'text-valign': 'bottom', 'text-margin-y': 5, 'text-wrap': 'wrap', 'text-max-width': '115px',
          'text-background-color': surface, 'text-background-opacity': 0.93, 'text-background-padding': '3px',
          'text-background-shape': 'roundrectangle', 'min-zoomed-font-size': 7,
        }},
        ...['study', 'method', 'research_domain', 'dataset', 'metric', 'result'].map(kind => ({
          selector: "node[kind='" + kind + "']", style: mode === 'schema'
            ? {'border-color': color('--ontology-' + kind)} : {'background-color': color('--ontology-' + kind)},
        })),
        ...(mode === 'schema' ? [{selector: 'node', style: {
          shape: 'round-rectangle', width: 134, height: 38, 'background-color': surface,
          'text-valign': 'center', 'text-margin-y': 0, 'text-background-opacity': 0, 'font-size': 13,
          'text-max-width': '124px',
        }} as cytoscape.StylesheetJsonBlock] : []),
        ...(mode === 'schema' ? [] : [
          {selector: "node[identity='verified']", style: {'border-color': text, 'border-width': 2.5}},
          {selector: "node[identity='candidate']", style: {'border-style': 'dashed', 'border-color': color('--pero-warning'), 'border-width': 2.5}},
        ] as cytoscape.StylesheetJsonBlock[]),
        {selector: 'edge', style: {
          width: 1.1, opacity: 0.64, 'line-color': muted, 'curve-style': 'bezier',
          'target-arrow-shape': 'triangle', 'target-arrow-color': muted, 'arrow-scale': 0.8,
          color: text, 'font-size': 12, 'text-background-color': surface, 'text-background-opacity': 0.96,
          'text-background-padding': '3px', 'text-background-shape': 'roundrectangle', 'min-zoomed-font-size': 7,
        }},
        {selector: 'edge[rejected]', style: {'line-style': 'dashed'}},
        {selector: 'edge[labelVisible], edge.neighbor, edge.current', style: {label: 'data(label)'}},
        {selector: '.dimmed', style: {opacity: 0.14}},
        {selector: 'edge.dimmed', style: {label: ''}},
        {selector: 'edge.current', style: {opacity: 1, width: 2.2, 'line-color': accent, 'target-arrow-color': accent}},
        {selector: 'node.current', style: {'border-color': accent, 'border-width': 3}},
        {selector: 'node.focused', style: {'border-color': accent, 'border-width': 4, 'z-index': 4}},
      ]);
    };
    applyTheme();
    window.addEventListener('pero:app:context-changed', applyTheme);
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
    if (!cy) return;

    const showEdgeLabels = mode === 'schema'
      ? new Set(data.edges.map(edge => edge.predicate)).size > 1 && data.edges.length <= 12
      : data.edges.length <= 8;
    const elements: ElementDefinition[] = [
      ...data.nodes.map(node => ({data: {...node}})),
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
      if (mode === 'schema') {
        layoutSchema(cy, data);
      } else {
        cy.layout({name: 'cose', animate: false, fit: false, nodeDimensionsIncludeLabels: true,
          idealEdgeLength: () => 100, nodeRepulsion: () => 6200, componentSpacing: 80}).run();
      }
      fit(cy);
    }
  }, [active, data, mode, t]);

  useEffect(() => {
    const cy = graph.current;
    if (!cy) return;
    const edge = cy.getElementById(selected ?? ''), node = cy.getElementById(focused ?? '');
    cy.elements().removeClass('current focused neighbor dimmed');
    if (node.isNode()) {
      const neighborhood = node.closedNeighborhood();
      cy.elements().difference(neighborhood).addClass('dimmed');
      node.connectedEdges().addClass('neighbor');
      node.addClass('focused');
    }
    edge.addClass('current');
    if (edge.isEdge()) edge.connectedNodes().addClass('current');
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
  const kinds = [...new Set(data.nodes.map(node => node.kind))];

  return <section className="ontology-graph" aria-label={t(mode === 'schema' ? 'schemaCanvas' : 'canvas')}>
    {mode !== 'schema' && <div className="ontology-legend" role="group" aria-label={t('legend')}>
      <ul aria-label={t('type')}>{kinds.map(kind => <li className="ontology-type" key={kind}><span className="ontology-dot" data-kind={kind}/>{t(kind)}</li>)}</ul>
      <ul aria-label={t('legendNodes')}>
        {(['verified', 'candidate', 'unaligned'] as const).map(identity =>
          <li key={identity}><span className="ontology-legend-node" data-identity={identity}/>{t(identity)}</li>)}
      </ul>
      <ul aria-label={t('legendEdges')}>
        <li><span className="ontology-legend-edge"/>{t('legendReviewed')}</li>
        <li><span className="ontology-legend-edge" data-rejected/>{t('rejected')}</li>
      </ul>
    </div>}
    <div ref={element} className="ontology-canvas" data-graph aria-hidden="true"/>
    <div className="ontology-view-controls">
      <IconButton label={t('zoomIn')} onClick={() => zoom(1.2)}><Icon name="plus"/></IconButton>
      <IconButton label={t('zoomOut')} onClick={() => zoom(1 / 1.2)}><Icon name="minus"/></IconButton>
      <IconButton label={t('fit')} onClick={() => { if (graph.current) fit(graph.current); }}><Icon name="maximize"/></IconButton>
    </div>
  </section>;
}
