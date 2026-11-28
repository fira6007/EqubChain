#!/usr/bin/env node
// Integration check between Member 1 (program) and Member 3 (SDK): compares the Anchor-generated IDL
// (target/idl/equbchain.json) with the spec IDL the SDK was built against (app/src/idl/equbchain.json).
// Compares instruction names + arg names/types + account names, account type fields, events and errors.
// Usage: node scripts/check-idl.mjs [generated.json] [spec.json]
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const [genPath = 'target/idl/equbchain.json', specPath = 'app/src/idl/equbchain.json'] = process.argv.slice(2);
const load = (p) => JSON.parse(fs.readFileSync(path.resolve(root, p), 'utf8'));
const gen = load(genPath);
const spec = load(specPath);

const norm = (idl) => ({
  instructions: Object.fromEntries((idl.instructions ?? []).map((i) => [i.name, {
    args: (i.args ?? []).map((a) => `${a.name}:${JSON.stringify(a.type)}`),
    accounts: (i.accounts ?? []).map((a) => a.name),
    discriminator: (i.discriminator ?? []).join(','),
  }])),
  types: Object.fromEntries((idl.types ?? []).map((t) => [t.name, JSON.stringify(t.type)])),
  accounts: (idl.accounts ?? []).map((a) => `${a.name}:${(a.discriminator ?? []).join(',')}`).sort(),
  events: (idl.events ?? []).map((e) => `${e.name}:${(e.discriminator ?? []).join(',')}`).sort(),
  errors: (idl.errors ?? []).map((e) => `${e.code}:${e.name}`),
});

const a = norm(gen); const b = norm(spec);
const diffs = [];
const cmp = (label, x, y) => { if (JSON.stringify(x) !== JSON.stringify(y)) diffs.push(`${label}\n  generated: ${JSON.stringify(x)}\n  spec:      ${JSON.stringify(y)}`); };
for (const name of new Set([...Object.keys(a.instructions), ...Object.keys(b.instructions)])) cmp(`instruction ${name}`, a.instructions[name], b.instructions[name]);
for (const name of new Set([...Object.keys(a.types), ...Object.keys(b.types)])) cmp(`type ${name}`, a.types[name], b.types[name]);
cmp('accounts', a.accounts, b.accounts);
cmp('events', a.events, b.events);
cmp('errors', a.errors, b.errors);

if (diffs.length) { console.error(`IDL mismatch (${diffs.length}):\n` + diffs.join('\n')); process.exit(1); }
console.log('IDL OK: generated program interface matches the spec IDL used by the SDK');
