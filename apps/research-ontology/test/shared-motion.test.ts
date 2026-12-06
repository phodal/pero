import { deepStrictEqual, ok, strictEqual } from 'node:assert';
import { test } from 'node:test';
import {
  clip, flightDone, flightFrame, launch, lerpShape, maxWait, onStage, stepFlight, type Flight, type Rect, type Shape, type Target,
} from '../ui-src/shared-motion.ts';

const stage: Rect = {x: 0, y: 0, width: 1000, height: 700};
const tag: Shape = {x: 400, y: 300, width: 120, height: 30, font: 12, chrome: 1};
const title: Shape = {x: 300, y: 80, width: 180, height: 24, font: 20, chrome: 0};
const at = (shape: Shape): Target => ({shape, stage});

/** Flies for `seconds` at `hz`, asking `target` for the far end at each frame's elapsed time. */
function fly(flight: Flight, target: (time: number) => Target, hz: number, seconds: number) {
  const poses = [flight];
  for (let index = 1; index <= Math.round(seconds * hz); index += 1) poses.push(stepFlight(poses.at(-1)!, target(index / hz), 1 / hz));
  return poses;
}

test('a flight waits for its far end to render, then springs onto it and lands, at any frame rate', () => {
  const waiting = fly(launch(tag), () => undefined, 60, 0.3);
  ok(waiting.every(pose => pose.landing === 'pending'), 'it holds while the page is still loading');
  deepStrictEqual(flightFrame(waiting.at(-1)!), {shape: tag, opacity: 1}, 'and holds at the tag');
  const poses = fly(waiting.at(-1)!, () => at(title), 60, 1.5);
  strictEqual(poses[1].landing, 'fly');
  ok(flightDone(poses.at(-1)!));
  deepStrictEqual(flightFrame(poses.at(-1)!).shape.font.toFixed(3), '20.000');
  const lefts = poses.map(pose => flightFrame(pose).shape.x);
  ok(Math.min(...lefts) < title.x && Math.min(...lefts) > title.x - 5, `one spring, a hair of overshoot: ${Math.min(...lefts)}`);
  ok(!flightDone(poses[6]));
  const ends = [30, 60, 144].map(hz => flightFrame(fly(stepFlight(launch(tag), at(title), 0), () => at(title), hz, 0.5).at(-1)!).shape.x);
  ok(Math.max(...ends) - Math.min(...ends) < 1e-9, JSON.stringify(ends));
  ok(flightFrame(stepFlight(launch(tag), at(title), 3)).shape.x > title.x + 40, 'a stalled frame advances one capped step');
});

test('a flight lands on its far end where it is now, and fades in place when there is nowhere to land', () => {
  const moved: Shape = {...tag, x: 600, y: 420};
  const tracked = fly(launch(title), time => at(time < 0.2 ? tag : moved), 60, 1.5);
  const landed = flightFrame(tracked.at(-1)!).shape;
  ok((['x', 'y', 'width', 'height', 'font'] as const).every(side => Math.abs(landed[side] - moved[side]) < 1e-3), `a pan mid-flight is followed: ${JSON.stringify(landed)}`);

  const offstage: Shape = {...tag, x: 1400};
  const rows: [string, (time: number) => Target][] = [
    ['the tag is gone', () => null],
    ['the tag is panned out of view', () => at(offstage)],
    ['the page never renders', () => undefined],
  ];
  for (const [name, target] of rows) {
    const poses = fly(launch(title), target, 60, 2);
    ok(poses.slice(1).every(pose => pose.landing === 'fade' || pose.landing === 'pending'), name);
    ok(poses.slice(1).every(pose => flightFrame(pose).shape === title), `${name}: it dissolves where it started`);
    ok(flightDone(poses.at(-1)!) && flightFrame(poses.at(-1)!).opacity < 0.01, name);
  }
  const late = fly(launch(title), () => undefined, 60, maxWait + 0.05);
  strictEqual(late.at(-1)!.landing, 'fade', 'a far end slower than maxWait is not waited for');
  strictEqual(stepFlight(launch(title), undefined, maxWait + 0.1).landing, 'fade', 'one stalled frame longer than maxWait has waited it out');
  strictEqual(stepFlight(launch(title), undefined, maxWait - 0.1).landing, 'pending');

  const gone: [string, Target][] = [['gone', null], ['panned out of view', at(offstage)], ['no longer rendered (its graph unmounted)', undefined]];
  for (const [name, after] of gone) {
    const lost = fly(launch(tag), time => time < 0.15 ? at(title) : after, 60, 2);
    const turn = lost.findIndex(pose => pose.landing === 'fade');
    ok(turn > 1 && lost.slice(1, turn).every(pose => pose.landing === 'fly'), `${name}: it was flying`);
    const before = flightFrame(lost[turn - 1]).shape, faded = flightFrame(lost[turn]).shape;
    ok(Math.abs(before.x - faded.x) < 25 && faded.x !== tag.x, `${name}: the fade starts from where the ghost had got to, not from the tag`);
    ok(lost.slice(turn).every(pose => pose.landing === 'fade' && flightFrame(pose).shape === faded), `${name}: and stays there`);
    ok(flightDone(lost.at(-1)!) && flightFrame(lost.at(-1)!).opacity < 0.01, name);
  }
});

test('stage, clip and blend keep a ghost inside sensible bounds', () => {
  ok(onStage(tag, stage));
  ok(!onStage({...tag, x: -100}, stage), 'centre off the left edge');
  ok(onStage({...tag, x: -50}, stage), 'centre still on stage');
  deepStrictEqual(clip({x: -10, y: 690, width: 40, height: 40}, stage), {x: 0, y: 690, width: 30, height: 10});
  deepStrictEqual(clip({x: 1200, y: 0, width: 40, height: 40}, stage), {x: 1200, y: 0, width: 0, height: 40});
  deepStrictEqual(lerpShape(tag, title, 0.5), {x: 350, y: 190, width: 150, height: 27, font: 16, chrome: 0.5});
  deepStrictEqual(lerpShape(tag, title, 1.1).chrome, 0, 'the overshoot does not take the pill below nothing');
  ok(lerpShape({...tag, width: 2, font: 1}, {...title, width: 0, font: 1}, 1.5).width >= 0);
});
