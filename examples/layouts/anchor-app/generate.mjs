import { mkdirSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';
import { rootNodeFromAnchor } from '@codama/nodes-from-anchor';
import { renderVisitor } from '@codama/renderers-js';
import { createFromRoot } from 'codama';

const program = 'programs/hello-solana';
const programPath = resolve(program);
const output = execFileSync(
  'cargo',
  ['test', '__anchor_private_print_idl', '--features', 'idl-build', '--', '--show-output', '--quiet'],
  {
    cwd: programPath,
    encoding: 'utf8',
    env: {
      ...process.env,
      ANCHOR_IDL_BUILD_NO_DOCS: 'FALSE',
      ANCHOR_IDL_BUILD_PROGRAM_PATH: programPath,
      ANCHOR_IDL_BUILD_RESOLUTION: 'TRUE',
      ANCHOR_IDL_BUILD_SKIP_LINT: 'FALSE',
      RUSTFLAGS: '-A warnings',
    },
    stdio: ['ignore', 'pipe', 'inherit'],
  },
);

const readBlock = name => {
  const match = output.match(new RegExp(`--- IDL begin ${name} ---\\n([\\s\\S]*?)\\n--- IDL end ${name} ---`));
  if (!match) throw new Error(`Cargo did not emit the Anchor IDL ${name} block`);
  return match[1];
};
const idl = JSON.parse(readBlock('program'));
idl.address = output.match(/--- IDL begin address ---\n([^\n]+)/)?.[1].trim();
if (!idl.address) throw new Error('Cargo did not emit the Anchor program address');

mkdirSync('target/idl', { recursive: true });
writeFileSync('target/idl/hello_solana.json', `${JSON.stringify(idl, null, 2)}\n`);
const codama = createFromRoot(rootNodeFromAnchor(idl));
await codama.accept(renderVisitor(process.cwd(), { syncPackageJson: false }));
