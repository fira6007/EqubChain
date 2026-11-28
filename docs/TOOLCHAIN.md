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
| Rust / Solana (Agave) / Anchor / Surfpool / LiteSVM | *not installed on init machine — Member 1 fills in at P-01* | |
| Supabase CLI | *not installed — Member 3 fills in at S-08* | |

## Deployments (Member 1)

| Item | Value |
|---|---|
| Program ID (devnet) | |
| `equbchain-demo.so` sha256 | |
| Deploy signature / explorer | |
| Test mint (Member 3, S-06) | |

## Compute units (measured in tests, NFR-PERF-01)

| Instruction | Target | Measured |
|---|---|---|
| create_circle | ≤ 70 k | |
| join_circle | ≤ 70 k | |
| activate_circle | ≤ 40 k | |
| contribute | ≤ 50 k | |
| cover_missed | ≤ 20 k | |
| request_draw | ≤ 25 k | |
| settle_draw | ≤ 40 k | |
| payout | ≤ 50 k | |
| open_next_round | ≤ 40 k | |
| claim_bond / leave_circle | ≤ 50 k | |
