import React, { useEffect, useRef } from 'react';
import cytoscape, { type Core, type ElementDefinition } from 'cytoscape';
import { useAppContext } from '@pero/app-sdk';
import { Icon, IconButton } from '@pero/app-sdk/ui';
import type { Assertion, Translate } from './ontology';

const nodeKey = (kind: string, label: string) => JSON.stringify([kind, label]);
const fitPadding = 54;
const maxFitZoom = 1.32;

function fit(graph: Core) {
  graph.fit(undefined, fitPadding);
  if (graph.zoom() > maxFitZoom) {
    graph.zoom({level: maxFitZoom, renderedPosition: {x: graph.width() / 2, y: graph.height() / 2}});
  }
}

export function GraphCanvas({ rows, selected, onSelect, t }: {
  rows: Assertion[]; selected?: string; onSelect: (id: string) => void; t: Translate;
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
          selector: "node[kind='" + kind + "']", style: {'background-color': color('--ontology-' + kind)},
        })),
        {selector: 'edge', style: {
          width: 1.1, opacity: 0.64, 'line-color': muted, 'curve-style': 'bezier',
          'target-arrow-shape': 'triangle', 'target-arrow-color': muted, 'arrow-scale': 0.8,
          color: text, 'font-size': 10, 'text-background-color': surface, 'text-background-opacity': 0.96,
          'text-background-padding': '3px', 'text-background-shape': 'roundrectangle', 'min-zoomed-font-size': 7,
        }},
        {selector: 'edge[rejected]', style: {'line-style': 'dashed'}},
        {selector: 'edge[labelVisible], edge.current', style: {label: 'data(label)'}},
        {selector: 'edge.current', style: {opacity: 1, width: 2.2, 'line-color': accent, 'target-arrow-color': accent}},
        {selector: 'node.current', style: {'border-color': accent, 'border-width': 3}},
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
  }, [active]);

  useEffect(() => {
    const cy = graph.current;
    if (!cy) return;

    const nodes = new Map<string, ElementDefinition>();
    const edges: ElementDefinition[] = rows.map(({ id, triple, decision }) => {
      const source = nodeKey(triple.subjectType, triple.subject), target = nodeKey(triple.objectType, triple.object);
      for (const [nodeId, kind, label] of [[source, triple.subjectType, triple.subject], [target, triple.objectType, triple.object]]) {
        nodes.set(nodeId, {data: {id: nodeId, label, kind}});
      }
      return {data: {id, source, target, label: t(triple.predicate),
        ...(decision === 'rejected' ? {rejected: true} : {}), ...(rows.length <= 8 ? {labelVisible: true} : {})}};
    });
    const elements = [...nodes.values(), ...edges];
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
      cy.layout({name: 'cose', animate: false, fit: false, nodeDimensionsIncludeLabels: true,
        idealEdgeLength: () => 106, nodeRepulsion: () => 6800, componentSpacing: 100,
      }).run();
      fit(cy);
    }
  }, [active, rows, t]);

  useEffect(() => {
    const cy = graph.current;
    if (!cy) return;
    const edge = cy.getElementById(selected ?? '');
    cy.elements('.current').removeClass('current');
    edge.addClass('current');
    if (edge.isEdge()) edge.connectedNodes().addClass('current');
    const tap = (event: cytoscape.EventObject) => {
      const item = event.target;
      const target = item.isEdge() ? item : item.connectedEdges().first();
      if (target.nonempty()) onSelect(target.id());
    };
    cy.on('tap', 'node, edge', tap);
    return () => { cy.off('tap', 'node, edge', tap); };
  }, [active, onSelect, rows, selected]);

  const zoom = (factor: number) => {
    const cy = graph.current;
    if (!cy) return;
    cy.zoom({level: cy.zoom() * factor, renderedPosition: {x: cy.width() / 2, y: cy.height() / 2}});
  };
  const kinds = [...new Set(rows.flatMap(({triple}) => [triple.subjectType, triple.objectType]))];

  return <section className="ontology-graph" aria-label={t('canvas')}>
    <div className="ontology-legend" aria-label={t('legend')}>
      {kinds.map(kind => <span className="ontology-type" key={kind}><span className="ontology-dot" data-kind={kind}/>{t(kind)}</span>)}
    </div>
    <div ref={element} className="ontology-canvas" data-graph aria-hidden="true"/>
    <div className="ontology-view-controls">
      <IconButton label={t('zoomIn')} onClick={() => zoom(1.2)}><Icon name="plus"/></IconButton>
      <IconButton label={t('zoomOut')} onClick={() => zoom(1 / 1.2)}><Icon name="minus"/></IconButton>
      <IconButton label={t('fit')} onClick={() => { if (graph.current) fit(graph.current); }}><Icon name="maximize"/></IconButton>
    </div>
  </section>;
}
