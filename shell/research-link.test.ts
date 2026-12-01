import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Detail } from './app-host.ts';
import { openResearchLink, parseResearchLink, researchLinkURL, type ResearchLink } from './research-link.ts';

const origin = 'https://research.example';
const project = '电池 Lab';
const paper = { origin, project, kind: 'paper', id: 'rev_fixed', revision: 'a'.repeat(64) } as const;
const run = { origin, project, kind: 'run', task: 'task_1', id: 'run_1', generation: 2 } as const;

test('links preserve the exact shared object and reject other URI data', () => {
  for (const link of [paper, run]) assert.deepEqual(parseResearchLink(researchLinkURL(link)), link);
  for (const invalid of [
    researchLinkURL(run) + '?token=secret',
    researchLinkURL(paper) + '#note',
    researchLinkURL({ ...run, origin: 'https://person:password@research.example' }),
    researchLinkURL({ ...paper, id: '../private' }),
    researchLinkURL({ ...paper, revision: 'latest' }),
    researchLinkURL({ ...run, generation: 0 }),
    researchLinkURL(run).replace('pero-research://open/', 'https://open/'),
  ]) assert.throws(() => parseResearchLink(invalid));
});

test('an incoming run must match the connected account, returned project and exact execution', async () => {
  const detail = { task: { id: run.task, project_id: project }, run: { id: run.id, task_id: run.task, generation: 2 } } as Detail;
  const host = {
    origin, projects: [project], task: async () => detail,
    readPaper: async () => { throw new Error('revoked'); },
  };
  assert.deepEqual(await openResearchLink(host, run), { kind: 'run', project, detail });
  for (const link of [{ ...run, origin: 'https://another.example' }, { ...run, project: 'another' }]) {
    await assert.rejects(openResearchLink({ ...host, task: () => assert.fail('foreign location must not be fetched') }, link));
  }
  const mismatches: ResearchLink[] = [{ ...run, task: 'another-task' }, { ...run, id: 'another-run' }, { ...run, generation: 3 }];
  for (const link of mismatches) await assert.rejects(openResearchLink(host, link), /unavailable/);
  await assert.rejects(openResearchLink({ ...host, projects: [project, 'other'] }, { ...run, project: 'other' }), /unavailable/);
  await assert.rejects(openResearchLink(host, paper), /revoked/);
});
