import { readFileSync } from 'node:fs';
import { basename, join } from 'node:path';
import { createRequire } from 'node:module';

export default ({ command }) => {
  if (command !== 'build') return {};
  const { JUGGLER_SBF_OUT_DIR, npm_config_user_agent } = process.env;
  const manager = basename(process.cwd());
  if (!npm_config_user_agent?.startsWith(`${manager}/`)) {
    throw new Error(`Expected ${manager}, got ${npm_config_user_agent}`);
  }
  const file = join(JUGGLER_SBF_OUT_DIR, 'hello_solana-keypair.json');
  const keypair = JSON.parse(readFileSync(file, 'utf8'));
  if (keypair.length !== 64) throw new Error('Invalid program keypair');
  // Only the public half belongs in the browser bundle.
  const require = createRequire(join(process.cwd(), 'package.json'));
  const address = require('@solana/kit').getBase58Decoder().decode(Uint8Array.from(keypair.slice(32)));
  return {
    root: '../hello-solana',
    build: { outDir: join(process.cwd(), 'dist'), emptyOutDir: true },
    resolve: { alias: {
      '@solana/kit': join(process.cwd(), 'node_modules/@solana/kit'),
      '@wallet-standard/app': join(process.cwd(), 'node_modules/@wallet-standard/app'),
    } },
    define: { __HELLO_PROGRAM__: JSON.stringify(address) },
  };
};
