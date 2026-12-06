/**
 * The shared-element flight between a graph tag and the object page title, as a function of values. The shell
 * measures both ends in viewport pixels each frame and passes time in seconds; this decides where the ghost is.
 */
import { maxStep, spring, type Spring } from './optics.ts';

export type Rect = { x: number; y: number; width: number; height: number };
/** A rect with the text size drawn in it and how much of the tag's pill (`chrome`, 0 bare text to 1 full tag) shows. */
export type Shape = Rect & { font: number; chrome: number };
/**
 * The far end as measured this frame: a shape on its stage, `null` once it is known to be gone, `undefined` while it
 * is not rendered. Before a flight has reached it, `undefined` means not yet and is waited for; after, it means no longer.
 */
export type Target = { shape: Shape; stage: Rect } | null | undefined;
/** `pending` holds at the start until the far end renders; `fly` travels to it; `fade` dissolves in place. */
export type Landing = 'pending' | 'fly' | 'fade';
export type Flight = { from: Shape; to: Shape | null; landing: Landing; progress: Spring; waited: number };

/** How long a flight waits at its start for the far end to render before it fades instead. */
export const maxWait = 0.6;
const epsilon = 1e-3;

/** A shape is on its stage when its centre is: a tag scrolled or panned out of view has no place to land on. */
export function onStage(rect: Rect, stage: Rect) {
  const x = rect.x + rect.width / 2, y = rect.y + rect.height / 2;
  return x >= stage.x && x <= stage.x + stage.width && y >= stage.y && y <= stage.y + stage.height;
}

/** The part of `rect` inside `bounds`, empty (zero size) when they do not meet. */
export function clip(rect: Rect, bounds: Rect): Rect {
  const x = Math.max(rect.x, bounds.x), y = Math.max(rect.y, bounds.y);
  return {x, y, width: Math.max(0, Math.min(rect.x + rect.width, bounds.x + bounds.width) - x),
    height: Math.max(0, Math.min(rect.y + rect.height, bounds.y + bounds.height) - y)};
}

export function lerpShape(a: Shape, b: Shape, t: number): Shape {
  const at = (from: number, to: number) => from + (to - from) * t;
  return {x: at(a.x, b.x), y: at(a.y, b.y), width: Math.max(0, at(a.width, b.width)), height: Math.max(0, at(a.height, b.height)),
    font: Math.max(1, at(a.font, b.font)), chrome: Math.min(Math.max(at(a.chrome, b.chrome), 0), 1)};
}

/** A flight starts where its ghost is drawn now: on a tag, on a title, or wherever an interrupted flight had got to. */
export function launch(from: Shape): Flight {
  return {from, to: null, landing: 'pending', progress: {value: 0, velocity: 0}, waited: 0};
}

/**
 * The next pose. A pending flight lands once the far end is on its stage, and fades when that end is gone, off its
 * stage, or has not rendered within `maxWait` of real time, however few frames that took. In the air it follows the
 * far end's current place; once that end is gone, off its stage or no longer rendered, it fades from where it is.
 */
export function stepFlight(flight: Flight, target: Target, dt: number): Flight {
  const elapsed = Math.max(dt, 0), time = Math.min(elapsed, maxStep);
  const landable = target ? onStage(target.shape, target.stage) : target;
  let next = flight;
  if (flight.landing === 'pending') {
    if (landable) next = {...flight, to: target!.shape, landing: 'fly'};
    else if (landable === false || landable === null || flight.waited + elapsed >= maxWait) next = {...flight, landing: 'fade'};
    else return {...flight, waited: flight.waited + elapsed};
  } else if (flight.landing === 'fly') {
    next = landable ? {...flight, to: target!.shape} : {...launch(flightFrame(flight).shape), landing: 'fade'};
  }
  return {...next, progress: spring(next.progress, 1, time)};
}

export function flightDone(flight: Flight) {
  return flight.landing !== 'pending' && Math.abs(flight.progress.value - 1) < epsilon && Math.abs(flight.progress.velocity) < epsilon;
}

/** Where to draw the ghost: in the air its shape springs from start to end (overshooting a hair); a fade keeps its start and dissolves. */
export function flightFrame(flight: Flight): { shape: Shape; opacity: number } {
  const p = flight.progress.value;
  if (flight.landing === 'fly' && flight.to) return {shape: lerpShape(flight.from, flight.to, p), opacity: 1};
  return {shape: flight.from, opacity: flight.landing === 'fade' ? Math.min(Math.max(1 - p, 0), 1) : 1};
}
