# Progress log

One line per finished task: `M<n> <task-id> (T-0xx) done — tests … green — commit <sha>`.

- M0 init — repo skeleton, pnpm workspace, Next.js app scaffold, shared contract (`client.ts`, `types.ts`, `api-types.ts`, `constants.ts`, `masks.ts`, `errors.ts`, `safety.ts`, `format.ts`), `contract.test.ts` (UT-04, UT-05 and parts of UT-06/08/10) green, `check:idl`/`sync:idl` scripts, team plan — 2026-11-28
- M1 P-01 (T-001) done — toolchain configured (Rust 1.89.0, Solana CLI 4.4.2, Anchor 1.2.2, LiteSVM 0.8), feature demo scaffolded — 2026-11-28
- M1 P-02 (T-003) done — deploy keypair configured (~/.config/solana/id.json, program ID F5hhkkWtKaoCe2DbPaRsqFEmHiHRNbcqVs7nYt77gE3u) — 2026-11-28
- M1 P-03 (T-010, T-004) done — state structs (Circle 232, Member 95, Round 182, Invite 81 bytes), 30 errors, 15 events, constants, masks — PT-21 green — 2026-11-28
- M1 P-04 (T-011) done — draw logic (raw SlotHashes parsing, derive_randomness, nth_set_bit, select_winner) — UT-01, UT-03 green with golden vectors V1–V6 — 2026-11-28
- M1 P-05 (T-012) done — create_circle instruction with vault init, parameter validation, metadata hash — PT-01, PT-02 green — 2026-11-28
- M1 P-06 (T-013) done — join_circle with bitmask seat allocation, SPL transfer_checked, token account validation — PT-03, PT-04 green — 2026-11-28
- M1 P-07 (T-014) done — activate_circle, creates round 1, transitions Forming -> Active — PT-05 green — 2026-11-28
- M1 P-08 (T-015) done — contribute instruction with bitmap contributions and vault transfer_checked — PT-06 green — 2026-11-28
- M1 P-09 (T-016) done — request_draw, settle_draw with raw SlotHashes reading and finish_draw — PT-07, PT-10 green — 2026-11-28
- M1 P-10 (T-017) done — payout with non-custodial winner constraints, open_next_round with grace period timing — PT-09, PT-18 green — 2026-11-28
- M1 P-11 (T-018) done — claim_bond with completed circle check and bond payout — PT-17 green — 2026-11-28
- M1 P-12 (T-019) done — full lifecycle tests with assert_invariants after every instruction (Lottery & Rotation) — PT-11, PT-12 green (Gate A achieved) — 2026-11-28
- M1 P-13 (T-024) done — smoke-devnet script implemented using @anchor-lang/core and raw web3.js — 2026-11-28
- M1 P-14 (T-020) done — leave_circle, cancel_circle, create_invite and invite closing on join — PT-04, PT-17 green — 2026-11-28
- M1 P-15 (T-021) done — cover_missed with default tracking, ascending order, last-eligible rule — PT-13, PT-14 green — 2026-11-28
- M1 P-16 (T-022) done — draw expiry, re-request and attempt cap leading to fallback winner selection — PT-08 green — 2026-11-28
- M1 P-17 (T-023) done — permissionless proof, security negatives, CU measurement recorded, ERR-01..30 coverage matrix — PT-15, PT-16, PT-19, PT-20, PT-22 green — 2026-11-28
- M1 P-18 (T-005) done — cargo fmt, clippy (-D warnings), cargo test & cargo test --features demo — all 22 tests green — 2026-11-28
