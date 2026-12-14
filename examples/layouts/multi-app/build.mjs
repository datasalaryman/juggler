import { mkdirSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const { JUGGLER_SBF_OUT_DIR, npm_package_name } = process.env;
const programs = process.env.JUGGLER_PROGRAMS.split(',').map(name => {
  const { size } = statSync(join(JUGGLER_SBF_OUT_DIR, `${name}.so`));
  return `<p>${name}: ${size} bytes</p>`;
});
mkdirSync('dist', { recursive: true });
writeFileSync('dist/index.html', `<!doctype html><h1>${npm_package_name}</h1>${programs.join('')}\n`);
