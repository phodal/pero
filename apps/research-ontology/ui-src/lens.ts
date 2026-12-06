import type { Core } from 'cytoscape';
import { idleDelay, initialOptics, lean, rulerTicks, settled, step, type Frame, type Vec } from './optics';

/*
 * The zoom controls as one piece of glass. WebGL2 refracts the graph cytoscape drew beneath them, with a slight
 * dispersion at the bevel; Canvas 2D lays the zoom dial and its reading on top; the buttons stay SDK controls above both.
 * Without WebGL2, or once the context is lost, the controls keep their CSS glass and nothing here runs.
 */
const vertexSource = `#version 300 es
in vec2 position;
out vec2 uv;
void main() { uv = vec2(position.x * 0.5 + 0.5, 0.5 - position.y * 0.5); gl_Position = vec4(position, 0.0, 1.0); }`;

const fragmentSource = `#version 300 es
precision highp float;
uniform sampler2D scene;
uniform vec2 size;
uniform float margin, radius, veil, glint, shade;
uniform vec2 light;
uniform vec3 veilColor;
in vec2 uv;
out vec4 color;
float box(vec2 p) {
  vec2 q = abs(p) - size * 0.5 + radius;
  return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - radius;
}
vec3 seen(vec2 p) { return texture(scene, (p + margin) / (size + 2.0 * margin)).rgb; }
void main() {
  vec2 p = uv * size, c = p - size * 0.5;
  float d = box(c), coverage = clamp(0.5 - d, 0.0, 1.0);
  if (coverage <= 0.0) { color = vec4(0.0); return; }
  vec2 n = vec2(box(c + vec2(0.5, 0.0)) - box(c - vec2(0.5, 0.0)), box(c + vec2(0.0, 0.5)) - box(c - vec2(0.0, 0.5)));
  n = length(n) > 1e-4 ? normalize(n) : vec2(0.0);
  float rim = clamp(1.0 + d / 10.0, 0.0, 1.0), bend = rim * rim * rim;
  /* The bevel pulls in what lies just past the edge, the body magnifies a little, and the whole sheet leans with the light. */
  vec2 shift = n * bend * 10.0 - c * 0.04 + light * 2.5;
  float spread = 0.1 * bend + 0.012;
  vec3 through = vec3(seen(p + shift * (1.0 + spread)).r, seen(p + shift).g, seen(p + shift * (1.0 - spread)).b);
  vec2 toward = length(light) > 1e-4 ? normalize(light) : vec2(0.0, -1.0);
  float facing = dot(n, toward), lit = max(facing, 0.0);
  vec2 glow = c - light * size * 0.35;
  float rimLight = pow(rim, 6.0) * lit + smoothstep(-2.0, -0.4, d) * (0.35 + 0.65 * lit);
  float sheen = 0.08 * exp(-dot(glow, glow) / (size.x * size.x * 0.5));
  vec3 body = mix(mix(through, veilColor, veil), vec3(1.0), clamp(glint * (rimLight + sheen), 0.0, 1.0));
  body *= 1.0 - shade * pow(rim, 4.0) * max(-facing, 0.0);
  color = vec4(body * coverage, coverage);
}`;

/** How far past the lens edge the scene is captured: the bevel and the lean sample up to this far out. */
const margin = 16;
const readingHeight = 18;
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

export type LensParts = {
  cy: Core; section: HTMLElement; controls: HTMLElement; host: HTMLElement; dial: HTMLElement;
  reading: (percent: number) => string;
};

/**
 * Mounts the glass into `host`; where WebGL2 is unavailable its methods do nothing.
 * `redraw` repaints the dial and its accessible name, for when `reading` changes language with the zoom unchanged.
 */
export function mountLens({cy, section, controls, host, dial, reading}: LensParts) {
  const glass = document.createElement('canvas'), marks = document.createElement('canvas');
  const gl = glass.getContext('webgl2', {antialias: false, depth: false, stencil: false});
  const program = gl && compile(gl);
  if (!gl || !program) return {restyle() {}, redraw() {}, destroy() {}};
  const container = cy.container()!;
  const dialRange = {min: Math.log2(cy.minZoom()), max: Math.log2(cy.maxZoom())};
  const paint = marks.getContext('2d')!;
  const staging = document.createElement('canvas'), capture = staging.getContext('2d')!;
  const probe = document.createElement('canvas').getContext('2d', {willReadFrequently: true})!;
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
  const uniform = Object.fromEntries(['size', 'margin', 'radius', 'veil', 'glint', 'shade', 'light', 'veilColor']
    .map(name => [name, gl.getUniformLocation(program, name)]));
  host.append(glass, marks);
  controls.dataset.optics = 'glass';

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
      ink: value('--ontology-ink'), muted: value('--ontology-ink-muted'), accent: value('--ontology-accent'), ice: value('--ontology-accent-ice'),
      halo: value('--ontology-halo'), mono: value('--ontology-mono'),
    };
  };
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
  let theme = readTheme();
  let optics = initialOptics(Math.log2(cy.zoom()));
  let pointer: Vec | null = null, lastInteraction = performance.now() / 1000, last = 0;
  let frameId = 0, idleTimer = 0, visible = true, sceneDirty = true, shownName = '', released = false;
  let width = 0, height = 0, ratio = 1;

  const resize = () => {
    width = controls.clientWidth;
    height = controls.clientHeight;
    ratio = devicePixelRatio || 1;
    for (const canvas of [glass, marks]) {
      canvas.width = Math.round(width * ratio);
      canvas.height = Math.round(height * ratio);
    }
    staging.width = Math.round((width + 2 * margin) * ratio);
    staging.height = Math.round((height + 2 * margin) * ratio);
    sceneDirty = true;
  };

  /**
   * Copies the graph under the lens, and a margin around it, from cytoscape's layer canvases in their stacking order.
   * The upload throws if a layer was tainted (a cross-origin image in the graph), and reports a GL error without
   * throwing if the browser refuses it (out of memory); either way the lens gives way to the CSS glass for good,
   * and reports false so the frame draws nothing more.
   */
  const captureScene = () => {
    const lens = controls.getBoundingClientRect(), stage = container.getBoundingClientRect();
    capture.fillStyle = theme.stage;
    capture.fillRect(0, 0, staging.width, staging.height);
    const layers = [...container.querySelectorAll('canvas')].sort((a, b) => Number(a.style.zIndex) - Number(b.style.zIndex));
    for (const layer of layers) {
      if (!layer.width || !layer.height) continue;
      const scale = layer.width / (stage.width || 1);
      capture.drawImage(layer, (lens.left - stage.left - margin) * scale, (lens.top - stage.top - margin) * scale,
        (width + 2 * margin) * scale, (height + 2 * margin) * scale, 0, 0, staging.width, staging.height);
    }
    gl.bindTexture(gl.TEXTURE_2D, texture);
    try {
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, staging);
      if (gl.getError() === gl.NO_ERROR) return true;
    } catch {}
    destroy();
    return false;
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
    paint.globalAlpha = 1;
    const accent = paint.createLinearGradient(center - 11, 0, center + 11, 0);
    accent.addColorStop(0, theme.ice);
    accent.addColorStop(1, theme.accent);
    paint.fillStyle = accent;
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

  const draw = () => {
    if (released || !width || !height || gl.isContextLost()) return;
    if (sceneDirty) {
      if (!captureScene()) return;
      sceneDirty = false;
    }
    gl.viewport(0, 0, glass.width, glass.height);
    gl.useProgram(program);
    gl.bindVertexArray(vertices);
    gl.uniform2f(uniform.size, width, height);
    gl.uniform1f(uniform.margin, margin);
    gl.uniform1f(uniform.radius, theme.radius);
    gl.uniform1f(uniform.veil, theme.veil);
    gl.uniform1f(uniform.glint, theme.glint);
    gl.uniform1f(uniform.shade, theme.shade);
    gl.uniform2f(uniform.light, optics.light.x, optics.light.y);
    gl.uniform3f(uniform.veilColor, ...theme.veilColor);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    drawMarks();
  };

  const frameAt = (now: number, dt: number): Frame => ({
    now, dt, lastInteraction, pointer, zoom: Math.log2(cy.zoom()), still: reducedMotion.matches,
    loopAllowed: visible && !document.hidden && document.hasFocus() && !dialogOpen(),
  });
  /**
   * Frames stop once everything has settled; a timer wakes them when the idle loop is due, or polls while a dialog holds it back.
   * An unfocused window needs no poll: its `focus` event wakes the frames.
   */
  const armIdle = (frame: Frame) => {
    clearTimeout(idleTimer);
    if (frame.still || !visible || document.hidden || !document.hasFocus()) return;
    const due = idleDelay - (frame.now - frame.lastInteraction);
    idleTimer = window.setTimeout(wake, due > 0 ? due * 1000 + 1 : 1000);
  };
  const tick = () => {
    frameId = 0;
    const now = performance.now() / 1000, frame = frameAt(now, last ? now - last : 0);
    last = now;
    optics = step(optics, frame);
    if (controls.dataset.motion !== optics.mode) controls.dataset.motion = optics.mode;
    draw();
    if (released) return;
    if (settled(optics, frame)) { last = 0; armIdle(frame); } else frameId = requestAnimationFrame(tick);
  };
  function wake() {
    if (released || frameId || !visible || document.hidden || gl!.isContextLost()) return;
    clearTimeout(idleTimer);
    frameId = requestAnimationFrame(tick);
  }
  const sleep = () => { cancelAnimationFrame(frameId); frameId = 0; last = 0; clearTimeout(idleTimer); controls.dataset.motion = 'paused'; };
  const touch = () => { lastInteraction = performance.now() / 1000; wake(); };
  const follow = (event: PointerEvent) => {
    const lens = controls.getBoundingClientRect(), area = section.getBoundingClientRect();
    pointer = lean({x: event.clientX - lens.left - lens.width / 2, y: event.clientY - lens.top - lens.height / 2}, Math.max(area.width, area.height) * 0.45);
    touch();
  };
  const leave = () => { pointer = null; touch(); };
  const rendered = () => { sceneDirty = true; if (!frameId) draw(); };
  const visibility = () => { if (document.hidden) sleep(); else wake(); };
  const restyle = () => { theme = readTheme(); sceneDirty = true; draw(); wake(); };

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
  glass.addEventListener('webglcontextlost', destroy);
  cy.on('render', rendered);
  cy.on('viewport', touch);
  wake();

  /** Returns the controls to the CSS glass; called on unmount, on context loss and when the scene upload fails. */
  function destroy() {
    if (released) return;
    released = true;
    sleep();
    sizes.disconnect();
    onscreen.disconnect();
    section.removeEventListener('pointermove', follow);
    section.removeEventListener('pointerleave', leave);
    for (const type of ['pointerdown', 'keydown', 'wheel'] as const) window.removeEventListener(type, touch, {capture: true});
    document.removeEventListener('visibilitychange', visibility);
    for (const type of ['focus', 'blur'] as const) window.removeEventListener(type, wake);
    reducedMotion.removeEventListener('change', wake);
    glass.removeEventListener('webglcontextlost', destroy);
    cy.off('render', rendered);
    cy.off('viewport', touch);
    delete controls.dataset.optics;
    delete controls.dataset.motion;
    dial.removeAttribute('aria-label');
    glass.remove();
    marks.remove();
    if (gl!.isContextLost()) return;
    gl!.deleteTexture(texture);
    gl!.deleteBuffer(buffer);
    gl!.deleteVertexArray(vertices);
    gl!.deleteProgram(program!);
    gl!.getExtension('WEBGL_lose_context')?.loseContext();
  }
  return {restyle, redraw: draw, destroy};
}
