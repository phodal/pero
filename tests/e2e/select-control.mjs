import { expect } from '@playwright/test';

const valuePattern = /^[A-Za-z0-9._:-]+$/;

function triggerFor(scope, label) {
  return scope.getByRole('button', { name: label, exact: true });
}

/** Pero Select is a button that opens a listbox. Options carry their value on data-value. */
export async function chooseSelect(scope, label, value) {
  if (!valuePattern.test(value)) throw new Error(`Refusing to select an unexpected value: ${value}`);
  const trigger = triggerFor(scope, label);
  if (await trigger.getAttribute('aria-expanded') !== 'true') await trigger.click();
  await scope.getByRole('listbox', { name: label, exact: true }).locator(`[role="option"][data-value="${value}"]`).click();
  await expect(trigger).toHaveAttribute('aria-expanded', 'false');
  // Some selections only publish the value after the real backend loads it.
  await expect(trigger).toHaveAttribute('data-value', value);
}

export async function expectSelectOptionCount(scope, label, count) {
  const trigger = triggerFor(scope, label);
  if (await trigger.getAttribute('aria-expanded') !== 'true') await trigger.click();
  const actual = await scope.getByRole('listbox', { name: label, exact: true }).getByRole('option').count();
  if (actual !== count) throw new Error(`${label} lists ${actual} options, expected ${count}`);
}
