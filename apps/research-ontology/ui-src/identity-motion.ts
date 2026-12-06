/**
 * Motion of an identity ring as a function of values. A same-name candidate's dashes flow; once the Host confirms an
 * alignment, one spring closes the gaps into the solid ring of a verified object. The shell passes time in seconds.
 */
import { loopPeriod, maxStep, spring, type Spring } from './optics.ts';

/** A ring's dash and gap, in pixels along its edge. */
export type Pattern = { dash: number; gap: number };
/** The same-name candidate's amber dashes and the unaligned name's round dots, as the graph and the compare card draw them. */
export const candidatePattern: Pattern = {dash: 6, gap: 3.5};
export const unalignedPattern: Pattern = {dash: 0.01, gap: 4.5};
/** Slow: the dashes travel two of their periods in each idle-loop period, a little under 4 px a second. */
export const flowPeriods = 2;
const epsilon = 1e-3;

/** How far the candidate's dashes have flowed after `elapsed` seconds of unpaused flow; periodic, so it never grows. */
export function dashOffset(elapsed: number, pattern: Pattern = candidatePattern) {
  const period = pattern.dash + pattern.gap;
  return -((Math.max(elapsed, 0) * flowPeriods * period / loopPeriod) % period);
}

/** The settle's progress from the dashed ring (0) to the solid one (1), on the dial's spring; reduced motion lands at once. */
export function stepSettle(state: Spring, dt: number, still: boolean): Spring {
  return still ? {value: 1, velocity: 0} : spring(state, 1, Math.min(Math.max(dt, 0), maxStep));
}

export function settleDone(state: Spring) {
  return Math.abs(state.value - 1) < epsilon && Math.abs(state.velocity) < epsilon;
}

/**
 * The ring at `progress`: the gaps close while the period stays put, so a flowing dash never jumps, and `solid` is how
 * far the colour has turned from the identity's own toward the verified ink. The spring's overshoot holds the ring shut.
 */
export function settleRing(progress: number, from: Pattern = candidatePattern): Pattern & { solid: number } {
  const closed = Math.min(Math.max(progress, 0), 1);
  return {dash: from.dash + from.gap * closed, gap: from.gap * (1 - closed), solid: closed};
}

/** `#rrggbb` colours mixed in sRGB, for the canvas, which cannot resolve `color-mix`. */
export function mixHex(from: string, to: string, amount: number) {
  const channels = (value: string) => [1, 3, 5].map(at => parseInt(value.slice(at, at + 2), 16));
  const a = channels(from), b = channels(to), t = Math.min(Math.max(amount, 0), 1);
  return '#' + a.map((channel, index) => Math.round(channel + (b[index] - channel) * t).toString(16).padStart(2, '0')).join('');
}
