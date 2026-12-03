import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { test } from 'node:test';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { renderChangelog } from './changelog.mjs';

test('a changelog groups one range and leaves merge syncs out', () => {
  const cases = [
    {
      name: 'groups conventional commits, keeps unknown subjects, and drops merge syncs',
      since: 'v1.0.0',
      log: [
        'aaa1111\tfeat(ui): add icons',
        'bbb2222\tfix: crash on empty',
        'ccc3333\tfeat(api)!: remove field',
        'ddd4444\tRefs #256',
        'eee5555\tMerge pull request #9 from phodal/feat/icons',
        'fff6666\tmerge(master): update the job layout onto current master',
        'a0a0a0a\twip: scratch',
        '',
      ].join('\n'),
      markdown: [
        'Changes since v1.0.0:',
        '',
        '### Breaking changes',
        '',
        '- **api:** remove field (`ccc3333`)',
        '',
        '### Features',
        '',
        '- **ui:** add icons (`aaa1111`)',
        '',
        '### Fixes',
        '',
        '- crash on empty (`bbb2222`)',
        '',
        '### Other',
        '',
        '- Refs #256 (`ddd4444`)',
        '- wip: scratch (`a0a0a0a`)',
        '',
      ].join('\n'),
    },
    {
      name: 'an empty range still names its base',
      since: 'v0.1.0-dev.20261104',
      log: 'abc1234\tMerge remote-tracking branch \'origin/master\'\n',
      markdown: 'Changes since v0.1.0-dev.20261104:\n\nNo listed changes.\n',
    },
    {
      name: 'a line without a tab is not a commit',
      since: 'v1.0.0',
      log: 'not a commit\n',
      error: /missing a hash and a tab/,
    },
    {
      name: 'a missing base is not a changelog',
      since: '',
      log: 'abc1234\tfix: crash\n',
      error: /previous release tag/,
    },
  ];

  for (const item of cases) {
    if (item.error) {
      assert.throws(() => renderChangelog(item.log, item.since), item.error, item.name);
    } else {
      assert.equal(renderChangelog(item.log, item.since), item.markdown, item.name);
    }
  }
});

test('the changelog CLI waits for an open pipe and decodes split UTF-8 bytes', { timeout: 5_000 }, async t => {
  const program = fileURLToPath(new URL('./changelog.mjs', import.meta.url));
  const child = spawn(process.execPath, [program, '--since', 'v1.0.0']);
  t.after(() => { if (child.exitCode === null) child.kill(); });
  const exited = once(child, 'close');
  let stdout = '', stderr = '';
  child.stdout.setEncoding('utf8').on('data', chunk => { stdout += chunk; });
  child.stderr.setEncoding('utf8').on('data', chunk => { stderr += chunk; });
  child.stdin.on('error', error => { if (error.code !== 'EPIPE') throw error; });

  const head = Buffer.from('abc1234\tfix: 修复发布\n');
  const split = head.indexOf(Buffer.from('修')) + 1;
  child.stdin.write(head.subarray(0, split));
  // Model a producer that pauses before the rest of git's output is available.
  await delay(150);
  child.stdin.end(Buffer.concat([head.subarray(split), Buffer.from('def5678\tfeat: next\n')]));
  const [code, signal] = await exited;
  assert.equal(signal, null);
  assert.equal(code, 0, stderr);
  assert.match(stdout, /Changes since v1\.0\.0:/);
  assert.match(stdout, /修复发布/);
  assert.match(stdout, /next/);
});
