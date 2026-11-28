# EqubChain — Team Plan (3 people, independent tracks)

| | |
|---|---|
| **Version** | 1.0 (2026-11-28) |
| **Precedence** | Organises *who* does the work. It does not change requirements: `SRS` > `ARCHITECTURE` > … > `IMPLEMENTATION_PLAN` still apply (see `AGENTS.md` §1). Each task below cites its `T-0xx` from `IMPLEMENTATION_PLAN.md`. |
| **Goal** | Three people build at the same time and **no one waits for anyone**. Each member depends only on the **design docs** and the **shared contract files** that already exist in the repo, never on another member's unfinished work. |

## 1. Roles at a glance

| # | Role | Builds | Can run and test their work alone with | Task list |
|---|---|---|---|---|
| **1** | **Program Engineer** (Rust / Anchor) | The on-chain program: 13 instructions, draw, invariants, LiteSVM tests, devnet deploy, devnet smoke script | `cargo test` (LiteSVM), `pnpm smoke:devnet` | [`team/MEMBER_1_PROGRAM.md`](team/MEMBER_1_PROGRAM.md) |
| **2** | **Frontend Engineer** (Next.js / React / wallets) | Every screen, components, wallet stack (Wallet Standard, MWA, Demo Wallets), i18n EN/AM, PWA, Playwright E2E, plus the **mock client** | `NEXT_PUBLIC_EQUB_CLIENT=mock pnpm -C app dev`, `pnpm -C app e2e` | [`team/MEMBER_2_FRONTEND.md`](team/MEMBER_2_FRONTEND.md) |
| **3** | **SDK & Backend Engineer** (TypeScript / Supabase) | Client SDK (`pda`, `accounts`, `ix`, `bundles`, `draw`), **spec IDL**, the real `ChainEqubClient`, all `/api/*` routes, Supabase, keeper, faucet, ElevenLabs voice | `pnpm -C app test`, `supabase start && pnpm -C app test:db` | [`team/MEMBER_3_SDK_BACKEND.md`](team/MEMBER_3_SDK_BACKEND.md) |

## 2. How the dependencies were removed

The original plan has three tracks, but they wait on each other: the SDK needs the program's IDL (T-031 depends on T-016), the UI needs the SDK (T-052 depends on T-031), and ingest needs a deployed program (T-043 depends on T-024). These four seams cut those links:

```mermaid
flowchart LR
  subgraph M2["Member 2: Frontend"]
    UI["Screens and components"] --> IF
    MOCK["MockEqubClient (in-memory)"]
  end
  IF["EqubClient interface (shared contract)"]
  subgraph M3["Member 3: SDK and Backend"]
    CHAIN["ChainEqubClient"] --> SDK["SDK: pda, accounts, ix, bundles, draw"]
    SDK --> SPEC["Spec IDL, hand-written from SRS"]
    API["/api routes, Supabase, keeper, voice"]
  end
  subgraph M1["Member 1: Program"]
    PROG["Anchor program and LiteSVM tests"] --> GEN["Generated IDL"]
  end
  MOCK -. implements .-> IF
  CHAIN -. implements .-> IF
  GEN -. "pnpm check:idl at integration" .-> SPEC
```

| Seam | What it replaces | Who writes it | File |
|---|---|---|---|
| **S1: EqubClient interface** | UI waiting for the SDK | done (shared) | `app/src/lib/equb/client.ts`, `types.ts`, `../api-types.ts` |
| **S2: MockEqubClient** | UI waiting for a deployed program and backend | Member 2 | `app/src/lib/equb/mock-client.ts` (+ `mock/`) |
| **S3: Spec IDL** | SDK waiting for `anchor build` | Member 3 (task S-01), from SRS §1/§9 + ARCHITECTURE §5 | `app/src/idl/equbchain.json` |
| **S4: Shared pure helpers** | Everyone waiting for constants, masks, errors, safety, format | done (shared, tested) | `app/src/lib/equb/{constants,masks,errors,safety,format}.ts` + `contract.test.ts` |

Member 1 needs nothing from anyone: the program is specified in full by the SRS and ARCHITECTURE, and LiteSVM tests run without a validator, the SDK or the UI. Member 1's devnet smoke script uses the **generated** IDL directly (`@anchor-lang/core`), not Member 3's SDK.

## 3. File ownership (who may edit what)

Only the owner edits a path. To change someone else's file, ask the owner. Shared contract files need the agreement in §4.

| Path | Owner |
|---|---|
| `programs/**`, `Anchor.toml`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `tests/` (Rust), `scripts/smoke-devnet.ts`, `.github/workflows/rust.yml` | **Member 1** |
| `app/src/app/**` **except** `app/src/app/api/**`; `app/src/components/**`; `app/src/i18n/**`; `app/src/lib/wallet/**`; `app/src/lib/ui/**`; `app/src/lib/equb/mock-client.ts`, `app/src/lib/equb/mock/**`; `app/public/**`; `app/e2e/**`; `app/playwright.config.ts`; `app/src/app/globals.css` | **Member 2** |
| `app/src/lib/equb/{pda,program,accounts,ix,bundles,draw,chain-client}.ts` (+ their tests); `app/src/idl/**`; `app/src/lib/server/**`; `app/src/lib/supabase/**`; `app/src/lib/api.ts`; `app/src/app/api/**`; `supabase/**`; `scripts/create-test-mint.ts`, `scripts/smoke-sdk.ts`; `app/vitest.db.config.ts`; `.github/workflows/ts.yml` | **Member 3** |
| **Shared contract:** `app/src/lib/equb/{client,types,constants,masks,errors,safety,format,index,contract.test}.ts`, `app/src/lib/api-types.ts`, root `package.json`, `pnpm-workspace.yaml`, `app/package.json`, `app/tsconfig.json`, `.env.example`, `scripts/golden-vectors.json`, `scripts/check-idl.mjs`, `scripts/sync-idl.mjs` | **All** (§4) |
| `docs/*.md` design docs | Nobody edits without a human decision (`AGENTS.md` §2). Everyone appends to `PROGRESS.md`, `OPEN_ISSUES.md`, `TOOLCHAIN.md`. |

Dependencies: a member may add a package to `app/package.json` for their own area. Put the reason in the commit body and tell the others (it changes the lockfile).

## 4. Shared-contract change rule

1. The contract is **frozen** at the start. Most work needs no change to it.
2. If a change is unavoidable, the requester opens a short PR that touches **only** the contract file(s) and gets approval from the members it affects (Members 2 and 3 for `client.ts`/`api-types.ts`; all three for `constants.ts`/`errors.ts`).
3. Changes must be **additive**: add a method or field, never rename or remove one. Then both implementations, the mock and the real client, add it.
4. `pnpm -C app typecheck && pnpm -C app test` must stay green, including `contract.test.ts`.

## 5. Git workflow

- Branches: `m1/<task-id>-<slug>`, `m2/…`, `m3/…` (for example `m1/P-05-create-circle`). One task per commit, as in `AGENTS.md` §4: `type(scope): summary`, with requirement and test IDs in the body.
- Merge to `main` often, at least every task. Because ownership never overlaps, merges should not conflict; `pnpm-lock.yaml` is the one exception (resolve by running `pnpm install`).
- Each member appends one line per finished task to `docs/PROGRESS.md`, prefixed with their ID (`M1 P-05 done — PT-01, PT-02 green — abc123`).

## 6. Timeline (hackathon 27–29 Nov 2026; deadline unknown, OI-1)

Work in **hours from kickoff**, not clock time. All three tracks run at once from hour 0.

| Window | Member 1: Program | Member 2: Frontend | Member 3: SDK & Backend |
|---|---|---|---|
| **H0–H4** | Toolchain, `anchor init`, types and stubs, `draw.rs` | Shell, tokens, i18n skeleton, **MockEqubClient**, wallet stack | **Spec IDL**, `pda`, `accounts`, `draw.ts` + verify |
| **H4–H12** | create → join → activate → contribute → draw → payout → claim | Home, create wizard, circle page (Forming, Active), draw ceremony | `ix`, `bundles`, test mint + faucet, Supabase local + migration |
| **H12–H16** | Lifecycle + invariants (**Gate A**), devnet deploy, `smoke:devnet` | Verify page, completed screen, quick demo, E2E on mock | `ChainEqubClient`, ingest, keeper, voice |
| **H16–H20** | P1: leave/cancel/invite, cover_missed, draw expiry, hardening | P1: Amharic, PWA, voice button, inbox | P1: invites, profile, cron, Realtime lists |
| **H20+** | **Integration (all three together), §7** | | |

If time runs short, use the cut lines in `IMPLEMENTATION_PLAN.md` §5. Each member's file marks P0 tasks: finish all P0 before starting any P1.

## 7. Integration phase (the only point where tracks meet)

Run this together once Member 1 has Gate A and a devnet deploy. Until then, nobody is blocked.

| Step | Command / action | Owner | Pass when |
|---|---|---|---|
| I-1 | Member 1 deploys and writes the program ID, `.so` hash and explorer link to `docs/TOOLCHAIN.md` | M1 | program visible on devnet |
| I-2 | `anchor build && pnpm check:idl` (generated vs spec IDL) | M1 + M3 | `IDL OK`. On a difference, the side that deviates from the SRS fixes it. |
| I-3 | `pnpm sync:idl` (generated IDL replaces the spec IDL) and `pnpm -C app test` | M3 | green |
| I-4 | Set `NEXT_PUBLIC_PROGRAM_ID`, `NEXT_PUBLIC_USDC_MINT`; `pnpm smoke:sdk` (**Gate B**) | M3 | lifecycle on devnet; `verifyRound` ✓ |
| I-5 | `NEXT_PUBLIC_EQUB_CLIENT=chain pnpm -C app build && pnpm -C app e2e` (**Gate C**) | M2 + M3 | E2E green against devnet |
| I-6 | Real Android MWA test (T-075) | M2 | MT-01 recorded |
| I-7 | Vercel deploy, rehearsal ×3, fallback video, README, freeze tag (T-080…T-083, **Gate D**) | all | `v0.1-hackathon` tagged |

**Fallback:** if integration fails close to the deadline, demo the UI in **mock mode** and show `smoke:devnet` output and explorer links as proof that the chain side works (IMPLEMENTATION_PLAN §5, program-first fallback).

## 8. Daily sync (5 minutes, every ~4 hours)

Each member answers three questions: what's done (with test IDs), what's next, and whether anything in the **contract** needs to change. Record decisions in `docs/OPEN_ISSUES.md`.
