import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import YAML from 'yaml';
import { acceptanceScope } from './acceptance-scope.mjs';

test('acceptance suites preserve their independent PR path scopes', () => {
  const cases = [
    ['README.md', []],
    ['server/internal/httpapi/routes.go', ['sandbox']],
    ['crates/pero-runtime/src/lib.rs', ['sandbox']],
    ['crates/pero-runtime/src/apps/docling_runtime.rs', ['sandbox', 'docling']],
    ['apps/paper-agent/backend/paper_agent/docling.py', ['docling']],
    ['apps/paper-agent/backend/paper_agent/numeric_result.py', ['docling']],
    ['apps/paper-agent/test/fixtures/pdf-corpus-v1.json', ['docling']],
    ['apps/paper-agent/README.md', []],
    ['packages/app-sdk/src/index.ts', []],
    ['packages/source-extraction/src/index.ts', ['docling']],
    ['tests/e2e/paper-fisher-browser.mjs', []],
    ['.github/workflows/acceptance.yml', ['sandbox', 'docling']],
    ['scripts/ci/acceptance-scope.mjs', ['sandbox', 'docling']],
    ['scripts/ci/workflow-scope.mjs', ['sandbox', 'docling']],
  ];
  for (const [file, suites] of cases) {
    const result = acceptanceScope([file]);
    assert.deepEqual(Object.keys(result).filter(key => result[key]), suites, file);
  }
  assert.deepEqual(acceptanceScope([]), { sandbox: false, docling: false });
});

test('acceptance suites are manual and Linux core CI does not download the Fisher scan', () => {
  const workflow = YAML.parse(readFileSync('.github/workflows/acceptance.yml', 'utf8'));
  const ci = YAML.parse(readFileSync('.github/workflows/ci.yml', 'utf8'));
  assert.equal(workflow.on.pull_request, undefined);
  assert.deepEqual(Object.keys(workflow.on), ['workflow_dispatch']);
  assert.equal(workflow.jobs.scope, undefined);
  assert.equal(workflow.jobs.fisher, undefined);
  assert.equal(workflow.jobs.docling.if, "github.event_name == 'workflow_dispatch' && inputs.suite == 'paper-docling-macos' && inputs.allow_official_downloads");
  assert.equal(workflow.jobs.docling.concurrency.group, 'paper-docling-macos-${{ github.event.pull_request.number || github.ref }}');
  assert.equal(workflow.jobs.docling.concurrency['cancel-in-progress'], false);
  assert.equal(ci.jobs.core.steps.some(step => step.id === 'fisher'), false);
  assert.equal(ci.jobs.core.env.FISHER, undefined);
});
