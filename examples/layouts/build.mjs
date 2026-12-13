import { mkdirSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const assets = process.env.JUGGLER_SBF_OUT_DIR;
let message = 'Hello web';
if (process.argv[2] === 'noop') {
  const program = statSync(join(assets, 'noop.so'));
  message = `Hello Solana: ${program.size} bytes`;
} else if (assets !== undefined) {
  throw new Error('Unexpected program assets for a web-only app');
}
mkdirSync('dist', { recursive: true });
writeFileSync('dist/index.html', `<!doctype html><h1>${message}</h1>\n`);
