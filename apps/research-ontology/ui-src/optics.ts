/**
 * Motion of the graph lens as a function of values: the shell passes time in seconds, the pointer and the gates,
 * and carries out the frame this returns. Nothing here reads a clock, the DOM or a preference.
 */
export type Vec = { x: number; y: number };
export type Spring = { value: number; velocity: number };
/** `rest` holds the light overhead, `follow` leans it toward the pointer, `loop` is the idle orbit. */
export type Mode = 'rest' | 'follow' | 'loop';
export type Optics = { mode: Mode; light: Vec; dial: Spring; loopStart: number };
export type Frame = {
  now: number; dt: number; lastInteraction: number;
  /** Where the pointer leans the light (see `lean`), or null when it is off the graph. */
  pointer: Vec | null;
  /** The real viewport zoom, as log2, that the dial settles on. */
  zoom: number;
  /** False while a dialog is open, the page is hidden or unfocused, or the graph is offscreen. */
  loopAllowed: boolean;
  /** prefers-reduced-motion: everything takes its end state at once and nothing loops. */
  still: boolean;
};

/** The loop starts this long after the last interaction and repeats seamlessly every `loopPeriod`. */
export const idleDelay = 5;
export const loopPeriod = 5;
/** Light from slightly above, the resting pose; the loop begins and ends here, so entering it never snaps. */
export const restLight: Vec = {x: 0, y: -0.45};
/** A stalled frame (a tab coming back, a GC pause) advances at most this much time, so nothing leaps. */
export const maxStep = 1 / 20;
const followRate = 7;
/** A spring with a hair of overshoot (about 4%) that settles in under half a second. */
const dialFrequency = 2.4, dialDamping = 0.72;
const epsilon = 1e-3;

/** Exponential approach: the same total time lands in the same place whether it is sliced at 30, 60 or 144 Hz, and it never passes the target. */
export function damp(current: number, target: number, rate: number, dt: number) {
  return target + (current - target) * Math.exp(-rate * dt);
}

/** One exact step of an underdamped spring toward a fixed target; exact, so it too is independent of the frame rate. */
export function spring({value, velocity}: Spring, target: number, dt: number, frequency = dialFrequency, damping = dialDamping): Spring {
  const omega = 2 * Math.PI * frequency, decayRate = damping * omega, natural = omega * Math.sqrt(1 - damping * damping);
  const offset = value - target, phase = (velocity + decayRate * offset) / natural;
  const decay = Math.exp(-decayRate * dt), cos = Math.cos(natural * dt), sin = Math.sin(natural * dt);
  return {
    value: target + decay * (offset * cos + phase * sin),
    velocity: decay * (velocity * cos - (decayRate * phase + offset * natural) * sin),
  };
}

/** A pointer offset from the lens, in pixels, as a light direction: linear near the lens and saturating below unit length, so a flick has a bounded target. */
export function lean(offset: Vec, reach: number): Vec {
  const x = offset.x / reach, y = offset.y / reach, scale = 1 / Math.hypot(1, x, y);
  return {x: x * scale, y: y * scale};
}

/** The idle orbit: a slow figure eight through the resting pose, periodic in `loopPeriod` so it loops without a seam. */
export function loopLight(elapsed: number): Vec {
  const phase = 2 * Math.PI * (elapsed % loopPeriod) / loopPeriod;
  return {x: restLight.x + 0.55 * Math.sin(phase), y: restLight.y + 0.2 * Math.sin(2 * phase)};
}

export function modeOf(frame: Frame): Mode {
  if (frame.still) return 'rest';
  if (frame.loopAllowed && frame.now - frame.lastInteraction >= idleDelay) return 'loop';
  return frame.pointer ? 'follow' : 'rest';
}

function lightTarget(mode: Mode, frame: Frame, loopStart: number): Vec {
  if (mode === 'loop') return loopLight(frame.now - loopStart);
  return mode === 'follow' && frame.pointer ? frame.pointer : restLight;
}

export function initialOptics(zoom: number): Optics {
  return {mode: 'rest', light: restLight, dial: {value: zoom, velocity: 0}, loopStart: 0};
}

/** The one transition: the next pose of the light and the dial for this frame. */
export function step(state: Optics, frame: Frame): Optics {
  const mode = modeOf(frame);
  const loopStart = mode === 'loop' && state.mode !== 'loop' ? frame.now : state.loopStart;
  const target = lightTarget(mode, frame, loopStart);
  if (frame.still) return {mode, light: target, dial: {value: frame.zoom, velocity: 0}, loopStart};
  const dt = Math.min(Math.max(frame.dt, 0), maxStep);
  return {
    mode, loopStart,
    light: {x: damp(state.light.x, target.x, followRate, dt), y: damp(state.light.y, target.y, followRate, dt)},
    dial: spring(state.dial, frame.zoom, dt),
  };
}

/** Whether the shell may stop drawing frames: nothing is still moving and the loop is not running. */
export function settled(state: Optics, frame: Frame) {
  if (state.mode === 'loop') return false;
  const target = lightTarget(state.mode, frame, state.loopStart);
  return Math.hypot(state.light.x - target.x, state.light.y - target.y) < epsilon
    && Math.abs(state.dial.value - frame.zoom) < epsilon && Math.abs(state.dial.velocity) < epsilon;
}

/** A focused node's centre and size in graph coordinates. */
export type Box = { x: number; y: number; width: number; height: number };
/**
 * The focus loupe. It lives in graph coordinates, so it rides a pan or a zoom exactly and only glides when the focus
 * moves: its centre with the light's exponential damping, its size and its presence (0 gone, 1 shown) on the dial's spring.
 */
export type Loupe = { x: number; y: number; width: Spring; height: Spring; presence: Spring };
const loupeEpsilon = 0.01;
const rest = (value: number): Spring => ({value, velocity: 0});
const springSettled = (state: Spring, target: number, tolerance: number) =>
  Math.abs(state.value - target) < tolerance && Math.abs(state.velocity) < tolerance;

/**
 * The loupe's next pose toward the focused node (`target`), or toward nothing when the focus is cleared or gone.
 * A first focus appears in place and grows in; a cleared focus shrinks away and returns null once it has gone.
 */
export function stepLoupe(state: Loupe | null, target: Box | null, dt: number, still: boolean): Loupe | null {
  const time = Math.min(Math.max(dt, 0), maxStep);
  if (!target) {
    if (!state || still) return null;
    const presence = spring(state.presence, 0, time);
    return springSettled(presence, 0, epsilon) ? null : {...state, presence};
  }
  if (still) return {x: target.x, y: target.y, width: rest(target.width), height: rest(target.height), presence: rest(1)};
  const from = state ?? {x: target.x, y: target.y, width: rest(target.width), height: rest(target.height), presence: rest(0)};
  return {
    x: damp(from.x, target.x, followRate, time), y: damp(from.y, target.y, followRate, time),
    width: spring(from.width, target.width, time), height: spring(from.height, target.height, time),
    presence: spring(from.presence, 1, time),
  };
}

/** Whether the loupe has come to rest on `target` (or has gone, when there is none). */
export function loupeSettled(state: Loupe | null, target: Box | null) {
  if (!state) return !target;
  if (!target) return false;
  return Math.abs(state.x - target.x) < loupeEpsilon && Math.abs(state.y - target.y) < loupeEpsilon
    && springSettled(state.width, target.width, loupeEpsilon) && springSettled(state.height, target.height, loupeEpsilon)
    && springSettled(state.presence, 1, epsilon);
}

export type Tick = { offset: number; major: boolean; alpha: number };

/**
 * The zoom dial: a tick every fifth of a doubling, so every fifth tick lands on a power of two and is drawn longer and brighter.
 * `offset` runs -1 (bottom) to 1 (top) around the current value; ticks outside the zoom range are absent and both ends fade out.
 */
export function rulerTicks(value: number, range: { min: number; max: number }, span = 1.2): Tick[] {
  const ticks: Tick[] = [];
  for (let index = Math.ceil((value - span) * 5); index <= Math.floor((value + span) * 5); index += 1) {
    const at = index / 5;
    if (at < range.min - epsilon || at > range.max + epsilon) continue;
    const offset = (at - value) / span, edge = Math.min(1, (1 - Math.abs(offset)) / 0.4);
    ticks.push({offset, major: index % 5 === 0, alpha: edge * edge * (3 - 2 * edge)});
  }
  return ticks;
}
