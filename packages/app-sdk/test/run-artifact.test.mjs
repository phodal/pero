import test from 'node:test';
import assert from 'node:assert/strict';
import { matchRunArtifactLocation, parseRunArtifactLocation, runArtifactLocation } from '../src/host-client/run-artifact.ts';

const digest = 'a'.repeat(64);
const exportDigest = 'b'.repeat(64);
const file = { id: 'actions.json', path: 'output/actions.json', bytes: 0, sha256: digest };
const artifact = { id: 'desktop', run_id: 'run_1', generation: 17, phase: 'committed', files: [file] };

test('a Run file reference records the exact committed file even in a partial export', () => {
  for (const source of [artifact, { ...artifact, outcome: 'partial', manifest_digest: 'sha256:' + exportDigest }]) {
    const locator = runArtifactLocation('https://example.test', 'Research A', source, file);
    const pin = parseRunArtifactLocation(locator);
    assert.deepEqual(matchRunArtifactLocation(locator, pin, [source]), file);
    assert.deepEqual([pin.run, pin.artifact, pin.file, pin.sha256], ['run_1', 'desktop', 'actions.json', digest]);
    for (const mismatch of [{ generation: 18 }, { phase: 'collecting' }, { files: [] }, { manifest_digest: 'c'.repeat(64) },
      { files: [{ ...file, bytes: 2 }] }, { files: [{ ...file, sha256: 'd'.repeat(64) }] }]) {
      assert.throws(() => matchRunArtifactLocation(locator, pin, [{ ...source, ...mismatch }]));
    }
    for (const input of [locator.replace('https:', 'http:'), locator.replace('example.test', 'bearer@example.test'),
      locator.replace('/run_1/', '/%2e%2e/'), locator.replace('#', '?token=secret#'), locator + '&extra=true',
      locator.replace('generation=17', 'generation=0'), locator.replace('sha256=' + digest, 'sha256=bad')]) {
      assert.throws(() => parseRunArtifactLocation(input));
    }
  }
});
