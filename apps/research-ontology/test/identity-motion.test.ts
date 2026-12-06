import { deepStrictEqual, ok, strictEqual } from 'node:assert';
import { test } from 'node:test';
import {
  candidatePattern, dashOffset, flowPeriods, mixHex, settleDone, settleRing, stepSettle, unalignedPattern,
} from '../ui-src/identity-motion.ts';
import { loopPeriod, type Spring } from '../ui-src/optics.ts';

const period = candidatePattern.dash + candidatePattern.gap;

test('a candidate ring flows slowly and steadily, and its offset never grows past one dash period', () => {
  const rows: [number, number][] = [[0, 0], [loopPeriod / flowPeriods / 2, -period / 2], [loopPeriod / flowPeriods / 4, -period / 4]];
  for (const [elapsed, offset] of rows) ok(Math.abs(dashOffset(elapsed) - offset) < 1e-9, `${elapsed}s → ${dashOffset(elapsed)}`);
  ok(Math.abs(dashOffset(loopPeriod / flowPeriods)) < 1e-9, 'a whole period lands back on the start');
  for (const at of [0.7, 3.1, 1234.5]) ok(Math.abs(dashOffset(at) - dashOffset(at + loopPeriod)) < 1e-9, `periodic at ${at}`);
  ok(Array.from({length: 50}, (_, index) => dashOffset(index * 17.3)).every(value => value <= 0 && value > -period));
  const speed = period * flowPeriods / loopPeriod;
  ok(speed > 2 && speed < 6, `slow enough to read past: ${speed} px/s`);
  ok(dashOffset(-3) === 0, 'no time, no flow');
});

test('a verified alignment closes the dashes into a solid ring on one spring, at any frame rate', () => {
  const run = (hz: number, seconds: number) => {
    const poses: Spring[] = [{value: 0, velocity: 0}];
    for (let index = 0; index < seconds * hz; index += 1) poses.push(stepSettle(poses.at(-1)!, 1 / hz, false));
    return poses;
  };
  const ends = [30, 60, 144].map(hz => run(hz, 0.5).at(-1)!.value);
  ok(Math.max(...ends) - Math.min(...ends) < 1e-9, JSON.stringify(ends));
  const poses = run(60, 2);
  ok(settleDone(poses.at(-1)!), JSON.stringify(poses.at(-1)));
  ok(!settleDone(poses[12]), 'still closing after a fifth of a second');
  const peak = Math.max(...poses.map(pose => pose.value));
  ok(peak > 1 && peak < 1.06, `one settle with a hair of overshoot: ${peak}`);
  ok(stepSettle({value: 0, velocity: 0}, 3, false).value < 0.5, 'a stalled frame advances one capped step');
  deepStrictEqual(stepSettle({value: 0.2, velocity: 4}, 1 / 60, true), {value: 1, velocity: 0}, 'reduced motion lands at once');
});

test('the closing ring keeps its dash period, holds shut through the overshoot, and turns to the verified ink', () => {
  const rows: [number, { dash: number; gap: number; solid: number }][] = [
    [0, {dash: 6, gap: 3.5, solid: 0}], [0.5, {dash: 7.75, gap: 1.75, solid: 0.5}], [1, {dash: 9.5, gap: 0, solid: 1}],
    [1.04, {dash: 9.5, gap: 0, solid: 1}], [-0.2, {dash: 6, gap: 3.5, solid: 0}],
  ];
  for (const [progress, ring] of rows) deepStrictEqual(settleRing(progress), ring, String(progress));
  for (const progress of [0, 0.3, 0.8]) {
    const ring = settleRing(progress, unalignedPattern);
    ok(Math.abs(ring.dash + ring.gap - (unalignedPattern.dash + unalignedPattern.gap)) < 1e-9, 'an unaligned ring closes from its dots');
  }
  const mixes: [string, string, number, string][] = [
    ['#d97706', '#393b3f', 0, '#d97706'], ['#d97706', '#393b3f', 1, '#393b3f'], ['#000000', '#ffffff', 0.5, '#808080'], ['#102030', '#ffffff', 2, '#ffffff'],
  ];
  for (const [from, to, amount, mixed] of mixes) strictEqual(mixHex(from, to, amount), mixed);
});
