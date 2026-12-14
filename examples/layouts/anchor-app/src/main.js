import { getAddInstruction, getMultiplyInstruction } from './generated';
import { simulate } from './localnet.js';

const form = document.querySelector('form');
const output = form.querySelector('output');
form.onsubmit = async event => {
  event.preventDefault();
  const build = event.submitter.value === 'add' ? getAddInstruction : getMultiplyInstruction;
  const a = form.elements.a.valueAsNumber;
  const b = form.elements.b.valueAsNumber;
  output.value = 'Simulating…';
  for (const button of form.querySelectorAll('button')) button.disabled = true;
  try {
    output.value = `Result: ${await simulate(build({ a, b }))}`;
  } catch (error) {
    output.value = `Check that npm run validator is running.\n${error.message}`;
  } finally {
    for (const button of form.querySelectorAll('button')) button.disabled = false;
  }
};
