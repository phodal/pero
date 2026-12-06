import type { BoundingBox12, Core, EventObject, SingularElementArgument } from 'cytoscape';
import {
  idleDelay, initialOptics, lean, loupeSettled, rulerTicks, settled, step, stepLoupe, type Box, type Frame, type Loupe, type Vec,
} from './optics';

/*
 * The graph's glass. WebGL2 refracts the graph cytoscape drew beneath two sheets: the zoom controls, with a slight
 * dispersion at the bevel, and the focus loupe, which follows the focused node and magnifies the graph around it.
 * Canvas 2D lays the zoom dial on the controls; the buttons stay SDK controls above both. The loupe's ring and readings
 * are DOM, so without WebGL2, or once a context is lost, the controls keep their CSS glass and the loupe still reads.
 * The frame loop and its gates run either way: they also move the loupe and carry the graph's identity motion.
 */
const vertexSource = `#version 300 es
in vec2 position;
out vec2 uv;
void main() { uv = vec2(position.x * 0.5 + 0.5, 0.5 - position.y * 0.5); gl_Position = vec4(position, 0.0, 1.0); }`;

const fragmentSource = `#version 300 es
precision highp float;
uniform sampler2D scene;
uniform vec2 size, shape, hole;
uniform float margin, radius, holeRadius, veil, glint, shade, magnify;
uniform vec2 light;
uniform vec3 veilColor;
in vec2 uv;
out vec4 color;
float box(vec2 p, vec2 extent, float corner) {
  vec2 q = abs(p) - extent * 0.5 + corner;
  return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - corner;
}
float sheet(vec2 p) { return box(p, shape, radius); }
float well(vec2 p) { return box(p, hole, holeRadius); }
vec3 seen(vec2 p) { return texture(scene, (p + margin) / (size + 2.0 * margin)).rgb; }
void main() {
  vec2 p = uv * size, c = p - size * 0.5;
  float d = sheet(c), coverage = clamp(0.5 - d, 0.0, 1.0);
  /*
   * A sheet with a hole is a ring around the focused tag: the tag shows through untouched, and the ring magnifies
   * outward from the hole's edge, so nothing of the tag is copied into the glass. A sheet without one magnifies from its centre.
   */
  vec2 grow = c * magnify;
  if (hole.x > 0.0) {
    float inside = well(c);
    coverage *= clamp(inside + 0.5, 0.0, 1.0);
    vec2 outward = vec2(well(c + vec2(0.5, 0.0)) - well(c - vec2(0.5, 0.0)), well(c + vec2(0.0, 0.5)) - well(c - vec2(0.0, 0.5)));
    grow = (length(outward) > 1e-4 ? normalize(outward) : vec2(0.0)) * max(inside, 0.0) * magnify;
  }
  if (coverage <= 0.0) { color = vec4(0.0); return; }
  vec2 n = vec2(sheet(c + vec2(0.5, 0.0)) - sheet(c - vec2(0.5, 0.0)), sheet(c + vec2(0.0, 0.5)) - sheet(c - vec2(0.0, 0.5)));
  n = length(n) > 1e-4 ? normalize(n) : vec2(0.0);
  float rim = clamp(1.0 + d / 10.0, 0.0, 1.0), bend = rim * rim * rim;
  /* The bevel pulls in what lies just past the edge, the body magnifies, and the whole sheet leans with the light. */
  vec2 shift = n * bend * 10.0 - grow + light * 2.5;
  float spread = 0.1 * bend + 0.012;
  vec3 through = vec3(seen(p + shift * (1.0 + spread)).r, seen(p + shift).g, seen(p + shift * (1.0 - spread)).b);
  vec2 toward = length(light) > 1e-4 ? normalize(light) : vec2(0.0, -1.0);
  float facing = dot(n, toward), lit = max(facing, 0.0);
  vec2 glow = c - light * shape * 0.35;
  float rimLight = pow(rim, 6.0) * lit + smoothstep(-2.0, -0.4, d) * (0.35 + 0.65 * lit);
  float sheen = 0.08 * exp(-dot(glow, glow) / (shape.x * shape.x * 0.5));
  vec3 body = mix(mix(through, veilColor, veil), vec3(1.0), clamp(glint * (rimLight + sheen), 0.0, 1.0));
  body *= 1.0 - shade * pow(rim, 4.0) * max(-facing, 0.0);
  color = vec4(body * coverage, coverage);
}`;

/** How far past a sheet's edge the scene is captured: the bevel and the lean sample up to this far out. */
const margin = 16;
const readingHeight = 18;
/** The loupe's smallest canvas. It grows to hold a larger pill and its bevel; the pill drawn in it is the loupe's current size. */
const loupeFrame = {width: 340, height: 140};
/** How far the loupe reaches past the focused tag's focus outline, in screen pixels, and how much its ring magnifies (about 1.3×). */
const loupePad = 14, loupeMagnify = 0.25;
/** A dialog counts as open only while it renders: an ARIA dialog kept in the DOM but hidden by CSS does not hold the loop. */
const dialogOpen = () => [...document.querySelectorAll('dialog[open], [role=dialog]')].some(node => node.checkVisibility({visibilityProperty: true}));

function compile(gl: WebGL2RenderingContext) {
  const program = gl.createProgram();
  for (const [type, source] of [[gl.VERTEX_SHADER, vertexSource], [gl.FRAGMENT_SHADER, fragmentSource]] as const) {
    const shader = gl.createShader(type)!;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
    gl.deleteShader(shader);
  }
  gl.bindAttribLocation(program, 0, 'position');
  gl.linkProgram(program);
  return gl.getProgramParameter(program, gl.LINK_STATUS) ? program : (gl.deleteProgram(program), null);
}

/** One sheet of glass in its own WebGL2 context, with the staging canvas its scene is captured into. */
type Sheet = {
  canvas: HTMLCanvasElement; gl: WebGL2RenderingContext; program: WebGLProgram; texture: WebGLTexture | null;
  buffer: WebGLBuffer | null; vertices: WebGLVertexArrayObject | null; uniform: Record<string, WebGLUniformLocation | null>;
  staging: HTMLCanvasElement; capture: CanvasRenderingContext2D; width: number; height: number;
};
type Material = { shape: readonly [number, number]; radius: number; veil: number; magnify: number; hole?: readonly [number, number]; holeRadius?: number };

function glassSheet(): Sheet | null {
  const canvas = document.createElement('canvas');
  const gl = canvas.getContext('webgl2', {antialias: false, depth: false, stencil: false});
  const program = gl && compile(gl);
  if (!gl || !program) { gl?.getExtension('WEBGL_lose_context')?.loseContext(); return null; }
  const texture = gl.createTexture(), buffer = gl.createBuffer(), vertices = gl.createVertexArray();
  gl.bindVertexArray(vertices);
  gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  gl.bindTexture(gl.TEXTURE_2D, texture);
  for (const [name, value] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) {
    gl.texParameteri(gl.TEXTURE_2D, name, value);
  }
  const uniform = Object.fromEntries(['size', 'shape', 'hole', 'margin', 'radius', 'holeRadius', 'veil', 'glint', 'shade', 'magnify', 'light', 'veilColor']
    .map(name => [name, gl.getUniformLocation(program, name)]));
  const staging = document.createElement('canvas');
  return {canvas, gl, program, texture, buffer, vertices, uniform, staging, capture: staging.getContext('2d')!, width: 0, height: 0};
}

function sizeSheet(sheet: Sheet, width: number, height: number, ratio: number) {
  sheet.width = width;
  sheet.height = height;
  sheet.canvas.width = Math.round(width * ratio);
  sheet.canvas.height = Math.round(height * ratio);
  sheet.staging.width = Math.round((width + 2 * margin) * ratio);
  sheet.staging.height = Math.round((height + 2 * margin) * ratio);
}

function releaseSheet(sheet: Sheet) {
  sheet.canvas.remove();
  const gl = sheet.gl;
  if (gl.isContextLost()) return;
  gl.deleteTexture(sheet.texture);
  gl.deleteBuffer(sheet.buffer);
  gl.deleteVertexArray(sheet.vertices);
  gl.deleteProgram(sheet.program);
  gl.getExtension('WEBGL_lose_context')?.loseContext();
}

/** `moving` wants the next frame; `waiting` would move but a gate holds it back; `still` has nothing to do. */
export type Motion = 'moving' | 'waiting' | 'still';

export type LensParts = {
  cy: Core; section: HTMLElement; controls: HTMLElement; host: HTMLElement; dial: HTMLElement;
  /** The focus loupe and the host for its glass; absent where the graph has no focus to read. */
  loupe?: { element: HTMLElement; host: HTMLElement };
  reading: (percent: number) => string;
  /**
   * Other graph motion that runs on these frames under these gates. The style it sets may only repaint elements
   * within their own bounds (an identity ring's dashes or colour), never resize or move one.
   */
  onFrame?: (frame: Frame) => Motion;
};

/**
 * Mounts the glass into `host` (and the loupe's into its host); where WebGL2 is unavailable only the loupe's DOM moves.
 * `redraw` repaints the dial and its accessible name, for when `reading` changes language with the zoom unchanged;
 * `focus` names the node the loupe follows ('' for none); `wake` asks for frames after another motion has started.
 */
export function mountLens({cy, section, controls, host, dial, loupe, reading, onFrame}: LensParts) {
  const container = cy.container()!;
  const dialRange = {min: Math.log2(cy.minZoom()), max: Math.log2(cy.maxZoom())};
  const marks = document.createElement('canvas'), paint = marks.getContext('2d')!;
  const probe = document.createElement('canvas').getContext('2d', {willReadFrequently: true})!;
  const zoomSheet = glassSheet(), loupeSheet = loupe ? glassSheet() : null;
  let glass = zoomSheet && (!loupe || loupeSheet) ? {zoom: zoomSheet, loupe: loupeSheet} : null;
  if (glass) {
    host.append(glass.zoom.canvas, marks);
    if (glass.loupe) loupe!.host.append(glass.loupe.canvas);
    for (const sheet of [glass.zoom, glass.loupe]) sheet?.canvas.addEventListener('webglcontextlost', shatter);
    controls.dataset.optics = 'glass';
  } else for (const sheet of [zoomSheet, loupeSheet]) if (sheet) releaseSheet(sheet);

  const rgb = (value: string) => {
    probe.clearRect(0, 0, 1, 1);
    probe.fillStyle = value;
    probe.fillRect(0, 0, 1, 1);
    const [r, g, b] = probe.getImageData(0, 0, 1, 1).data;
    return [r / 255, g / 255, b / 255] as const;
  };
  const readTheme = () => {
    const style = getComputedStyle(controls), value = (name: string) => style.getPropertyValue(name).trim();
    return {
      stage: value('--ontology-stage-muted'), veilColor: rgb(value('--ontology-stage')), radius: parseFloat(style.borderTopLeftRadius) || 0,
      veil: parseFloat(value('--ontology-lens-veil')), glint: parseFloat(value('--ontology-lens-glint')), shade: parseFloat(value('--ontology-lens-shade')),
      loupeVeil: parseFloat(value('--ontology-loupe-veil')), ink: value('--ontology-ink'), muted: value('--ontology-ink-muted'),
      halo: value('--ontology-halo'), mono: value('--ontology-mono'),
    };
  };
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
  let theme = readTheme();
  let optics = initialOptics(Math.log2(cy.zoom()));
  let focus = '', shown: Loupe | null = null;
  let pointer: Vec | null = null, lastInteraction = performance.now() / 1000, last = 0;
  let frameId = 0, idleTimer = 0, visible = true, shownName = '', released = false, wasMoving = false, framing = false;
  let width = 0, height = 0, ratio = 1;
  /* Which sheet's captured scene no longer matches the graph beneath it. */
  const stale = {zoom: true, loupe: true};
  /*
   * The viewport cytoscape last drew. Through an animation it steps the viewport on frames it does not draw, so the
   * loupe rings the tag where the stage shows it, not where the next draw will put it.
   */
  let drawn = {zoom: cy.zoom(), pan: {...cy.pan()}};
  const loupeLimit: number = glass?.loupe ? glass.loupe.gl.getParameter(glass.loupe.gl.MAX_TEXTURE_SIZE) : 0;
  /** Sizes the loupe's glass, and the host it sits in, to a frame of `frameWidth` by `frameHeight`; its scene is then captured again. */
  const sizeLoupe = (sheet: Sheet, frameWidth: number, frameHeight: number) => {
    sizeSheet(sheet, frameWidth, frameHeight, ratio);
    loupe!.element.style.setProperty('--loupe-frame-width', frameWidth + 'px');
    loupe!.element.style.setProperty('--loupe-frame-height', frameHeight + 'px');
    stale.loupe = true;
  };

  const resize = () => {
    width = controls.clientWidth;
    height = controls.clientHeight;
    ratio = devicePixelRatio || 1;
    marks.width = Math.round(width * ratio);
    marks.height = Math.round(height * ratio);
    if (glass) sizeSheet(glass.zoom, width, height, ratio);
    if (glass?.loupe) sizeLoupe(glass.loupe, glass.loupe.width || loupeFrame.width, glass.loupe.height || loupeFrame.height);
    stale.zoom = stale.loupe = true;
  };

  /**
   * Copies the graph under `area`, and a margin around it, from cytoscape's layer canvases in their stacking order.
   * The upload throws if a layer was tainted (a cross-origin image in the graph), and reports a GL error without
   * throwing if the browser refuses it (out of memory); either way the glass gives way to the CSS glass for good,
   * and reports false so the frame draws nothing more.
   */
  const captureScene = (sheet: Sheet, area: DOMRect) => {
    const stage = container.getBoundingClientRect(), {capture, staging, gl} = sheet;
    capture.fillStyle = theme.stage;
    capture.fillRect(0, 0, staging.width, staging.height);
    const layers = [...container.querySelectorAll('canvas')].sort((a, b) => Number(a.style.zIndex) - Number(b.style.zIndex));
    for (const layer of layers) {
      if (!layer.width || !layer.height) continue;
      const scale = layer.width / (stage.width || 1);
      capture.drawImage(layer, (area.left - stage.left - margin) * scale, (area.top - stage.top - margin) * scale,
        (sheet.width + 2 * margin) * scale, (sheet.height + 2 * margin) * scale, 0, 0, staging.width, staging.height);
    }
    gl.bindTexture(gl.TEXTURE_2D, sheet.texture);
    try {
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, staging);
      if (gl.getError() === gl.NO_ERROR) return true;
    } catch {}
    shatter();
    return false;
  };

  const render = (sheet: Sheet, material: Material) => {
    const {gl, uniform} = sheet;
    gl.viewport(0, 0, sheet.canvas.width, sheet.canvas.height);
    gl.useProgram(sheet.program);
    gl.bindVertexArray(sheet.vertices);
    gl.bindTexture(gl.TEXTURE_2D, sheet.texture);
    gl.uniform2f(uniform.size, sheet.width, sheet.height);
    gl.uniform2f(uniform.shape, material.shape[0], material.shape[1]);
    gl.uniform2f(uniform.hole, material.hole?.[0] ?? 0, material.hole?.[1] ?? 0);
    gl.uniform1f(uniform.margin, margin);
    gl.uniform1f(uniform.radius, material.radius);
    gl.uniform1f(uniform.holeRadius, material.holeRadius ?? 0);
    gl.uniform1f(uniform.veil, material.veil);
    gl.uniform1f(uniform.glint, theme.glint);
    gl.uniform1f(uniform.shade, theme.shade);
    gl.uniform1f(uniform.magnify, material.magnify);
    gl.uniform2f(uniform.light, optics.light.x, optics.light.y);
    gl.uniform3f(uniform.veilColor, ...theme.veilColor);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  };

  const drawMarks = () => {
    paint.setTransform(ratio, 0, 0, ratio, 0, 0);
    paint.clearRect(0, 0, width, height);
    const center = width / 2, top = dial.offsetTop, span = (dial.offsetHeight - readingHeight) / 2, middle = top + span;
    for (const tick of rulerTicks(optics.dial.value, dialRange)) {
      const length = tick.major ? 12 : 6;
      paint.globalAlpha = tick.alpha * (tick.major ? 1 : 0.5);
      paint.fillStyle = tick.major ? theme.ink : theme.muted;
      paint.fillRect(center - length / 2, middle - tick.offset * (span - 3) - 0.5, length, 1);
    }
    /* The current value is marked in ink: the ice-to-cobalt accent is kept for the one focused node. */
    paint.globalAlpha = 1;
    paint.fillStyle = theme.ink;
    paint.beginPath();
    paint.roundRect(center - 11, middle - 1, 22, 2, 1);
    paint.fill();
    /* A mono reading right-aligned in a fixed four-figure field, so the digits hold still as the value changes; a halo keeps it legible over the moving glass. */
    const percent = Math.round(cy.zoom() * 100);
    paint.font = `500 10.5px ${theme.mono}`;
    paint.textBaseline = 'middle';
    paint.textAlign = 'right';
    const figure = paint.measureText('0').width, x = center + 2 * figure, y = top + dial.offsetHeight - readingHeight / 2;
    paint.lineJoin = 'round';
    paint.lineWidth = 3;
    paint.strokeStyle = theme.halo;
    paint.strokeText(percent + '%', x, y);
    paint.fillStyle = theme.ink;
    paint.fillText(percent + '%', x, y);
    const name = reading(percent);
    if (name !== shownName) dial.setAttribute('aria-label', shownName = name);
  };

  /* The focused tag's focus outline reach and corner, in graph units, kept while the loupe leaves a tag that is gone. */
  let reach = 0, corner = 0;
  const aim = (): Box | null => {
    if (!loupe || !focus) return null;
    const node = cy.getElementById(focus);
    if (!node.isNode()) return null;
    const {x, y} = node.position();
    reach = (parseFloat(node.style('outline-width')) || 0) + (parseFloat(node.style('outline-offset')) || 0) + 0.5;
    corner = parseFloat(node.style('corner-radius')) || 0;
    return {x, y, width: node.outerWidth(), height: node.outerHeight()};
  };
  /**
   * The readings hang beside the loupe, level with its centre but kept within the stage's top and bottom, on whichever
   * side keeps them clear of the stage edge and of every tag still in view; with neither side clear, the side that
   * covers fewer tags. A ring wider than the stage leaves neither side inside, so the readings slide inward over it,
   * by `nudge`. `shift` is how far they sit below the loupe's centre. The tags are measured again only after
   * the graph has changed (see `graphChanged`) or the focus has moved.
   */
  let clearOf: BoundingBox12[] | null = null;
  const placeRuler = (x: number, y: number, half: number) => {
    const ruler = loupe!.element.querySelector<HTMLElement>('.ontology-loupe-ruler');
    if (!ruler) return {side: 'end', shift: 0, nudge: 0};
    const gap = 6, w = ruler.offsetWidth, h = ruler.offsetHeight;
    const top = Math.max(gap, Math.min(y - h / 2, container.clientHeight - gap - h)), bottom = top + h;
    const tags = clearOf ??= cy.nodes().not('.dimmed').filter(node => node.id() !== focus)
      .map(node => node.renderedBoundingBox({includeLabels: false, includeOverlays: false}));
    const cost = (left: number) => (left < 0 || left + w > container.clientWidth ? 100 : 0)
      + tags.filter(box => box.x1 < left + w && box.x2 > left && box.y1 < bottom && box.y2 > top).length;
    const start = x - half - gap - w, end = x + half + gap, side = cost(start) < cost(end) ? 'start' : 'end';
    const left = side === 'start' ? start : end;
    return {side, shift: top + h / 2 - y, nudge: Math.max(gap, Math.min(left, container.clientWidth - gap - w)) - left};
  };
  /** Places the loupe over its node at the current pan and zoom; returns the pill drawn on screen, or null while there is none. */
  const placeLoupe = () => {
    if (!loupe) return null;
    const element = loupe.element;
    if (!shown) { delete element.dataset.shown; return null; }
    const {zoom, pan} = drawn, presence = Math.min(Math.max(shown.presence.value, 0), 1);
    const scale = 0.85 + 0.15 * shown.presence.value, x = shown.x * zoom + pan.x, y = shown.y * zoom + pan.y;
    /* The pill is the tag's focus outline grown by the pad on every side, corners included, so the ring never crosses the tag. */
    const hole = (size: number) => Math.max(0, (size + 2 * reach) * zoom * scale), pad = loupePad * scale;
    const holeWidth = hole(shown.width.value), holeHeight = hole(shown.height.value);
    const holeRadius = Math.min((corner + reach) * zoom * scale, holeHeight / 2);
    const pillWidth = holeWidth + 2 * pad, pillHeight = holeHeight + 2 * pad, radius = holeRadius + pad;
    const ruler = placeRuler(x, y, pillWidth / 2);
    element.dataset.shown = '';
    element.dataset.side = ruler.side;
    element.style.transform = `translate(${x}px, ${y}px)`;
    element.style.setProperty('--loupe-ruler-shift', ruler.shift + 'px');
    element.style.setProperty('--loupe-ruler-nudge', ruler.nudge + 'px');
    element.style.setProperty('--loupe-width', pillWidth + 'px');
    element.style.setProperty('--loupe-height', pillHeight + 'px');
    element.style.setProperty('--loupe-radius', radius + 'px');
    element.style.setProperty('--loupe-presence', String(presence));
    return {width: pillWidth, height: pillHeight, radius, presence, hole: [holeWidth, holeHeight] as const, holeRadius};
  };
  /**
   * Gives the loupe's glass a canvas that holds the pill and its bevel, grown or shrunk in 32 px steps from the
   * smallest frame. Returns false for a pill too large for the GPU to take as one texture: the ring then shows without glass.
   */
  const frameLoupe = (sheet: Sheet, pill: { width: number; height: number }) => {
    const step = (length: number, least: number) => Math.max(least, Math.ceil((length + 8) / 32) * 32);
    const frameWidth = step(pill.width, loupeFrame.width), frameHeight = step(pill.height, loupeFrame.height);
    if ((Math.max(frameWidth, frameHeight) + 2 * margin) * ratio > loupeLimit) return false;
    if (frameWidth !== sheet.width || frameHeight !== sheet.height) sizeLoupe(sheet, frameWidth, frameHeight);
    return true;
  };

  const draw = () => {
    if (released) return;
    const pill = placeLoupe();
    if (!glass || !width || !height || glass.zoom.gl.isContextLost() || glass.loupe?.gl.isContextLost()) return;
    if (stale.zoom) {
      if (!captureScene(glass.zoom, controls.getBoundingClientRect())) return;
      stale.zoom = false;
    }
    /* A loupe that is not shown has nothing to capture; when it appears it glides, and that marks it stale. */
    const lens = glass.loupe && pill && frameLoupe(glass.loupe, pill) ? glass.loupe : null;
    if (glass.loupe) glass.loupe.canvas.hidden = !lens;
    if (stale.loupe && lens && !captureScene(lens, loupe!.host.getBoundingClientRect())) return;
    stale.loupe = false;
    render(glass.zoom, {shape: [width, height], radius: theme.radius, veil: theme.veil, magnify: 0.04});
    drawMarks();
    if (lens && pill) render(lens, {
      shape: [pill.width, pill.height], radius: pill.radius, veil: theme.loupeVeil, magnify: loupeMagnify * pill.presence,
      hole: pill.hole, holeRadius: pill.holeRadius,
    });
  };

  const frameAt = (now: number, dt: number): Frame => ({
    now, dt, lastInteraction, pointer, zoom: Math.log2(cy.zoom()), still: reducedMotion.matches,
    loopAllowed: visible && !document.hidden && document.hasFocus() && !dialogOpen(),
  });
  /**
   * Frames stop once everything has settled; a timer wakes them when the idle loop is due, or polls while a dialog holds
   * back the loop or another motion. An unfocused window needs no poll: its `focus` event wakes the frames.
   */
  const armIdle = (frame: Frame, waiting: boolean) => {
    clearTimeout(idleTimer);
    if (frame.still || !visible || document.hidden || !document.hasFocus() || (!glass && !waiting)) return;
    const due = glass ? idleDelay - (frame.now - frame.lastInteraction) : 0, delay = due > 0 ? due * 1000 + 1 : 1000;
    idleTimer = window.setTimeout(wake, waiting ? Math.min(delay, 1000) : delay);
  };
  const tick = () => {
    frameId = 0;
    const now = performance.now() / 1000, frame = frameAt(now, last ? now - last : 0);
    last = now;
    let moving = false;
    if (glass) {
      optics = step(optics, frame);
      if (controls.dataset.motion !== optics.mode) controls.dataset.motion = optics.mode;
      moving = !settled(optics, frame);
    }
    const target = aim();
    /*
     * A loupe off its target moves this frame, gliding or, under reduced motion, landing at once. It is drawn and captures
     * the graph at its new place even if cytoscape does not draw in this frame. The light's lean and the dial change no capture.
     */
    const moves = !loupeSettled(shown, target);
    shown = stepLoupe(shown, target, frame.dt, frame.still);
    const gliding = !loupeSettled(shown, target);
    if (moves) stale.loupe = true;
    framing = true;
    const other = onFrame?.(frame) ?? 'still';
    framing = false;
    if (moving || gliding || wasMoving || stale.zoom || stale.loupe) draw();
    wasMoving = moving || gliding;
    if (released) return;
    if (wasMoving || other === 'moving') frameId = requestAnimationFrame(tick);
    else { last = 0; armIdle(frame, other === 'waiting'); }
  };
  function wake() {
    if (released || frameId || !visible || document.hidden) return;
    clearTimeout(idleTimer);
    frameId = requestAnimationFrame(tick);
  }
  const sleep = () => {
    cancelAnimationFrame(frameId);
    frameId = 0;
    last = 0;
    clearTimeout(idleTimer);
    if (glass) controls.dataset.motion = 'paused';
  };
  const touch = () => { lastInteraction = performance.now() / 1000; wake(); };
  const follow = (event: PointerEvent) => {
    const lens = controls.getBoundingClientRect(), area = section.getBoundingClientRect();
    pointer = lean({x: event.clientX - lens.left - lens.width / 2, y: event.clientY - lens.top - lens.height / 2}, Math.max(area.width, area.height) * 0.45);
    touch();
  };
  const leave = () => { pointer = null; touch(); };
  /*
   * What changed since cytoscape last drew: the elements `onFrame` restyled, and whether anything else changed.
   * `onFrame`'s style keeps every element's bounds, so it leaves the measured tags as they are.
   */
  const changeEvents = 'add remove position data class style viewport resize';
  let repainted: SingularElementArgument[] = [], elsewhere = false;
  const graphChanged = (event: EventObject) => {
    if (framing && event.type === 'style') repainted.push(event.target);
    else { elsewhere = true; clearOf = null; }
  };
  /** Whether a repainted element, as drawn now, reaches into what `sheet` captures over `area`. */
  const under = (sheet: Sheet, area: DOMRect) => {
    const stage = container.getBoundingClientRect(), left = area.left - stage.left - margin, top = area.top - stage.top - margin;
    const right = left + sheet.width + 2 * margin, bottom = top + sheet.height + 2 * margin;
    return repainted.some(element => {
      const box = element.renderedBoundingBox();
      return box.x1 < right && box.x2 > left && box.y1 < bottom && box.y2 > top;
    });
  };
  /*
   * A draw made only of `onFrame`'s repaints changes a sheet's capture only where a repainted element lies under it.
   * Anything else, and a draw no event explains (cytoscape refining its textures, an image decoding), re-captures both.
   * The glass draws here at once, even while its own frames run: those come before cytoscape's in each frame, so a
   * zoom or pan stepped in cytoscape's would otherwise leave the loupe a frame behind the graph it rings.
   * A render can also move the focused node (a new layout), so the loupe gets a frame to glide after it.
   */
  const rendered = () => {
    drawn = {zoom: cy.zoom(), pan: {...cy.pan()}};
    if (elsewhere || !repainted.length) stale.zoom = stale.loupe = true;
    else if (glass) {
      stale.zoom ||= under(glass.zoom, controls.getBoundingClientRect());
      if (glass.loupe) stale.loupe ||= under(glass.loupe, loupe!.host.getBoundingClientRect());
    }
    repainted = [];
    elsewhere = false;
    if (!stale.zoom && !stale.loupe) return;
    draw();
    if (!frameId && focus) wake();
  };
  const visibility = () => { if (document.hidden) sleep(); else wake(); };
  const restyle = () => { theme = readTheme(); stale.zoom = stale.loupe = true; draw(); wake(); };
  const setFocus = (id: string) => { if (id !== focus) { focus = id; clearOf = null; wake(); } };

  resize();
  const sizes = new ResizeObserver(() => { resize(); draw(); });
  sizes.observe(controls);
  const onscreen = new IntersectionObserver(([entry]) => { visible = entry.isIntersecting; if (visible) wake(); else sleep(); });
  onscreen.observe(section);
  section.addEventListener('pointermove', follow, {passive: true});
  section.addEventListener('pointerleave', leave);
  for (const type of ['pointerdown', 'keydown', 'wheel'] as const) window.addEventListener(type, touch, {capture: true, passive: true});
  document.addEventListener('visibilitychange', visibility);
  for (const type of ['focus', 'blur'] as const) window.addEventListener(type, wake);
  reducedMotion.addEventListener('change', wake);
  cy.on('render', rendered);
  cy.on('viewport', touch);
  cy.on(changeEvents, graphChanged);
  wake();

  /** Returns the controls to the CSS glass for good, on context loss and when a scene upload fails; the frames go on. */
  function shatter() {
    if (!glass) return;
    const sheets = [glass.zoom, glass.loupe];
    glass = null;
    for (const sheet of sheets) {
      if (!sheet) continue;
      sheet.canvas.removeEventListener('webglcontextlost', shatter);
      releaseSheet(sheet);
    }
    marks.remove();
    delete controls.dataset.optics;
    delete controls.dataset.motion;
    dial.removeAttribute('aria-label');
  }
  function destroy() {
    if (released) return;
    shatter();
    released = true;
    cancelAnimationFrame(frameId);
    clearTimeout(idleTimer);
    sizes.disconnect();
    onscreen.disconnect();
    section.removeEventListener('pointermove', follow);
    section.removeEventListener('pointerleave', leave);
    for (const type of ['pointerdown', 'keydown', 'wheel'] as const) window.removeEventListener(type, touch, {capture: true});
    document.removeEventListener('visibilitychange', visibility);
    for (const type of ['focus', 'blur'] as const) window.removeEventListener(type, wake);
    reducedMotion.removeEventListener('change', wake);
    cy.off('render', rendered);
    cy.off('viewport', touch);
    cy.off(changeEvents, graphChanged);
    if (loupe) delete loupe.element.dataset.shown;
  }
  return {restyle, redraw: draw, focus: setFocus, wake, destroy};
}
