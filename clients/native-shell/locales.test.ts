import assert from 'node:assert/strict';
import test from 'node:test';
import en from './locales/en.json' with { type: 'json' };
import zh from './locales/zh.json' with { type: 'json' };

test('mobile catalogs cover the same messages and preserve named values', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  for (const key of Object.keys(en) as (keyof typeof en)[]) {
    assert.ok(zh[key].trim(), key);
    const fields = (text: string) => (text.match(/%\{\w+\}/g) ?? []).sort();
    assert.deepEqual(fields(zh[key]), fields(en[key]), key);
  }
});
