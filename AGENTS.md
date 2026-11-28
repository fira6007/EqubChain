# AGENTS.md — instructions for AI coding agents working on EqubChain

You are building **EqubChain**: a Solana (Anchor) app that runs Ethiopian Equb savings circles with a non-custodial vault, a verifiable draw and instant payouts. The design is **already decided** in `docs/`. Your job is to implement it faithfully, test it, and keep a demoable build at every gate. Do not redesign.

## 1. Read order and precedence

1. `docs/PRD.md` (why) → `docs/SRS.md` (**what; highest authority**) → `docs/ARCHITECTURE.md` (how) → the doc for your area: `DATABASE_DESIGN.md`, `API_SPEC.md`, `UI_UX_SPEC.md` → `docs/IMPLEMENTATION_PLAN.md` (what to do next) → `docs/TESTING_SPEC.md` (how to prove it).
2. **Precedence if documents disagree:** `SRS` > `ARCHITECTURE` > `DATABASE_DESIGN`/`API_SPEC` > `UI_UX_SPEC` > `IMPLEMENTATION_PLAN` > `PRD`. Do not guess: follow the higher document and log the conflict in `docs/OPEN_ISSUES.md`.
3. If a document is silent, choose the **simplest** option consistent with the architecture rules (ARCHITECTURE §0) and log it.
4. Track work in `docs/PROGRESS.md` (one line per finished task), versions and measured compute units in `docs/TOOLCHAIN.md`, and conflicts/assumptions in `docs/OPEN_ISSUES.md`. Create these three files on first use if missing (seed `OPEN_ISSUES.md` with SRS §13).

## 2. Hard rules (never break; ask a human first if you think you must)

**Security and money**
- Devnet only. Never add mainnet code paths, mainnet keys or real-value flows. `NEXT_PUBLIC_ENABLE_MAINNET` stays `false`.
- No custody, no admin: no instruction other than `payout`, `claim_bond`, `leave_circle` moves vault tokens; no pause/upgrade-parameter/override-winner instruction exists or may be added.
- Never commit secrets. Only `.env.example` is tracked. Server-only variables never get the `NEXT_PUBLIC_` prefix; server modules start with `import "server-only"`.
- Never disable RLS, never expose the service-role key to the browser, never write mirror tables from the client.
- Do not claim regulatory approval anywhere (UI, README, pitch). Keep the "Test tokens — no real value" banner.

**Program (Rust/Anchor)**
- Names, seeds, enums, events and error order come from `SRS.md` §1 and §9 **verbatim**. Never reorder enums or errors (codes `6000…6029`).
- Checked arithmetic everywhere; no `unwrap()`/`expect()`/`panic!` in instruction paths; use `require!`/`err!` with `EqubError`.
- Validate every account (owner, seeds + canonical bump, `has_one`, `address`, `token::mint`, `token::authority`). No authority decisions from `remaining_accounts`.
- Classic SPL Token only; use `transfer_checked`; pin the token program type.
- State is bitmaps (`u64`) — **no account per contribution/member-round**. `MAX_MEMBERS = 32`.
- Read `SlotHashes` as **raw account data** (or `PodSlotHashes`), never via `Sysvar::get()`; follow `draw.rs` spec in ARCHITECTURE §5.4.
- Feature `demo` may only relax parameter minimums (`period_secs ≥ 30`). It must not change any other behavior.
- Do not integrate Switchboard (shut down 25 Sep 2026) or any oracle in MVP; VRF is a P2 spike.

**TypeScript/App**
- Pin `@solana/web3.js@^1.98.4` and use `@anchor-lang/core`. **Never install `@solana/kit` or web3.js v3 in `app/`**; never use `@coral-xyz/anchor`.
- `u64` values are `bigint` end to end (amounts, masks, slots). Never convert to `number`. Seats and round numbers are `number`.
- `registerMwa` runs only in a client `useEffect` (never during SSR).
- UI code uses the SDK in `app/src/lib/equb/*` and `app/src/lib/api.ts`; it must not build instructions, derive PDAs or decode accounts itself.
- All user-facing strings go through `t('…')`; no hard-coded English in components; no jargon in `en.json`/`am.json` (see UT-09).
- No `any`, no `dangerouslySetInnerHTML`, no `eval`. Validate all route input with `zod`.

**Process**
- Do not implement **P2** items unless a human asks. Do not add dependencies without a reason noted in the commit body; prefer what is already listed in ARCHITECTURE §3.
- Do not weaken, delete or skip tests to make a build pass. If a test is wrong, fix it and explain.
- Do not edit `docs/*` to match your code. If code and docs disagree, the docs win unless a human approves; record the issue. (Exception: append facts to `TOOLCHAIN.md`, `PROGRESS.md`, `OPEN_ISSUES.md`.)
- `scripts/golden-vectors.json` changes only together with the Rust, TypeScript and Python implementations and `TESTING_SPEC.md` §4.

## 3. Human-only decisions (stop and ask, or log and use the stated default)

Spending money or using paid plans; creating or rotating real keys; publishing the repo or deploying publicly; anything mainnet; legal/regulatory statements; the hackathon deadline and submission requirements (OI-1); the Amharic copy sign-off (OI-4); changing parameters, names or the instruction set; adding a new third-party service.

## 4. Workflow for every task

1. Open the task in `docs/IMPLEMENTATION_PLAN.md`; read the requirement IDs it cites in `SRS.md` and the test IDs in `TESTING_SPEC.md`.
2. Write or extend the **tests first** (or alongside), using the golden data in TESTING_SPEC §4.
3. Implement the smallest change that satisfies the requirement.
4. Run the checks (§6). Fix until green.
5. Commit: `type(scope): summary` — types `feat|fix|test|docs|chore|refactor`; scopes `program|sdk|app|db|api|ci|docs`. Body lists requirement IDs (`FR-…`) and test IDs. One task per commit.
6. Append to `docs/PROGRESS.md`. At a gate, tag it (`gate-a`…).
7. If blocked for more than ~30 minutes on a toolchain/API mismatch, make the smallest local adaptation, log it in `OPEN_ISSUES.md`, and continue; do not stall the critical path.

## 5. Conventions

**Rust:** edition per template; modules as in ARCHITECTURE §2 (one file per instruction in `instructions/`); `#[derive(InitSpace)]` on accounts and `space = 8 + T::INIT_SPACE`; account structs named `PascalCase`, handlers `snake_case` identical to the instruction name; constants in `constants.rs`; pure logic (masks, draw) in separate files with unit tests; events via `emit!` immediately after state changes; comments explain *why* and cite requirement IDs (`// FR-RND-06`). Run `cargo fmt` and `cargo clippy -- -D warnings`.

**TypeScript:** `strict: true`; files `kebab-case.ts(x)` except React components `PascalCase.tsx`; named exports; pure functions in `lib/equb/*` with Vitest tests; server code in `lib/server/*`; React Query for data; no global state library; Tailwind tokens from UI_UX_SPEC §2; components accept `className` and have loading/empty/error states.

**SQL:** only through new files in `supabase/migrations/` (timestamped, forward-only); never edit an applied migration; types regenerated with `supabase gen types`.

**Naming:** use the canonical names in SRS §1.1 in code, SQL, routes and tests (`create_circle`, `Collecting`, `ContributionMade`, `EqubError::GraceNotOver`). Do not introduce synonyms.

## 6. Commands (run before every commit; CI runs the same)

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings
cargo test && cargo test --features demo
pnpm -C app lint && pnpm -C app typecheck && pnpm -C app test
pnpm check:docs
# before gates: pnpm -C app build && pnpm -C app e2e ; pnpm smoke:devnet ; pnpm smoke:sdk
```

Required root `package.json` scripts: `build:programs` (builds `target/deploy/equbchain.so` and `equbchain-demo.so`; tests choose with env `EQUB_SO`), `sync:idl`, `smoke:devnet`, `smoke:sdk`, `check:docs`.

## 7. Known pitfalls (learned in research; save yourself time)

| Pitfall | What to do |
|---|---|
| `@solana/web3.js` v3 is now npm `latest` and incompatible with `@anchor-lang/core` | Install `@solana/web3.js@^1.98.4` explicitly |
| LiteSVM `warp` does not populate SlotHashes | Use the harness `set_slot_hashes` helper (TESTING_SPEC §2.1) |
| `Sysvar::get()` fails for SlotHashes | Raw account read (ARCHITECTURE §5.4) |
| Skipped commit slot → no hash for exactly that slot | Use the smallest recorded slot ≥ `commit_slot`; store `entropy_slot` |
| `Option<Account<Invite>>` with `close` may not compile | Close manually in the handler; keep behavior identical |
| `registerMwa` during SSR crashes Next.js | Call it in a client `useEffect` only |
| Supabase Web3 JWT does not expose the wallet where expected | Use `profiles` + signed-nonce binding (OI-2, T-041) |
| Amharic TTS needs `eleven_v4` / `eleven_v4_turbo` | Do not use older models for `am` |
| Circle devnet USDC faucet is 20 USDC per 2 h | Use our own test mint for demos (ADR-005) |
| Frozen/closed winner token account blocks `payout` | Winner supplies another owned account; funds stay safe |
| `anchor test` through Surfpool may hang | `anchor test --validator legacy` or run `cargo test` directly |

## 8. Pull-request / commit checklist

- [ ] Requirement and test IDs in the commit body; all listed tests green.
- [ ] No secrets, no new `NEXT_PUBLIC_` for a server value, no mainnet reference.
- [ ] Canonical names unchanged; errors/enums not reordered.
- [ ] New UI strings added to `en.json` (and `am.json` or intentionally missing).
- [ ] Docs untouched except `PROGRESS.md`, `TOOLCHAIN.md`, `OPEN_ISSUES.md`.

## 9. Reporting

When you finish a gate or when blocked, write a short note: what works, what you verified (command + result), what is unverified, what you decided that the docs did not cover (with the `OPEN_ISSUES.md` id), and the next task. Keep it factual; do not list every file touched.

## 10. Quick reference

- **Instructions (13):** `create_circle, create_invite, join_circle, leave_circle, cancel_circle, activate_circle, contribute, cover_missed, request_draw, settle_draw, payout, open_next_round, claim_bond`.
- **Seeds:** `["circle", organizer, circle_id_le_u64]`, `["vault", circle]`, `["member", circle, wallet]`, `["round", circle, [number]]`, `["invite", circle, invitee]`.
- **Constants:** `MIN/MAX_MEMBERS 2/32`, `WEEK_SECS 604800`, `MONTH_SECS 2592000`, `DEMO_MIN_PERIOD_SECS 30`, `COMMIT_DELAY_SLOTS 3`, `SETTLE_WINDOW_SLOTS 150`, `MAX_DRAW_ATTEMPTS 5`, `NO_WINNER 255`, `DRAW_DOMAIN "EQUBCHAIN:DRAW:V1"`.
- **Sizes:** Circle 232 · Member 95 · Round 182 · Invite 81 · vault 165 bytes.
- **Draw:** `sha256(DOMAIN ‖ entropy ‖ circle ‖ [round] ‖ eligible_u64_le)` → `k = u64_le(first 8 bytes) mod n` → k-th set bit.
- **Errors:** 30 codes `6000…6029` in the SRS §9 order. **Events:** 15 (SRS §1.1).
