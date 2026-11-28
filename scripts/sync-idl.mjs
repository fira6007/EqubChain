#!/usr/bin/env node
// Copies the Anchor-generated IDL + TS types into app/src/idl (run after `anchor build`).
// Before the program exists, app/src/idl holds the spec-derived IDL written by Member 3 (task S-01).
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const pairs = [
  ['target/idl/equbchain.json', 'app/src/idl/equbchain.json'],
  ['target/types/equbchain.ts', 'app/src/idl/equbchain.ts'],
];
for (const [from, to] of pairs) {
  const src = path.join(root, from);
  if (!fs.existsSync(src)) { console.error(`missing ${from} — run \`anchor build\` first`); process.exit(1); }
  fs.copyFileSync(src, path.join(root, to));
  console.log(`copied ${from} -> ${to}`);
}
