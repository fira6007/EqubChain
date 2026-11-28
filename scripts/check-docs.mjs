#!/usr/bin/env node
// EqubChain docs consistency checker. No dependencies. Usage: node scripts/check-docs.mjs
// Verifies links, tables, requirement/task/test IDs, error and instruction names, account sizes,
// rent, golden draw vectors and safety vectors across all documents.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const DOC_NAMES = ['PRD', 'SRS', 'ARCHITECTURE', 'DATABASE_DESIGN', 'API_SPEC', 'UI_UX_SPEC', 'IMPLEMENTATION_PLAN', 'TESTING_SPEC'];
const read = (p) => fs.readFileSync(path.join(root, p), 'utf8');
const docs = Object.fromEntries(DOC_NAMES.map((n) => [n, read(`docs/${n}.md`)]));
const readme = read('README.md');
const agents = read('AGENTS.md');
const golden = JSON.parse(read('scripts/golden-vectors.json'));
const allFiles = { ...docs, README: readme, AGENTS: agents };

let passed = 0;
const failures = [];
function check(name, cond, detail = '') {
  if (cond) passed++;
  else failures.push(`${name}${detail ? ' :: ' + detail : ''}`);
}

// ---------- helpers ----------
const lines = (t) => t.split(/\r?\n/);
function section(text, startRe, endRe) {
  const ls = lines(text);
  const s = ls.findIndex((l) => startRe.test(l));
  if (s < 0) return '';
  let e = ls.length;
  for (let i = s + 1; i < ls.length; i++) if (endRe.test(ls[i])) { e = i; break; }
  return ls.slice(s, e).join('\n');
}
const splitRow = (l) => l.trim().replace(/^\|/, '').replace(/\|$/, '').split(/(?<!\\)\|/).map((c) => c.trim());
const stripTicks = (s) => s.replace(/`/g, '').replace(/\*\*/g, '').trim();

// ---------- 1. fences and tables ----------
for (const [name, text] of Object.entries(allFiles)) {
  const fences = (text.match(/^```/gm) || []).length;
  check(`${name}: balanced code fences`, fences % 2 === 0, `count=${fences}`);
  const mer = [...text.matchAll(/^```mermaid\n([\s\S]*?)^```/gm)];
  for (const m of mer) {
    check(`${name}: mermaid block has a known diagram type`, /^(flowchart|sequenceDiagram|stateDiagram-v2|erDiagram|graph)\b/.test(m[1].trim()), m[1].slice(0, 40));
  }
  // tables: consistent column counts (outside code fences)
  let inFence = false; let header = null; let ncols = 0;
  lines(text).forEach((l, i) => {
    if (/^```/.test(l)) { inFence = !inFence; header = null; return; }
    if (inFence) return;
    if (/^\s*\|/.test(l)) {
      const cells = splitRow(l);
      if (header === null) { header = i; ncols = cells.length; }
      else if (!/^\s*\|?\s*:?-{2,}/.test(l.replace(/\|/g, ' ').trim().length ? l : '') ) {
        if (cells.length !== ncols && !/^[\s|:-]+$/.test(l)) check(`${name}: table row column count`, false, `line ${i + 1} has ${cells.length}, header ${ncols}`);
      }
    } else header = null;
  });
  check(`${name}: no TBD/FIXME placeholders`, !/\b(TBD|FIXME|lorem ipsum)\b/i.test(text));
}

// ---------- 2. relative links ----------
for (const [name, text] of Object.entries(allFiles)) {
  const base = name === 'README' || name === 'AGENTS' ? root : path.join(root, 'docs');
  for (const m of text.matchAll(/\[[^\]]*\]\(([^)]+)\)/g)) {
    const target = m[1].split('#')[0];
    if (!target || /^(https?:|mailto:)/.test(target)) continue;
    check(`${name}: link target exists (${target})`, fs.existsSync(path.resolve(base, target)));
  }
}

// ---------- 3. ID definitions ----------
const defs = { req: new Set(), ERR: new Set(), INV: new Set(), AC: new Set(), BR: new Set(), OI: new Set(), T: new Set(), TEST: new Set(), ADR: new Set(), AR: new Set(), DB: new Set() };
const rowFirst = (text, re) => lines(text).map((l) => { const m = l.match(re); return m ? m[1] : null; }).filter(Boolean);
rowFirst(docs.SRS, /^\|\s*((?:N?FR)-[A-Z0-9]+-\d{2})\s*\|/).forEach((x) => defs.req.add(x));
rowFirst(docs.SRS, /^\|\s*(ERR-\d{2})\s*\|/).forEach((x) => defs.ERR.add(x));
rowFirst(docs.SRS, /^\|\s*(INV-\d{2})\s*\|/).forEach((x) => defs.INV.add(x));
rowFirst(docs.SRS, /^\|\s*(AC-\d{2})\s*\|/).forEach((x) => defs.AC.add(x));
rowFirst(docs.SRS, /^\|\s*(BR-\d{2})\s*\|/).forEach((x) => defs.BR.add(x));
rowFirst(docs.SRS, /^\|\s*(OI-\d+)\s*\|/).forEach((x) => defs.OI.add(x));
rowFirst(docs.IMPLEMENTATION_PLAN, /^\|\s*(T-\d{3})\s*\|/).forEach((x) => defs.T.add(x));
rowFirst(docs.TESTING_SPEC, /^\|\s*((?:PT|UT|AT|DT|ET|MT)-\d{2})\s*\|/).forEach((x) => defs.TEST.add(x));
rowFirst(docs.ARCHITECTURE, /^\|\s*(ADR-\d{3})\s*\|/).forEach((x) => defs.ADR.add(x));
rowFirst(docs.ARCHITECTURE, /^\|\s*(AR-\d+)\s*\|/).forEach((x) => defs.AR.add(x));
rowFirst(docs.DATABASE_DESIGN, /^\|\s*(DB-\d+)\s*\|/).forEach((x) => defs.DB.add(x));
check('SRS defines 30 errors', defs.ERR.size === 30, String(defs.ERR.size));
check('SRS defines 15 invariants', defs.INV.size === 15, String(defs.INV.size));
check('SRS defines 25 acceptance criteria', defs.AC.size === 25, String(defs.AC.size));
check('PLAN defines tasks', defs.T.size >= 50, String(defs.T.size));
check('TESTING defines 22 PT', [...defs.TEST].filter((x) => x.startsWith('PT-')).length === 22);

// ---------- 4. ID references ----------
const pad = (n) => String(n).padStart(2, '0');
function expandReqRefs(text) {
  const out = [];
  const re = /\b(N?FR)-([A-Z0-9]+)-(\d{2})(?:\.\.(\d{2}))?((?:(?:\/|,\s*)\d{2}(?!\d))*)/g;
  for (const m of text.matchAll(re)) {
    const [, pre, grp, a, b, rest] = m;
    out.push(`${pre}-${grp}-${a}`);
    if (b) for (let i = +a; i <= +b; i++) out.push(`${pre}-${grp}-${pad(i)}`);
    for (const r of (rest || '').matchAll(/\d{2}/g)) out.push(`${pre}-${grp}-${r[0]}`);
  }
  return out;
}
function expandSimple(text, prefix) {
  const out = [];
  const re = new RegExp(`\\b${prefix}-(\\d{2})(?:\\.\\.(?:${prefix}-)?(\\d{2}))?((?:(?:/|,\\s*)\\d{2}(?!\\d))*)`, 'g');
  for (const m of text.matchAll(re)) {
    const [, a, b, rest] = m;
    out.push(`${prefix}-${a}`);
    if (b) for (let i = +a; i <= +b; i++) out.push(`${prefix}-${pad(i)}`);
    for (const r of (rest || '').matchAll(/\d{2}/g)) out.push(`${prefix}-${r[0]}`);
  }
  return out;
}
for (const [name, text] of Object.entries(allFiles)) {
  const body = text.replace(/```[\s\S]*?```/g, (b) => (/^```(?:rust|sql|ts|bash|python|mermaid)/.test(b) ? b : b)); // keep code: IDs inside comments are references too
  for (const id of new Set(expandReqRefs(body))) check(`${name}: requirement ${id} exists`, defs.req.has(id));
  for (const p of ['ERR', 'INV', 'AC', 'BR']) for (const id of new Set(expandSimple(body, p))) check(`${name}: ${id} exists`, defs[p].has(id));
  for (const m of body.matchAll(/\bOI-(\d+)\b/g)) check(`${name}: OI-${m[1]} exists`, defs.OI.has(`OI-${m[1]}`));
  for (const m of body.matchAll(/\bT-(\d{3})\b/g)) check(`${name}: task T-${m[1]} exists`, defs.T.has(`T-${m[1]}`));
  for (const m of body.matchAll(/\bADR-(\d{3})\b/g)) check(`${name}: ADR-${m[1]} exists`, defs.ADR.has(`ADR-${m[1]}`));
  for (const m of body.matchAll(/\bAR-(\d+)\b/g)) check(`${name}: AR-${m[1]} exists`, defs.AR.has(`AR-${m[1]}`));
  for (const m of body.matchAll(/\bDB-(\d+)\b/g)) check(`${name}: DB-${m[1]} exists`, defs.DB.has(`DB-${m[1]}`));
  for (const m of body.matchAll(/\b(PT|UT|AT|DT|ET|MT)-(\d{2})(?:\.\.(?:\1-)?(\d{2}))?/g)) {
    check(`${name}: test ${m[1]}-${m[2]} exists`, defs.TEST.has(`${m[1]}-${m[2]}`));
    if (m[3]) for (let i = +m[2]; i <= +m[3]; i++) check(`${name}: test ${m[1]}-${pad(i)} exists`, defs.TEST.has(`${m[1]}-${pad(i)}`));
  }
}

// ---------- 5. cross-document section references ----------
const headingNums = {};
for (const n of DOC_NAMES) {
  headingNums[n] = new Set(lines(docs[n]).map((l) => (l.match(/^#{2,4}\s+(\d+(?:\.\d+)*)[.\s]/) || [])[1]).filter(Boolean));
}
for (const [name, text] of Object.entries(allFiles)) {
  for (const m of text.matchAll(/\b(PRD|SRS|ARCHITECTURE|DATABASE_DESIGN|API_SPEC|UI_UX_SPEC|IMPLEMENTATION_PLAN|TESTING_SPEC)(?:\.md)?`?\s*§\s*(\d+(?:\.\d+)?)/g)) {
    check(`${name}: reference ${m[1]} §${m[2]} resolves`, headingNums[m[1]].has(m[2]) || headingNums[m[1]].has(m[2].split('.')[0]) && !m[2].includes('.'), `${m[1]} headings: ${[...headingNums[m[1]]].slice(0, 30).join(',')}`);
  }
  // bare "§n.m" inside a doc refers to the same doc unless prefixed (best-effort: only check docs that cite themselves)
}

// ---------- 6. errors ----------
const srsErr = [...docs.SRS.matchAll(/^\|\s*ERR-(\d{2})\s*\|\s*(\d{4})\s*\|\s*`(\w+)`\s*\|.*\|\s*`(\w+)`\s*\|\s*$/gm)].map((m) => ({ n: +m[1], code: +m[2], name: m[3], key: m[4] }));
check('SRS error table parsed (30)', srsErr.length === 30, String(srsErr.length));
srsErr.forEach((e, i) => { check(`SRS ERR-${pad(e.n)} sequential and code = 6000+n-1`, e.n === i + 1 && e.code === 6000 + i); });
const testErr = [...docs.TESTING_SPEC.matchAll(/^\|\s*(\d{2})\s*\|\s*(\d{4})\s*\|\s*(\w+)\s*\|/gm)].map((m) => ({ n: +m[1], code: +m[2], name: m[3] }));
check('TESTING error matrix has 30 rows', testErr.length === 30, String(testErr.length));
for (const e of srsErr) {
  const t = testErr.find((x) => x.n === e.n);
  check(`TESTING error matrix matches SRS for ERR-${pad(e.n)}`, !!t && t.code === e.code && t.name === e.name, JSON.stringify(t));
  check(`UI_UX error copy exists for ${e.key}`, new RegExp('^\\|\\s*`' + e.key + '`\\s*\\|', 'm').test(docs.UI_UX_SPEC));
}

// ---------- 7. instructions, events, enums ----------
const instrRow = docs.SRS.split('\n').find((l) => l.startsWith('| Instructions (13)'));
const instr = [...instrRow.matchAll(/`([a-z_]+)`/g)].map((m) => m[1]);
check('SRS lists 13 instructions', instr.length === 13, String(instr.length));
const camel = (s) => s.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
for (const i of instr) {
  check(`ARCHITECTURE instruction table has ${i}`, new RegExp('^\\|\\s*`' + i + '`\\s*\\|', 'm').test(docs.ARCHITECTURE));
  check(`API_SPEC has builder for ${i}`, docs.API_SPEC.includes(camel(i) + 'Ix'));
  check(`IMPLEMENTATION_PLAN mentions ${i}`, docs.IMPLEMENTATION_PLAN.includes('`' + i + '`'));
  check(`TESTING_SPEC mentions ${i}`, docs.TESTING_SPEC.includes('`' + i + '`') || docs.TESTING_SPEC.includes(i));
  check(`AGENTS mentions ${i}`, agents.includes(i));
}
const evRow = docs.SRS.split('\n').find((l) => l.startsWith('| Events (15)'));
const events = [...evRow.matchAll(/`([A-Za-z]+)`/g)].map((m) => m[1]);
check('SRS lists 15 events', events.length === 15, String(events.length));
for (const e of events) {
  check(`ARCHITECTURE event table has ${e}`, new RegExp('^\\|\\s*`' + e + '`\\s*\\|', 'm').test(docs.ARCHITECTURE));
  check(`DATABASE activity kind includes ${e}`, docs.DATABASE_DESIGN.includes("'" + e + "'"));
}
const enumRow = docs.SRS.split('\n').find((l) => l.startsWith('| Enums'));
for (const m of enumRow.matchAll(/`(\w+) \{([^}]+)\}`/g)) {
  const vals = m[2].split(',').map((s) => s.trim());
  if (['MemberStatus', 'DrawMode', 'JoinMode', 'DrawMethod', 'CircleStatus', 'RoundStatus'].includes(m[1]))
    for (const v of vals) check(`DATABASE enum ${m[1]} value ${v}`, docs.DATABASE_DESIGN.includes("'" + v + "'"));
}

// ---------- 8. account sizes and rent ----------
const TYPE = { u8: 1, u32: 4, u64: 8, i64: 8, Pubkey: 32, '[u8;32]': 32 };
const archSizes = {};
const circleBlock = section(docs.ARCHITECTURE, /^\*\*`Circle`\*\*/, /^\*\*`Member`\*\*/);
let circleSum = 8;
for (const l of lines(circleBlock)) {
  const c = l.startsWith('|') ? splitRow(l) : null;
  if (c && /^\d+$/.test(c[2])) circleSum += +c[2];
}
archSizes.Circle = circleSum;
function proseSize(label) {
  const m = docs.ARCHITECTURE.match(new RegExp('^\\*\\*`' + label + '`\\*\\*:\\s*(.+)$', 'm'));
  if (!m) return NaN;
  let sum = 8;
  for (const item of m[1].replace(/\.$/, '').split(' · ')) {
    const toks = item.trim().replace(/`/g, '').split(/\s+/);
    const t = TYPE[toks[1]];
    if (t === undefined) return NaN;
    sum += t;
  }
  return sum;
}
archSizes.Member = proseSize('Member'); archSizes.Round = proseSize('Round'); archSizes.Invite = proseSize('Invite'); archSizes.Vault = 165;
for (const [k, v] of Object.entries(golden.accountSizes)) {
  check(`ARCHITECTURE field list sums to ${k} size ${v}`, archSizes[k] === v, `computed ${archSizes[k]}`);
  const sol = (((128 + v) * 6960) / 1e9).toFixed(7);
  check(`ARCHITECTURE rent for ${k} = ${sol}`, docs.ARCHITECTURE.includes(sol));
  check(`TESTING rent for ${k} = ${sol}`, docs.TESTING_SPEC.includes(sol));
  check(`golden rent lamports for ${k}`, golden.rentLamports[k] === (128 + v) * 6960);
}
for (const [k, v] of [['Circle', 232], ['Member', 95], ['Round', 182], ['Invite', 81]]) {
  check(`AGENTS quick reference mentions ${k} ${v}`, agents.includes(`${k} ${v}`));
  check(`TESTING PT-21 mentions ${v}`, docs.TESTING_SPEC.includes(String(v)));
}
const lifeRent = (n) => ((128 + 232) * 6960 + (128 + 165) * 6960 + n * (128 + 95) * 6960 + n * (128 + 182) * 6960) / 1e9;
for (const n of [3, 10, 32]) {
  check(`ARCHITECTURE lifecycle rent N=${n}`, docs.ARCHITECTURE.includes(lifeRent(n).toFixed(5)), lifeRent(n).toFixed(5));
  check(`TESTING lifecycle rent N=${n}`, docs.TESTING_SPEC.includes(lifeRent(n).toFixed(5)));
}

// ---------- 9. constants ----------
const constRows = Object.fromEntries([...docs.SRS.matchAll(/^\|\s*`([A-Z_/ ]+)`\s*\|\s*([^|]+)\|/gm)].map((m) => [m[1].trim(), m[2].trim()]));
check('SRS constants: COMMIT_DELAY_SLOTS = 3', (constRows.COMMIT_DELAY_SLOTS || '').startsWith('3'));
check('SRS constants: SETTLE_WINDOW_SLOTS = 150', (constRows.SETTLE_WINDOW_SLOTS || '').startsWith('150'));
check('SRS constants: MAX_DRAW_ATTEMPTS = 5', (constRows.MAX_DRAW_ATTEMPTS || '').startsWith('5'));
for (const needle of ['COMMIT_DELAY_SLOTS 3', 'SETTLE_WINDOW_SLOTS 150', 'MAX_DRAW_ATTEMPTS 5', 'NO_WINNER 255', 'WEEK_SECS 604800', 'MONTH_SECS 2592000', 'DEMO_MIN_PERIOD_SECS 30'])
  check(`AGENTS constant "${needle}"`, agents.includes(needle));

// ---------- 10. golden draw vectors ----------
const DOMAIN = Buffer.from('EQUBCHAIN:DRAW:V1');
const bytesFrom = (cell) => {
  const rep = cell.match(/`([0-9a-f]{2})`×32/);
  if (rep) return Buffer.alloc(32, parseInt(rep[1], 16));
  const seq = cell.match(/`([0-9a-f]{2}) [0-9a-f]{2} … ([0-9a-f]{2})`/);
  if (seq) { const a = parseInt(seq[1], 16); return Buffer.from(Array.from({ length: 32 }, (_, i) => a + i)); }
  return null;
};
const nthSetBit = (mask, k) => { for (let i = 0n; i < 64n; i++) if ((mask >> i) & 1n) { if (k === 0) return Number(i); k--; } return null; };
const popcnt = (m) => m.toString(2).split('1').length - 1;
const vecRows = lines(docs.TESTING_SPEC).filter((l) => /^\|\s*V\d\s*\|/.test(l));
check('TESTING lists V1..V6', vecRows.length === 6);
for (const r of vecRows) {
  const c = splitRow(r);
  const [id, ent, cir, rnd, elig, rhex, seed, n, k, win] = c;
  const e = bytesFrom(ent); const ci = bytesFrom(cir);
  check(`${id} bytes parse`, !!e && !!ci);
  if (!e || !ci) continue;
  const el = BigInt(elig);
  const eb = Buffer.alloc(8); eb.writeBigUInt64LE(el);
  const h = crypto.createHash('sha256').update(DOMAIN).update(e).update(ci).update(Buffer.from([+rnd])).update(eb).digest();
  const nn = popcnt(el); const kk = Number(h.readBigUInt64LE(0) % BigInt(nn)); const w = nthSetBit(el, kk);
  check(`${id} randomness matches recompute`, stripTicks(rhex) === h.toString('hex'));
  check(`${id} seed/n/k/winner match recompute`, stripTicks(seed) === h.readBigUInt64LE(0).toString() && +n === nn && +k === kk && +stripTicks(win) === w);
  const g = golden.draw.find((x) => x.id === id);
  check(`${id} equals golden-vectors.json`, !!g && g.randomnessHex === h.toString('hex') && g.winnerIndex === w);
}
check('nth_set_bit vector in TESTING (1, 2, 4, 5, 7)', docs.TESTING_SPEC.includes('**1, 2, 4, 5, 7**') && [0, 1, 2, 3, 4].map((k) => nthSetBit(0b10110110n, k)).join(',') === '1,2,4,5,7');

// ---------- 11. safety vectors and exposure ----------
const safety = (n, c, b) => {
  const maxExp = BigInt(n - 1) * c; const pct = Number((1000n * b) / maxExp) / 10;
  const tier = b === 0n ? 'None' : 100n * b >= 50n * maxExp ? 'Strong' : 100n * b >= 20n * maxExp ? 'Moderate' : 'Light';
  return { pot: BigInt(n) * c, maxExp, pct, missed: Number(b / c), tier };
};
const safeSection = section(docs.TESTING_SPEC, /^### 4\.4/, /^### 4\.5/);
const safeRows = lines(safeSection).filter((l) => /^\|\s*\d+\s*\|\s*\d+\s*\|\s*\d+\s*\|/.test(l)).map(splitRow);
check('TESTING safety table has 12 rows', safeRows.length === 12, String(safeRows.length));
for (const r of safeRows) {
  const [n, c, b, pot, maxExp, pct, missed, tier] = r;
  const s = safety(+n, BigInt(c) * 1000000n, BigInt(b) * 1000000n);
  check(`safety N=${n} C=${c} B=${b} matches recompute`, s.pot === BigInt(pot) * 1000000n && s.maxExp === BigInt(maxExp) * 1000000n && s.pct === parseFloat(pct) && s.missed === +missed && s.tier === tier, `${s.pot} ${s.maxExp} ${s.pct} ${s.missed} ${s.tier}`);
  const g = golden.safety.find((x) => x.n === +n && x.contribution === String(BigInt(c) * 1000000n) && x.bond === String(BigInt(b) * 1000000n));
  check(`safety N=${n} C=${c} B=${b} in golden JSON`, !!g && g.tier === tier && g.coveragePct === parseFloat(pct));
}
const expRow = lines(docs.PRD).find((l) => l.startsWith('| Max unpaid exposure (USDC)'));
check('PRD exposure row equals (N-r)*C for N=10, C=20', splitRow(expRow).slice(1).map(Number).join(',') === Array.from({ length: 10 }, (_, i) => (10 - (i + 1)) * 20).join(','));
const expRow2 = lines(docs.TESTING_SPEC).find((l) => l.startsWith('| `(N−r)×C` (USDC)'));
check('TESTING exposure row equals (N-r)*C', splitRow(expRow2).slice(1).map(Number).join(',') === Array.from({ length: 10 }, (_, i) => (10 - (i + 1)) * 20).join(','));

// ---------- 11b. .env.example vs ARCHITECTURE env table ----------
const envSection = section(docs.ARCHITECTURE, /^### Environment variables/, /^## 9\./);
const envDoc = new Set([...envSection.matchAll(/`((?:NEXT_PUBLIC_)?[A-Z][A-Z0-9_]+)`/g)].map((m) => m[1]).filter((v) => v === v.toUpperCase() && !['SERVER', 'CLIENT'].includes(v)));
const envFile = read('.env.example');
const envKeys = new Set(lines(envFile).filter((l) => /^[A-Z][A-Z0-9_]+=/.test(l)).map((l) => l.split('=')[0]));
for (const k of envDoc) check(`.env.example defines ${k}`, envKeys.has(k));
for (const k of envKeys) check(`ARCHITECTURE env table documents ${k}`, envDoc.has(k));
check('.env.example contains no secrets (empty or placeholder values)', !/(sk_|eyJ|[1-9A-HJ-NP-Za-km-z]{60,})/.test(envFile));
check('migration file equals the SQL in DATABASE_DESIGN §4', read('supabase/migrations/0001_init.sql').trim() === (docs.DATABASE_DESIGN.match(/```sql\n([\s\S]*?)```/) || [,''])[1].trim());

// ---------- 12. misc consistency ----------
check('SRS keeps the 25 AC rows referenced by TESTING traceability', [...defs.AC].every((a) => docs.TESTING_SPEC.includes(a + ' ') || docs.TESTING_SPEC.includes(a + '|') || new RegExp(a + '\\b').test(docs.TESTING_SPEC)));
check('PRD points to AGENTS-compatible document precedence', docs.PRD.includes('`SRS.md` > `ARCHITECTURE.md`'));
check('README links to every doc', DOC_NAMES.every((n) => readme.includes(`docs/${n}.md`)));
check('golden-vectors.json domain', golden.drawDomain === 'EQUBCHAIN:DRAW:V1');

// ---------- report ----------
console.log(`docs checked: ${Object.keys(allFiles).length} files, ${passed + failures.length} checks`);
if (failures.length) {
  console.error(`\nFAILED (${failures.length}):`);
  for (const f of failures) console.error(' - ' + f);
  process.exit(1);
}
console.log(`PASS: all ${passed} checks passed`);
