import { execFileSync } from 'node:child_process';
import { cpSync, statSync } from 'node:fs';
import { join } from 'node:path';

const managers = ['npm', 'pnpm', 'yarn', 'bun'];
const selected = process.argv.slice(2);
for (const manager of selected.length ? selected : managers) {
  if (!managers.includes(manager)) throw new Error(`Unknown manager: ${manager}`);
  console.log(`\nBuilding Hello Solana with ${manager}`);
  const cwd = join(import.meta.dirname, 'workspaces', manager);
  cpSync(join(import.meta.dirname, 'hello-solana'), cwd, { recursive: true });
  const options = { cwd, stdio: 'inherit' };
  execFileSync(manager, ['install'], options);
  execFileSync('cargo', ['run', '--manifest-path', '../../../Cargo.toml', '--', 'build'], {
    ...options,
    env: { ...process.env, EXPECTED_MANAGER: manager },
  });
  if (!statSync(join(cwd, 'dist/index.html')).size) throw new Error('Empty Vite output');
}
