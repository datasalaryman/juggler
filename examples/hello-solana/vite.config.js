import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { getBase58Decoder } from '@solana/kit';
import { defineConfig } from 'vite';

export default defineConfig(({ command }) => {
  if (command !== 'build') return {};
  const { EXPECTED_MANAGER, JUGGLER_SBF_OUT_DIR, npm_config_user_agent } = process.env;
  if (EXPECTED_MANAGER && !npm_config_user_agent?.startsWith(`${EXPECTED_MANAGER}/`)) {
    throw new Error(`Expected ${EXPECTED_MANAGER}, got ${npm_config_user_agent}`);
  }
  const file = join(JUGGLER_SBF_OUT_DIR, 'hello_solana-keypair.json');
  const keypair = JSON.parse(readFileSync(file, 'utf8'));
  if (keypair.length !== 64) throw new Error('Invalid program keypair');
  // Only the public half belongs in the browser bundle.
  const address = getBase58Decoder().decode(Uint8Array.from(keypair.slice(32)));
  return { define: { __HELLO_PROGRAM__: JSON.stringify(address) } };
});
