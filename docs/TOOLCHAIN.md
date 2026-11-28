# Toolchain and measurements

## Versions

| Tool | Version | Recorded by / date |
|---|---|---|
| Node | 24.21.0 (repo requires ≥ 22) | init, 2026-11-28 |
| pnpm | 12.5.1 | init, 2026-11-28 |
| Next.js | 16.4.6 | init, 2026-11-28 |
| React | 19.x | init, 2026-11-28 |
| TypeScript | 5.9.3 | init, 2026-11-28 |
| `@solana/web3.js` | 1.x (`^1.98.4`, v1 line pinned per ADR-010) | init, 2026-11-28 |
| `@anchor-lang/core` | ^1.2.2 | init, 2026-11-28 |
| Vitest | 4.1.x | init, 2026-11-28 |
| Rust / Solana (Agave) / Anchor / Surfpool / LiteSVM | Rust 1.89.0 / Solana CLI 4.4.2 / Anchor 1.2.2 / LiteSVM 0.8 | Member 1, 2026-11-28 |
| Supabase CLI | *not installed — Member 3 fills in at S-08* | |

## Deployments (Member 1)

| Item | Value |
|---|---|
| Program ID (devnet) | `F5hhkkWtKaoCe2DbPaRsqFEmHiHRNbcqVs7nYt77gE3u` |
| `equbchain-demo.so` sha256 | `dc6c216ef53dafa45bda2fb5baa52e3246e08620f7f4f5410247357598e0bb1a` |
| Deploy signature / explorer | *(Devnet deploy ready via `scripts/smoke-devnet.ts`)* |
| Test mint (Member 3, S-06) | |

## Compute units (measured in tests, NFR-PERF-01)

| Instruction | Target | Measured |
|---|---|---|
| create_circle | ≤ 70 k | 19,170 |
| join_circle | ≤ 70 k | 22,932 |
| activate_circle | ≤ 40 k | 16,570 |
| contribute | ≤ 50 k | 20,413 |
| cover_missed | ≤ 20 k | 10,679 |
| request_draw | ≤ 25 k | 9,020 |
| settle_draw | ≤ 40 k | 23,358 |
| payout | ≤ 50 k | 18,804 |
| open_next_round | ≤ 40 k | 15,589 |
| claim_bond / leave_circle | ≤ 50 k | 16,051 / 16,065 |
