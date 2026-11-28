# EqubChain — your Equb, with nothing hidden

**EqubChain** brings the *Equb* (እቁብ) — Ethiopia's rotating savings circle — onto Solana. A group agrees on the rules once, everyone pays a fixed amount each round into a **non-custodial vault**, a **publicly verifiable draw** picks the round's winner from members who haven't won yet, and the pot is **paid out instantly** with every step on a public ledger.

> **Status:** hackathon prototype for the **Dev3pack Global Hackathon (27–29 Nov 2026)** — *Best App on Solana* and *Best Mobile App on Solana Mobile* tracks. **Devnet only, test tokens only.** Not financial or legal advice; see [Responsible use](#responsible-use).

## Why

Equbs run on trust and notebooks: a collector holds the cash, disputes about "who paid" are common, payouts get delayed, the draw can't be audited, and distant relatives can't take part. EqubChain keeps the familiar community flow and replaces the fragile parts with code anyone can inspect.

## How it works

1. **Create** a circle: members (2–32), contribution, weekly or monthly, fair draw or fixed order, optional security deposit.
2. **Join** by link or wallet; lock the refundable deposit after seeing the **Safety Meter** (how much of a "win-and-run" loss the deposits cover).
3. **Pay** each round into the circle's vault (a program-owned account — no admin, no collector).
4. **Reveal**: the eligible list is locked, then the winner is derived from a *future* block hash. Anyone can recompute it on the **Verify** page.
5. **Paid instantly** to the winner; the next round opens; at the end everyone reclaims their deposit.

If someone misses a payment, their deposit covers it automatically after a grace period, so one person cannot freeze the circle.

## Highlights

- Non-custodial Anchor program, 13 instructions, bitmap state, 15 documented invariants.
- Two-phase verifiable draw (commit to a future slot, snapshot eligible members, permissionless settle) with golden test vectors and an independent TypeScript verifier.
- Mobile-first PWA with **Solana Mobile Wallet Adapter**; one-tap **demo wallets** and a faucet for a reliable 2-minute demo.
- **Supabase** mirror (Realtime feed, RLS, Web3 sign-in) — the app still works if it is down.
- **ElevenLabs** voice reminders and results in **English and Amharic**.

## 2-minute demo

Create a 3-member circle (10 USDC, 60 s rounds) → three demo wallets join and lock deposits → all pay → **Reveal winner** → pot lands in the winner's wallet → **Verify** shows ✓. Full script: [`docs/PRD.md` §10](docs/PRD.md). Live app: `<your-vercel-url>` · Program: `<program-id>` (devnet) · Video: `<link>`.

## Tech stack

| Layer | Choice |
|---|---|
| Program | Anchor 1.1.x (Rust ≥ 1.89), Solana/Agave 3.1.x, classic SPL Token |
| Tests | LiteSVM (Rust), Vitest, Playwright |
| App | Next.js (App Router, TypeScript), Tailwind, `@anchor-lang/core` + `@solana/web3.js` **v1** |
| Wallets | Wallet Standard, Mobile Wallet Adapter, Demo Wallets |
| Backend | Next.js route handlers, Supabase (Postgres, Auth, Realtime, Storage), ElevenLabs |

## Repository layout

```
programs/equbchain/   Anchor program + LiteSVM tests
app/                  Next.js PWA, SDK (src/lib/equb), API routes
supabase/             migrations (0001_init.sql), config
scripts/              golden-vectors.json, smoke scripts, check-docs.mjs
docs/                 PRD, SRS, ARCHITECTURE, DATABASE_DESIGN, API_SPEC, UI_UX_SPEC, IMPLEMENTATION_PLAN, TESTING_SPEC
AGENTS.md             rules for AI coding agents
```

## Quick start

**Prerequisites:** Node 22 LTS, pnpm ≥ 9, Rust ≥ 1.89, Solana CLI (Agave 3.1.x), Anchor via `avm` (1.1.x), Supabase CLI, a devnet RPC URL. Run `docs/TOOLCHAIN.md` checks first (versions are recorded there).

```bash
git clone <repo-url> equbchain && cd equbchain
pnpm install
cp .env.example .env.local            # fill values; table in docs/ARCHITECTURE.md §8

# 1. program
pnpm build:programs                   # builds equbchain.so and the demo build equbchain-demo.so
cargo test && cargo test --features demo
anchor keys sync && anchor deploy --provider.cluster devnet
pnpm sync:idl                         # copies the IDL/types into app/src/idl

# 2. test token (demo faucet)
pnpm tsx scripts/create-test-mint.ts  # prints NEXT_PUBLIC_USDC_MINT

# 3. database (optional but recommended)
supabase start && supabase db reset   # applies supabase/migrations/0001_init.sql

# 4. app
pnpm -C app dev                       # http://localhost:3000
```

Set `NEXT_PUBLIC_DEMO_WALLETS=true` to get three one-click demo wallets, then press **Try the 60-second demo** on the home page.

## Commands

| Task | Command |
|---|---|
| Rust format, lint | `cargo fmt --check && cargo clippy --all-targets -- -D warnings` |
| Program tests (default / demo build) | `cargo test` / `cargo test --features demo` |
| App lint, types, unit tests | `pnpm -C app lint && pnpm -C app typecheck && pnpm -C app test` |
| DB and API tests | `supabase start && pnpm -C app test:db` |
| End-to-end | `pnpm -C app e2e` |
| Devnet smoke (program / SDK) | `pnpm smoke:devnet` / `pnpm smoke:sdk` |
| Docs consistency | `pnpm check:docs` |

## Documentation

| Doc | Purpose |
|---|---|
| [PRD](docs/PRD.md) | Product, users, scope, strategy, regulatory positioning |
| [SRS](docs/SRS.md) | Authoritative requirements, invariants, error codes, acceptance criteria |
| [ARCHITECTURE](docs/ARCHITECTURE.md) | Components, accounts, instructions, draw algorithm, security |
| [DATABASE_DESIGN](docs/DATABASE_DESIGN.md) | Supabase schema (canonical SQL), RLS, mirror rules |
| [API_SPEC](docs/API_SPEC.md) | SDK, HTTP routes, Supabase contract |
| [UI_UX_SPEC](docs/UI_UX_SPEC.md) | Screens, states, copy (EN/Amharic), accessibility |
| [IMPLEMENTATION_PLAN](docs/IMPLEMENTATION_PLAN.md) | Ordered tasks, gates, cut lines |
| [TESTING_SPEC](docs/TESTING_SPEC.md) | Test catalogue and golden data |
| [TEAM_PLAN](docs/TEAM_PLAN.md) | Team of 3: roles, file ownership, independent tracks, integration ([M1 Program](docs/team/MEMBER_1_PROGRAM.md) · [M2 Frontend](docs/team/MEMBER_2_FRONTEND.md) · [M3 SDK & Backend](docs/team/MEMBER_3_SDK_BACKEND.md)) |
| [AGENTS.md](AGENTS.md) | Rules for AI coding agents |

## Trust model and limitations

- The vault is owned by the circle's program-derived address; **no admin key can move funds**. Parameters are immutable after creation.
- The lottery uses **demo-grade** entropy (a future slot hash chosen after the eligible list is locked). A block producer with a large stake in the result could in theory influence it; an oracle-grade VRF is on the roadmap. The UI says so.
- Defaults are limited, not eliminated: deposits cover missed payments up to their size; any remainder falls on later winners and is disclosed before joining.
- `Round` account rent (≈ 0.0022 SOL each) is not reclaimed in the MVP. One classic SPL token per circle, max 32 members.
- Amharic text is a **draft translation** pending native-speaker review.

## Responsible use

This is a technology demonstration running on **Solana devnet with valueless tokens**. In 2026 the National Bank of Ethiopia published notices restricting virtual-asset activity in Ethiopia; this project makes **no claim of regulatory approval** and must not be used with real value in Ethiopia without legal advice and the necessary authorization. The settlement asset is a configuration parameter so a regulated rail could replace the test token.

## Roadmap

VRF-grade randomness (ORAO/MagicBlock) → rent reclamation and seat top-ups → on-chain reputation → Telegram/Web Push reminders and shareable "join" actions → Android APK via Solana Mobile `webshell` → audit and multisig/immutable program → regulated-rail pilot with diaspora communities.

## License

MIT is the planned license; add a `LICENSE` file before publishing the repository (hackathon rules pending, OI-1).
