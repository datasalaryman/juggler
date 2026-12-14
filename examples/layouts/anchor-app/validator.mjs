import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { payer } from './src/localnet.js';

const { address } = JSON.parse(readFileSync('anchor/target/calculator.json', 'utf8'));
const program = readFileSync('anchor/target/program-path', 'utf8');
execFileSync('solana-test-validator', [
  '--reset', '--ledger', 'anchor/target/calculator-ledger',
  '--bind-address', '127.0.0.1', '--mint', payer,
  '--bpf-program', address, program,
], { stdio: 'inherit' });
