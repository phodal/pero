// One public contract corpus, shared with the Rust observation-admission tests.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import Ajv2020 from 'ajv/dist/2020.js';
import actionSchema from '../../protocol/generated/computer-action.schema.json' with { type: 'json' };
import requestSchema from '../../protocol/generated/computer-request.schema.json' with { type: 'json' };
import observationSchema from '../../protocol/generated/computer-observation.schema.json' with { type: 'json' };

const fixture = JSON.parse(readFileSync(new URL('./computer-use.json', import.meta.url), 'utf8'));
const ajv = new Ajv2020({ allErrors: true, strict: true });
ajv.addSchema(actionSchema).addSchema(observationSchema).addSchema(requestSchema);
const validate = (type, value) => {
  const schema = [actionSchema, observationSchema, requestSchema].find(schema => schema.$defs[type]);
  assert.ok(schema, `No public schema for ${type}`);
  const check = ajv.getSchema(`${schema.$id}#/$defs/${type}`);
  return { valid: check(value), errors: ajv.errorsText(check.errors) };
};
for (const [type, values] of [
  ['ComputerCapabilities', [fixture.capabilities]],
  ['ComputerTarget', [fixture.target]],
  ['ComputerObservation', [fixture.observation]],
  ['ComputerAction', fixture.actions],
  ['ComputerActionReceipt', fixture.receipts],
]) {
  for (const value of values) {
    const result = validate(type, value);
    assert.ok(result.valid, `${type}: ${result.errors}`);
  }
}
for (const { name, type, value } of fixture.invalid) {
  assert.equal(validate(type, value).valid, false, name);
}
console.log('Computer Use v1 shared contract corpus passed.');

for (const request of [
  { operation: 'open', application: { kind: 'bundle_id', bundle_id: 'dev.pero.example' } },
  { operation: 'observe', target: fixture.target.reference, options: { want_image: false, max_nodes: 1, max_depth: 1, root: { observation_id: 'observation-1', element_id: 'editor' } } },
  { operation: 'observe', target: fixture.target.reference, options: { include_containers: true, since_observation_id: 'observation-1' } },
  { operation: 'observe', target: fixture.target.reference, options: { disable_diffing: true } },
  { operation: 'screenshot', target: fixture.target.reference },
  { operation: 'screenshot', target: fixture.target.reference, annotated: true },
  { operation: 'observe', target: fixture.target.reference, options: { annotated: true } },
  { operation: 'screenshot', target: fixture.target.reference, recognize_text: true },
  { operation: 'read_ocr', screenshot_id: 'screenshot-1' },
]) assert.ok(validate('ComputerRequest', request).valid);
for (const options of [{ max_nodes: 0 }, { max_nodes: 4097 }, { max_depth: 65 }, { want_image: 'false' }, { annotated: 'true' }, { root: { element_id: 'editor' } }]) {
  assert.equal(validate('ComputerRequest', { operation: 'observe', target: fixture.target.reference, options }).valid, false);
}

assert.equal(validate('ComputerRequest', { operation: 'targets', allowed_applications: ['dev.pero.fixture'] }).valid, false);
assert.ok(validate('ComputerWorkerRequest', {
  id: 'internal', thread: 'session', request: { operation: 'targets' },
  allowed_applications: ['dev.pero.fixture'],
}).valid);
for (const request of [
  { operation: 'appshot', foreground_pid: 42 },
  { operation: 'preview_frame', target: fixture.target.reference },
]) {
  assert.equal(validate('ComputerRequest', request).valid, false);
  assert.ok(validate('ComputerWorkerRequest', { id: 'internal', thread: 'local', request }).valid);
}
