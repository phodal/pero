import { deepStrictEqual, equal, ok } from 'node:assert';
import { test } from 'node:test';
import {
  damp, idleDelay, initialOptics, lean, loopLight, loopPeriod, loupeSettled, modeOf, restLight, rulerTicks, settled, spring, step, stepLoupe,
  type Box, type Frame, type Loupe, type Optics, type Vec,
} from '../ui-src/optics.ts';

const frame = (overrides: Partial<Frame> = {}): Frame => ({
  now: 1, dt: 1 / 60, lastInteraction: 1, pointer: null, zoom: 0, loopAllowed: true, still: false, ...overrides,
});
/** Runs `seconds` of frames at `hz` from `state`, the pointer and zoom held where `input` puts them. */
function run(state: Optics, hz: number, seconds: number, input: Partial<Frame> = {}) {
  const frames = Math.round(seconds * hz);
  const poses = [state];
  for (let index = 1; index <= frames; index += 1) {
    poses.push(step(poses.at(-1)!, frame({...input, now: 1 + index / hz, dt: 1 / hz})));
  }
  return poses;
}
const distance = (a: Vec, b: Vec) => Math.hypot(a.x - b.x, a.y - b.y);

test('the pointer lean and the dial spring land in the same place at 30, 60 and 144 Hz', () => {
  const pointer = lean({x: 180, y: -60}, 400);
  const ends = [30, 60, 144].map(hz => run(initialOptics(0), hz, 0.5, {pointer, zoom: 1}).at(-1)!);
  for (const end of ends.slice(1)) {
    ok(distance(end.light, ends[0].light) < 1e-9, JSON.stringify({end, first: ends[0]}));
    ok(Math.abs(end.dial.value - ends[0].dial.value) < 1e-9, JSON.stringify({end, first: ends[0]}));
  }
  ok(distance(ends[0].light, pointer) < distance(restLight, pointer) * 0.05, 'the light has nearly reached the pointer');
  const sliced = [30, 60, 144].map(hz => Array.from({length: hz}).reduce<number>(value => damp(value, 10, 4, 1 / hz), 0));
  ok(Math.max(...sliced) - Math.min(...sliced) < 1e-9, JSON.stringify(sliced));
});

test('a fast flick moves the light a bounded step toward it and never past it', () => {
  const pointer = lean({x: -40_000, y: 25_000}, 400);
  ok(Math.hypot(pointer.x, pointer.y) < 1, JSON.stringify(pointer));
  for (const hz of [30, 60, 144]) {
    const poses = run(initialOptics(0), hz, 1, {pointer});
    const start = distance(restLight, pointer);
    poses.slice(1).forEach((pose, index) => {
      const before = poses[index], gap = distance(pose.light, pointer);
      ok(gap < distance(before.light, pointer), `${hz} Hz frame ${index} closes in`);
      ok(distance(pose.light, before.light) <= start * (1 - Math.exp(-7 / hz)) + 1e-9, `${hz} Hz frame ${index} moves at most one damped step`);
      ok(Math.sign(pose.light.x - pointer.x) === Math.sign(restLight.x - pointer.x), `${hz} Hz frame ${index} has not crossed the target`);
    });
  }
  const stalled = step(initialOptics(0), frame({pointer, dt: 2}));
  ok(distance(stalled.light, restLight) < distance(restLight, pointer) * 0.3, 'a two-second stall advances only one capped step');
});

test('the dial settles with a slight overshoot and is settled at once under reduced motion', () => {
  const poses = run(initialOptics(0), 60, 1, {zoom: 1});
  const peak = Math.max(...poses.map(pose => pose.dial.value));
  ok(peak > 1.005 && peak < 1.06, String(peak));
  ok(Math.abs(poses.at(-1)!.dial.value - 1) < 1e-3, String(poses.at(-1)!.dial.value));
  const exact = [30, 60, 144].map(hz => Array.from({length: hz / 2}).reduce(value => spring(value, 1, 2 / hz), {value: 0, velocity: 0}).value);
  ok(Math.max(...exact) - Math.min(...exact) < 1e-9, JSON.stringify(exact));
  const still = step(initialOptics(0), frame({zoom: 1, pointer: {x: 0.5, y: 0.5}, still: true}));
  deepStrictEqual(still, {mode: 'rest', light: restLight, dial: {value: 1, velocity: 0}, loopStart: 0});
  ok(settled(still, frame({zoom: 1, still: true})));
});

test('the mode follows the pointer, loops after five idle seconds, and holds still when the loop is not allowed', () => {
  const idle = 1 + idleDelay;
  const rows: [string, Partial<Frame>, string][] = [
    ['no pointer, recently touched', {now: idle - 0.01}, 'rest'],
    ['pointer on the graph', {now: 2, pointer: {x: 0.2, y: 0}}, 'follow'],
    ['five idle seconds', {now: idle}, 'loop'],
    ['five idle seconds with the pointer resting on the graph', {now: idle, pointer: {x: 0.2, y: 0}}, 'loop'],
    ['idle under a dialog, a hidden or unfocused page, or offscreen', {now: idle + 10, loopAllowed: false}, 'rest'],
    ['idle under reduced motion', {now: idle + 10, still: true, pointer: {x: 0.2, y: 0}}, 'rest'],
  ];
  for (const [name, input, mode] of rows) equal(modeOf(frame(input)), mode, name);
});

test('the idle loop is seamless, starts from the resting pose and never settles while it runs', () => {
  deepStrictEqual(loopLight(0), restLight);
  for (const at of [0.3, 1.7, 4.2]) ok(distance(loopLight(at), loopLight(at + loopPeriod)) < 1e-9, String(at));
  const rest = initialOptics(0), entering = frame({now: 1 + idleDelay, lastInteraction: 1});
  const first = step(rest, entering);
  equal(first.mode, 'loop');
  equal(first.loopStart, entering.now);
  ok(distance(first.light, restLight) < 1e-9, 'entering the loop does not move the light at once');
  const poses = run(first, 60, loopPeriod * 2, {lastInteraction: 1 - idleDelay});
  ok(poses.slice(1).every((pose, index) => distance(pose.light, poses[index].light) < 0.02), 'every frame moves a small step');
  ok(!settled(poses.at(-1)!, frame({lastInteraction: 1 - idleDelay})));
  const yielded = run(poses.at(-1)!, 60, 0.8, {pointer: {x: 0.6, y: 0.3}});
  equal(yielded.at(-1)!.mode, 'follow');
  ok(yielded.slice(1).every((pose, index) => distance(pose.light, yielded[index].light) < 0.12), 'yielding to the pointer glides, it does not jump');
});

test('a loop held back mid-orbit glides to rest and settles, then glides back into the loop when allowed again', () => {
  const idleSince = {lastInteraction: 1 - idleDelay};
  const orbit = run(step(initialOptics(0), frame({now: 1 + idleDelay, lastInteraction: 1})), 60, 1.3, idleSince);
  const midOrbit = orbit.at(-1)!;
  ok(distance(midOrbit.light, restLight) > 0.3, JSON.stringify(midOrbit.light));
  const held = run(midOrbit, 60, 1.5, {...idleSince, loopAllowed: false});
  ok(held.slice(1).every(pose => pose.mode === 'rest'));
  ok(held.slice(1).every((pose, index) => distance(pose.light, held[index].light) < 0.12), 'stopping the loop glides');
  ok(settled(held.at(-1)!, frame({...idleSince, loopAllowed: false})), 'held back, the frames may stop');
  const resumed = run(held.at(-1)!, 60, loopPeriod, idleSince);
  equal(resumed[1].mode, 'loop');
  ok(resumed.slice(1).every((pose, index) => distance(pose.light, resumed[index].light) < 0.02), 'resuming re-enters the loop without a snap');
});

/** Runs the loupe for `seconds` at `hz` toward a fixed `target`, keeping every pose. */
function glide(state: Loupe | null, target: Box | null, hz: number, seconds: number, still = false) {
  const poses = [state];
  for (let index = 0; index < Math.round(seconds * hz); index += 1) poses.push(stepLoupe(poses.at(-1)!, target, 1 / hz, still));
  return poses;
}

test('the focus loupe appears on its node, glides to the next one, and lands in the same place at any frame rate', () => {
  const first: Box = {x: 100, y: 40, width: 120, height: 30}, second: Box = {x: 420, y: 200, width: 180, height: 30};
  const appear = stepLoupe(null, first, 1 / 60, false)!;
  deepStrictEqual({x: appear.x, y: appear.y, width: appear.width.value}, {x: 100, y: 40, width: 120}, 'a first focus appears in place, not flown in');
  ok(appear.presence.value > 0 && appear.presence.value < 0.2, 'and grows in from nothing');
  const shown = glide(appear, first, 60, 1).at(-1)!;
  ok(loupeSettled(shown, first), JSON.stringify(shown));
  const peak = Math.max(...glide(appear, first, 60, 1).map(pose => pose!.presence.value));
  ok(peak > 1.005 && peak < 1.06, `presence settles on the dial's spring with a hair of overshoot: ${peak}`);

  const ends = [30, 60, 144].map(hz => glide(shown, second, hz, 0.5).at(-1)!);
  for (const end of ends.slice(1)) ok(Math.abs(end.x - ends[0].x) < 1e-9 && Math.abs(end.width.value - ends[0].width.value) < 1e-9, JSON.stringify(end));
  const path = glide(shown, second, 60, 2);
  ok(path.slice(1).every((pose, index) => pose!.x >= path[index]!.x && pose!.x <= second.x), 'the centre damps toward the new node and never passes it');
  ok(loupeSettled(path.at(-1)!, second));
  ok(!loupeSettled(path[10]!, second), 'mid-glide it is still moving');
  const stalled = stepLoupe(shown, second, 2, false)!;
  ok(stalled.x - shown.x < (second.x - shown.x) * 0.4, 'a two-second stall advances one capped step');
});

test('a cleared focus shrinks the loupe away, and reduced motion takes every end state at once', () => {
  const box: Box = {x: 10, y: 20, width: 90, height: 30};
  const shown = glide(null, box, 60, 1).at(-1)!;
  const leaving = glide(shown, null, 60, 2);
  ok(leaving[1]!.presence.value < shown.presence.value, 'it starts to shrink');
  equal(leaving.at(-1), null, 'and is gone once it has shrunk');
  ok(loupeSettled(null, null));
  ok(!loupeSettled(null, box), 'a new focus still needs its first frame');
  const rows: [string, Loupe | null, Box | null, Loupe | null][] = [
    ['appear', null, box, {x: 10, y: 20, width: {value: 90, velocity: 0}, height: {value: 30, velocity: 0}, presence: {value: 1, velocity: 0}}],
    ['move', shown, {...box, x: 300}, {x: 300, y: 20, width: {value: 90, velocity: 0}, height: {value: 30, velocity: 0}, presence: {value: 1, velocity: 0}}],
    ['clear', shown, null, null],
  ];
  for (const [name, from, target, expected] of rows) {
    const next = stepLoupe(from, target, 1 / 60, true);
    deepStrictEqual(next, expected, name);
    ok(loupeSettled(next, target), name);
  }
});

test('the zoom dial marks every fifth tick on a doubling and fades both ends', () => {
  const range = {min: -3, max: Math.log2(3)};
  const ticks = rulerTicks(Math.log2(0.9), range);
  ok(ticks.length >= 10, String(ticks.length));
  const majors = ticks.filter(tick => tick.major);
  ok(majors.length >= 2, JSON.stringify(majors));
  for (const tick of majors) ok(Math.abs(Math.log2(0.9) + tick.offset * 1.2 - Math.round(Math.log2(0.9) + tick.offset * 1.2)) < 1e-9);
  const centre = ticks.reduce((best, tick) => Math.abs(tick.offset) < Math.abs(best.offset) ? tick : best);
  equal(centre.alpha, 1);
  const ends = ticks.filter(tick => Math.abs(tick.offset) > 0.9);
  ok(ends.length && ends.every(tick => tick.alpha < 0.1), JSON.stringify(ends));
  ok(rulerTicks(-3, range).every(tick => tick.offset >= -1e-9), 'nothing below the minimum zoom');
  ok(rulerTicks(Math.log2(3), range).every(tick => tick.offset <= 1e-9), 'nothing above the maximum zoom');
});
