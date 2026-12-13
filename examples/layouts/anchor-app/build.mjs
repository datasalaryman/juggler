import { mkdirSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const assets = process.env.JUGGLER_SBF_OUT_DIR;
const program = statSync(join(assets, 'noop.so'));
const message = `Hello Solana: ${program.size} bytes`;
mkdirSync('dist', { recursive: true });
writeFileSync('dist/index.html', `<!doctype html><h1>${message}</h1>\n`);
