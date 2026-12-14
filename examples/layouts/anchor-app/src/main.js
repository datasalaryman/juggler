import { getHelloInstruction } from './generated';

const instruction = getHelloInstruction();
document.querySelector('code').textContent = instruction.programAddress;
