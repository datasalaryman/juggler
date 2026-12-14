import { readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { rootNodeFromAnchor } from '@codama/nodes-from-anchor';
import { renderVisitor } from '@codama/renderers-js';
import { createFromRoot } from 'codama';

const idl = JSON.parse(readFileSync('anchor/target/calculator.json', 'utf8'));
const codama = createFromRoot(rootNodeFromAnchor(idl));
await codama.accept(renderVisitor(process.cwd(), { syncPackageJson: false }));

const assets = process.env.JUGGLER_SBF_OUT_DIR ?? 'anchor/target/deploy';
writeFileSync('anchor/target/program-path', resolve(join(assets, 'calculator.so')));
