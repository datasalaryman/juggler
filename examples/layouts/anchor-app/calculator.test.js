import assert from 'node:assert/strict';
import test from 'node:test';
import { getAddInstruction, getMultiplyInstruction } from './src/generated';
import { simulate } from './src/localnet.js';

test('the local program returns full-width results through the generated client', async () => {
  const inputs = { a: 4294967295, b: 2 };
  assert.equal(await simulate(getAddInstruction(inputs)), 4294967297n);
  assert.equal(await simulate(getMultiplyInstruction(inputs)), 8589934590n);
});
