# EqubChain — Implementation Plan

| | |
|---|---|
| **Version** | 1.0 (2026-11-28) |
| **Precedence** | Lowest of the design docs: it sequences work; it never overrides requirements. |
| **Context** | Written mid-hackathon (Dev3pack Global Hackathon, 27–29 Nov 2026; organizers' deadline and criteria are **unpublished** — see OI-1). Task estimates add up to **≈ 36 h of sequential effort for P0** and **≈ 53 h for P0 + P1** (≈ 56 h with P2). The critical path is **≈ 19 h wall-clock** when Tracks A, B and C run in parallel (§6). That is more than most of the remaining hackathon window, so §5 gives **cut lines by hours left** and a **program-first fallback**; decide the cut line at the start (T-001), not at the end. |
| **Estimates** | Hours are for an AI coding agent with a human unblocking keys, wallets, devices and accounts. They are planning numbers, not promises. |

## 1. Working agreement for the agent

1. Read `AGENTS.md` first, then `PRD → SRS → ARCHITECTURE`, then the doc for the area you are touching.
2. Work **task by task in the execution order of §3**. Before each task: read its requirement IDs. After each task: run the listed tests, commit (`type(scope): message`, one task per commit), and append one line to `docs/PROGRESS.md` (`T-0xx done — tests PT-.. green — commit abc123`).
3. Keep two living files: `docs/TOOLCHAIN.md` (exact versions and measured CU numbers) and `docs/OPEN_ISSUES.md` (every doc conflict, assumption, or unverified item; format: id, date, question, decision taken, who must confirm).
4. **Never skip a gate.** A gate is a command sequence that must pass before starting the next phase (§4).
5. If a documented API (Anchor 1.x, wallet-adapter, Supabase Web3, ElevenLabs) behaves differently from this repo's docs, trust the installed package's types and README, make the smallest adaptation, and record it in `OPEN_ISSUES.md`. Do not redesign.
6. Parallel tracks are allowed once T-010 is merged: **Track A** program (T-01x–T-02x), **Track B** SDK + UI (T-03x, T-05x), **Track C** Supabase + server (T-04x). Tracks integrate at gates B and C.

## 2. Minimum Demoable Slice (MDS)

`create (demo preset) → 3 demo wallets join (faucet) → 3 contributions → Reveal winner → winner paid → Verify page ✓` on devnet, on a phone-sized viewport, in under 2 minutes. Everything else is additive. **If time is short, protect the MDS and cut everything else.**

## 3. Task list and execution order

Priority P0/P1/P2 as in the SRS. "Done when" uses test IDs from `TESTING_SPEC.md` §3.

### Phase 0 — Foundations (≈ 2.5 h)

| ID | Task | Pri | Est | Depends | Done when |
|---|---|---|---|---|---|
| T-001 | Verify toolchain (`anchor --version`, `solana --version`, `rustc --version`, `node -v`, `pnpm -v`, `avm list`); scaffold with `anchor init` using the **LiteSVM test template**; rename program to `equbchain`; add Cargo feature `demo`; add `rust-toolchain.toml`; record versions in `docs/TOOLCHAIN.md` | P0 | 0.7 | — | `anchor build` succeeds; `cargo test` runs the template test |
| T-002 | Scaffold `app/` (Next.js App Router, TypeScript strict, Tailwind) in a pnpm workspace; install **pinned** deps: `@anchor-lang/core`, `@solana/web3.js@^1.98.4`, wallet-adapter packages, `@solana-mobile/wallet-standard-mobile`, `@noble/hashes`, `zod`, `@supabase/supabase-js`, TanStack Query, Vitest, Playwright; scripts: `lint`, `typecheck`, `test`, `build`, `sync:idl`; copy `.env.example` from ARCHITECTURE §8 | P0 | 0.8 | T-001 | `pnpm -C app build` and `pnpm -C app test` pass; no `@solana/kit` or web3.js v3 in the lockfile |
| T-003 | Create keypairs (deploy authority, faucet, keeper) **devnet-only**, fund via devnet airdrop/faucet, store only in local `.env.local` and the deploy platform's secrets | P0 | 0.3 | T-001 | `solana balance` ≥ 5 SOL each |
| T-004 | Copy `scripts/golden-vectors.json` (provided with the docs); write `constants.rs`/`constants.ts` exactly per SRS §1.2 | P0 | 0.3 | T-001, T-002 | file exists; constants compile |
| T-005 | CI: GitHub Actions with jobs `rust` (fmt, clippy `-D warnings`, test), `ts` (lint, typecheck, vitest), `build` | P1 | 0.4 | T-002 | CI green on `main` |

### Phase 1 — Program (Track A)

| ID | Task | Pri | Est | Depends | Done when |
|---|---|---|---|---|---|
| T-010 | Types only: `state/*` (accounts + enums as `u8` repr), `errors.rs` (30 errors in SRS §9 order), `events.rs` (15), `constants.rs`, `masks.rs`; `lib.rs` with all 13 instruction stubs returning `Ok(())` | P0 | 1.0 | T-004 | `anchor build` OK; IDL lists 13 instructions; **PT-21** (sizes 232/95/182/81) green; IDL copied by `pnpm sync:idl` (unblocks Track B) |
| T-011 | `draw.rs`: `derive_randomness`, `nth_set_bit`, `select_winner`, `find_entropy` (raw SlotHashes parser) | P0 | 0.8 | T-010 | **UT-01, UT-03** green (golden vectors V1–V6) |
| T-012 | `create_circle` (+ vault init, validation FR-CIR-02, `metadata_hash`, event) | P0 | 0.8 | T-010 | **PT-01, PT-02** |
| T-013 | `join_circle` (seat assignment, bond transfer, token-account validation, `Option<Invite>`) | P0 | 1.0 | T-012 | **PT-03, PT-04** |
| T-014 | `activate_circle` (round 1 creation) | P0 | 0.5 | T-013 | **PT-05** |
| T-015 | `contribute` | P0 | 0.7 | T-014 | **PT-06** |
| T-016 | `request_draw` (lottery commit + deterministic Sole/Rotation) and `settle_draw` (raw SlotHashes, window checks), shared `finish_draw` | P0 | 1.5 | T-011, T-015 | **PT-07, PT-10** |
| T-017 | `payout` (transfer_checked, completion rule) and `open_next_round` (timing rule ERR-27) | P0 | 1.2 | T-016 | **PT-09, PT-18** |
| T-018 | `claim_bond` | P0 | 0.5 | T-017 | claim part of **PT-17** |
| T-019 | **Lifecycle tests with invariant checker** (N=3 Lottery bond>0; N=3 Rotation bond=0) | P0 | 1.0 | T-018 | **PT-11, PT-12** — **Gate A** |
| T-020 | `leave_circle`, `cancel_circle`, `create_invite` | P1 | 1.0 | T-019 | rest of **PT-17**, invite cases in **PT-04** |
| T-021 | `cover_missed` + default + last-eligible rule + ascending order | P1 | 1.5 | T-019 | **PT-13, PT-14** |
| T-022 | Draw expiry, re-request, attempt cap → `Fallback` | P1 | 0.7 | T-019 | **PT-08** |
| T-023 | Security negatives, permissionless proof, events assertions, CU measurement, ERR coverage matrix | P1 | 1.2 | T-021 | **PT-15, PT-16, PT-19, PT-20, PT-22** |
| T-024 | Build for devnet (production features: `demo` **on** for the demo deployment, documented), `anchor keys sync`, deploy, `pnpm sync:idl`; script `pnpm smoke:devnet` runs a full N=3 lifecycle with keypairs and prints signatures | P0 | 1.0 | T-019 | smoke script finishes; explorer links recorded in `docs/PROGRESS.md` |

### Phase 2 — SDK and wallets (Track B)

| ID | Task | Pri | Est | Depends | Done when |
|---|---|---|---|---|---|
| T-030 | `constants`, `pda`, `masks`, `accounts` (fetch + decode + enum mapping + memcmp offsets 9/11/41), `errors`, `format` | P0 | 1.2 | T-010 | **UT-05, UT-06, UT-10** |
| T-031 | `ix.ts` (13 builders) and `bundles.ts` (B1–B5, `sendBundle`, simulation for B3) | P0 | 1.8 | T-030, T-016 | integration run against devnet/local validator via script |
| T-032 | `draw.ts` (`deriveRandomness`, `nthSetBit`, `selectWinner`, `verifyRound`) and `safety.ts` | P0 | 1.0 | T-004 | **UT-02, UT-03, UT-04, UT-11** |
| T-033 | Wallet stack: provider, Wallet Standard, `registerMwa` (client-only), **Demo Wallets** adapter, cluster guard; `/api/faucet`; `scripts/create-test-mint.ts` | P0 | 1.5 | T-002, T-003 | **AT-04**; demo wallet signs a transaction in the browser |
| T-034 | SDK integration script: full lifecycle through `ix/bundles` on devnet | P0 | 0.8 | T-024, T-031 | prints winner, verifies with `verifyRound` — **Gate B** |

### Phase 3 — Supabase and server (Track C)

| ID | Task | Pri | Est | Depends | Done when |
|---|---|---|---|---|---|
| T-040 | Apply `0001_init.sql` locally and to the cloud project; generate types; Realtime on | P1 | 0.6 | T-002 | **DT-02, DT-03** |
| T-041 | **Spike (≤ 45 min): Supabase Web3 sign-in** — call `signInWithWeb3` with a Wallet Standard wallet; find where the wallet address lives (user, identity, JWT); decide whether `current_wallet()` can use a claim; implement `/api/profile` with signed-nonce binding regardless; record result in `OPEN_ISSUES.md` OI-2 | P1 | 0.8 | T-040, T-033 | **AT-07**; sign-in works from the UI |
| T-042 | Shared server utilities: `env.ts` (zod), `ratelimit.ts` (`rate_limit_hit`), RPC factory, structured logger | P1 | 0.5 | T-040 | unit tests |
| T-043 | `/api/ingest` (verification algorithm, event decoding, state upsert, metadata check) | P1 | 1.8 | T-042, T-024 | **AT-01**, **DT-01** |
| T-044 | `/api/keeper/tick` and `/api/keeper/crank` | P1 | 1.5 | T-043 | **AT-02, AT-03** |
| T-045 | `/api/invites` + `/j/[code]` resolution | P1 | 0.7 | T-042 | **AT-06** |
| T-046 | Cron (Supabase `pg_cron` + `pg_net`, GitHub Actions fallback) | P1 | 0.4 | T-044 | tick runs every minute in staging |

### Phase 4 — UI vertical slice (Track B; start after T-031 for real data, earlier with mocks)

| ID | Task | Pri | Est | Depends | Done when |
|---|---|---|---|---|---|
| T-050 | App shell: layout, tokens, top bar, bottom tabs, banners (test tokens, demo wallets, cluster guard), `WalletButton`, `TxButton`, `useTx`, toasts, `en.json` skeleton | P0 | 1.5 | T-033 | **UT-09**; **ET-03** |
| T-051 | Home: My Equbs (RPC mode via memberships), Open Equbs, How it works | P0 | 1.0 | T-050, T-030 | manual check, empty/error states |
| T-052 | Create wizard (4 steps), `SafetyMeter`, `ExposureTable`, Demo preset, metadata hash, B1 | P0 | 2.0 | T-050, T-031, T-032 | **ET-01** (create part) |
| T-053 | Circle page, Forming state: rules, safety, consent gate, join (+B2), share link, leave/cancel | P0 | 1.5 | T-052 | **ET-02** |
| T-054 | Circle page, Active state: ring, countdown, members, contribute, `primaryAction` matrix, subscriptions | P0 | 2.0 | T-053 | **UT-07**; **ET-01** (pay part) |
| T-055 | Draw ceremony + reveal flow (request → wait → simulate → B3 → success), payout and open-next-round buttons, expiry handling | P0 | 2.0 | T-054 | **ET-01** (draw part) |
| T-056 | Verify page (chain-only) with checks, inputs, receipt copy | P0 | 1.2 | T-032, T-050 | **UT-11**, **ET-04** |
| T-057 | Completed/Cancelled screen + claim bond | P0 | 0.6 | T-055 | **ET-01** (claim part) |
| T-058 | Quick demo (one-tap circle + other demo wallets join), wallet switcher, faucet UI | P0 | 1.0 | T-055, T-033 | **MT-02** first rehearsal |
| T-059 | Playwright E2E: happy path (demo wallets), consent, cluster guard, verify | P0 | 1.0 | T-058 | **ET-01..04** — **Gate C** |

### Phase 5 — Product depth (cut first)

| ID | Task | Pri | Est | Depends | Done when |
|---|---|---|---|---|---|
| T-070 | Supabase reads + Realtime in UI (lists, feed), with RPC fallback; names via `metadata_hash` check | P1 | 1.5 | T-043, T-054 | feed updates live; app still works with Supabase off |
| T-071 | Notifications inbox + keeper-generated reminders | P1 | 1.0 | T-044, T-070 | **DT-01** inbox isolation |
| T-072 | `/api/voice` + 🔊 UI + caching; English fallback via `speechSynthesis` | P1 | 1.3 | T-042 | **AT-05**, **MT-04** |
| T-073 | `am.json`, Ethiopic font, language toggle, draft-translation tag | P1 | 1.0 | T-050 | **ET-05**, **MT-03** |
| T-074 | PWA: manifest, icons, service worker (no data caching), Lighthouse ≥ 90 a11y | P1 | 0.8 | T-050 | **ET-06**, **ET-07** |
| T-075 | MWA test on a real Android device; fix flow | P0 | 1.0 | T-054 | **MT-01** (screen recording) |
| T-076 | APK via `solana-mobile webshell` | P2 | 1.5 | T-074, T-075 | installable APK |
| T-077 | VRF adapter spike (ORAO or MagicBlock) on devnet with Anchor 1.x | P2 | 2.0 | T-019 | written report in `OPEN_ISSUES.md` |
| T-078 | Web Push, Ethiopian calendar, Telegram reminders | P2 | — | — | not planned |

### Phase 6 — Demo hardening and submission (**always reserve ≥ 2.5 h**)

| ID | Task | Pri | Est | Depends | Done when |
|---|---|---|---|---|---|
| T-080 | Deploy app to Vercel, set env, point to the final devnet program; smoke test from a phone | P0 | 0.8 | Gate C | production URL works end-to-end |
| T-081 | Rehearse the 2-minute script (PRD §10) three times with timer; record a fallback video; fix top-3 friction points | P0 | 1.0 | T-080 | **MT-02** under 2:00 twice in a row |
| T-082 | README final (setup, run, demo, limitations, regulatory note), screenshots/GIF, repo hygiene (no secrets, license MIT), submission checklist from the organizers' FAQ (OI-1) | P0 | 0.7 | T-081 | checklist ticked |
| T-083 | **Freeze:** tag `v0.1-hackathon`, no new features, final backup of keypairs outside the repo, program ID frozen | P0 | 0.2 | T-082 | tag pushed |

## 4. Gates

| Gate | After | Command sequence (all must pass) | Meaning |
|---|---|---|---|
| **A** | T-019 | `cargo fmt --check && cargo clippy -- -D warnings && cargo test` (all PT-01..PT-18 implemented so far) | On-chain P0 loop is correct and invariant-checked |
| **B** | T-034 | `pnpm -C app test` (UT-*) and `pnpm smoke:sdk` on devnet | SDK and verifier match the program |
| **C** | T-059 | `pnpm -C app build && pnpm -C app e2e` | The MDS works in the browser |
| **D** | T-081 | Manual rehearsal under 2:00 twice; fallback video recorded | Ready to present |

Tag each passed gate (`gate-a`, …) so a safe rollback point always exists.

## 5. Cut lines (use remaining hours, not a calendar)

"Hours left" means **sequential effort** in the units of the **Est** column. Set sums (dependency closure included) are computed from the §3 tables; two parallel tracks bring wall-clock closer to the critical path (§6), not below it. Choose the row once, at T-001, then re-check at every gate.

| Hours left | Do (cumulative effort) | Cut |
|---|---|---|
| ≥ 53 | All P0 + P1 (**≈ 52.6 h**; P2 only if time remains) | — |
| 43–53 | All P0 + `leave/cancel` (T-020), `cover_missed` (T-021), Supabase mirror minimal (T-040, T-042, T-043), voice (T-072), PWA (T-074) (**≈ 43.4 h**) | Invites, keeper cron, notifications, Realtime, Amharic UI strings (keep Amharic **voice** only if T-072 done), T-023 hardening beyond what T-019 already covers |
| 36–43 | **P0 only** (**≈ 35.9 h**): T-001…T-004, T-010…T-019, T-024, T-030…T-034, T-050…T-059, T-075, T-080…T-083 | All of Phase 3 and 5 except T-075; `cover_missed`; i18n; PWA |
| 32–36 | **Minimum Demoable Slice (≈ 32.3 h)**: T-001…T-004, T-010…T-019, T-024, T-030…T-034, T-050, T-052…T-056, T-058, T-080…T-083 | Home tab polish (T-051), completed screen (T-057), E2E (T-059), real-device MWA (T-075), everything in Phases 3 and 5 |
| 12–32 | **Program-first fallback (≈ 16.9 h)**: T-001…T-004, T-010…T-019, T-024, T-030…T-032, T-034, plus one hand-built demo page (create → join → pay → reveal → verify) that reuses the SDK; wallet stack T-033 only if time remains | The full UI shell, Supabase, voice, PWA; use the recorded video as backup |
| < 12 | Deploy the program loop (**≈ 12.1 h** to T-024), or, with less, run only T-010…T-017 locally; show `pnpm smoke:devnet` output, the explorer links and the Verify logic via a script; present the design docs and the rehearsed pitch | UI of any kind |

## 6. Dependency graph (critical path)

```mermaid
flowchart LR
  T001 --> T010 --> T011 --> T016
  T010 --> T012 --> T013 --> T014 --> T015 --> T016 --> T017 --> T018 --> T019 --> T024
  T010 --> T030 --> T031 --> T034
  T024 --> T034
  T002 --> T033 --> T050 --> T052 --> T053 --> T054 --> T055 --> T058 --> T059 --> T080 --> T081 --> T083
  T031 --> T052
  T032 --> T056
  T019 --> T020
  T019 --> T021 --> T023
```

Critical path ≈ T-001 → T-010 → T-012…T-019 → T-024 → T-034 → T-052…T-059 → T-080…T-083. Computed from the Est and Depends columns, it is **≈ 18.6 h** wall-clock with unlimited parallel tracks (≈ 17.6 h for the MDS, ≈ 11.8 h for the program-first fallback); with the three tracks of §1 expect something closer to 20–24 h because of hand-offs. Sequential effort is the 36 h (P0) of the header.

## 7. Definition of Done (every task)

1. Code follows `AGENTS.md` conventions; formatted; no `TODO` without an issue id.
2. Requirement IDs touched are listed in the commit body.
3. Listed tests are green locally; new behavior has a test; no test is skipped without an `OPEN_ISSUES.md` entry.
4. No new warnings in `cargo clippy -D warnings`, ESLint or TypeScript strict.
5. No secrets, no `NEXT_PUBLIC_` leak of server variables, no hard-coded addresses outside `constants`/env.
6. `docs/PROGRESS.md` updated.

## 8. Risks specific to the build (and what to do)

| Risk | Signal | Response |
|---|---|---|
| `anchor test`/Surfpool fails or is slow | template tests hang | Use `anchor test --validator legacy` or run `cargo test` directly against LiteSVM (preferred for the inner loop) |
| Anchor 1.x TS API differs from examples | `Program`/`methods` typing errors | Read `@anchor-lang/core` types; keep `accountsStrict`; record deltas in `TOOLCHAIN.md` |
| LiteSVM SlotHashes/Clock helpers differ | `SlotHashUnavailable` in tests | Test harness writes SlotHashes explicitly with `set_sysvar` and sets `Clock` (slot + unix time) together; see TESTING_SPEC §2.2 |
| Devnet RPC rate limits | 429s in demo | Dedicated RPC key; reduce polling to 2 s; keeper `crank` as backup |
| MWA does not connect | no wallet prompt on Android | Update `@solana-mobile/wallet-standard-mobile` (≥ 0.5.1); test in Phantom/Solflare in-app browser; keep recorded video |
| Supabase Web3 claim mismatch | policies deny valid users | `profiles` + signed-nonce binding (T-041); never block core flow |
| ElevenLabs Amharic quality/latency | clip fails or sounds wrong | Pre-generate and cache the 6 demo clips; English fallback |
| Time overrun | Gate slips by > 2 h | Apply §5 cut lines immediately; never cut T-080..T-083 |
