import assert from 'node:assert/strict';
import { test } from 'node:test';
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
