# Member 1 — Program Engineer (Rust / Anchor)

**Mission:** build the `equbchain` Anchor program exactly as specified, prove it with LiteSVM tests and an invariant checker, and deploy it to devnet.

**Depends on:** only the docs (`SRS.md` §1, §3–§6, §9; `ARCHITECTURE.md` §5; `TESTING_SPEC.md` §2–§5) and `scripts/golden-vectors.json`. You never wait for Members 2 or 3.

**You own:** `programs/**`, `Anchor.toml`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, Rust tests, `scripts/smoke-devnet.ts`, `.github/workflows/rust.yml` (see `TEAM_PLAN.md` §3).

**Your outputs** (others pick them up only at integration, `TEAM_PLAN.md` §7): the deployed program ID, `target/idl/equbchain.json`, `target/deploy/equbchain{,-demo}.so`, and measured CU numbers in `docs/TOOLCHAIN.md`.

## Setup

Rust, Solana and Anchor are **not installed** on the machine where this repo was initialised. Install them first:

```bash
curl --proto '=https' --tlsv1.2 -sSfL https://solana-install.solana.workers.dev | bash   # Rust + Solana CLI + Anchor (avm)
avm install 1.1.2 && avm use 1.1.2        # or latest 1.1.x; record it
solana config set --url devnet
```

The repo already has `rust-toolchain.toml` (Rust 1.89.0). Run `anchor init` with the LiteSVM template **in a temporary folder**, then copy `programs/`, `Anchor.toml` and `Cargo.toml` into the repo root. Do not overwrite `package.json`, `.gitignore` or `app/`.

## Task list

Do every **P0** before any **P1**. "Done when" uses test IDs from `TESTING_SPEC.md` §3.

### P0 — core loop

- [ ] **P-01** Toolchain and scaffold (T-001). Install, `anchor init` (LiteSVM template), rename to `equbchain`, Cargo feature `demo = []`, write versions to `docs/TOOLCHAIN.md` (OI-5). *Done when:* `anchor build` works and `cargo test` runs the template test.
- [ ] **P-02** Devnet deploy keypair (T-003, deploy part). Keep it outside the repo (`~/.config/solana/`); fund it with ≥ 5 SOL from the devnet faucet. *Done when:* `solana balance` ≥ 5.
- [ ] **P-03** Types only (T-010, T-004 Rust half): `state/{enums,circle,member,round,invite}.rs` with `#[derive(InitSpace)]`, `errors.rs` (30 errors in SRS §9 order), `events.rs` (15), `constants.rs` (SRS §1.2, same values as `app/src/lib/equb/constants.ts`), `masks.rs`, and `lib.rs` with 13 instruction stubs. *Done when:* `anchor build` works, the IDL lists 13 instructions, **PT-21** passes (sizes 232/95/182/81).
- [ ] **P-04** `draw.rs`: `derive_randomness`, `nth_set_bit`, `select_winner`, `find_entropy` (raw SlotHashes parser, ARCHITECTURE §5.4) (T-011). *Done when:* **UT-01, UT-03** pass against golden vectors V1–V6.
- [ ] **P-05** `create_circle` with vault init, validation FR-CIR-02, `metadata_hash` and event (T-012). *Done when:* **PT-01, PT-02**.
- [ ] **P-06** `join_circle`: seat = lowest free bit, bond transfer, token-account checks, `Option<Invite>` (T-013). *Done when:* **PT-03, PT-04** (open-join cases).
- [ ] **P-07** `activate_circle`, which creates round 1 (T-014). *Done when:* **PT-05**.
- [ ] **P-08** `contribute` (T-015). *Done when:* **PT-06**.
- [ ] **P-09** `request_draw` (Lottery commit; deterministic Sole/Rotation) + `settle_draw` (raw SlotHashes, window checks) + shared `finish_draw` (T-016). *Done when:* **PT-07, PT-10**.
- [ ] **P-10** `payout` (`transfer_checked`, completion rule) + `open_next_round` (ERR-27 timing) (T-017). *Done when:* **PT-09, PT-18**.
- [ ] **P-11** `claim_bond` (T-018). *Done when:* the claim part of **PT-17**.
- [ ] **P-12** Lifecycle tests with `assert_invariants` after every instruction: N=3 Lottery bond>0, N=3 Rotation bond=0 (T-019). *Done when:* **PT-11, PT-12**, then tag **`gate-a`**.
- [ ] **P-13** Devnet deploy + smoke (T-024). Run `pnpm build:programs` (the demo deployment uses feature `demo`), `anchor keys sync`, `anchor deploy --provider.cluster devnet`. Write `scripts/smoke-devnet.ts`: it creates its **own** throwaway test mint and three keypairs, then runs create → 3 joins → activate → 3 contributions → request → settle → payout → claim on devnet with `@anchor-lang/core` and `target/idl/equbchain.json`, printing every signature. It does not use Member 3's SDK. *Done when:* the script finishes and the program ID and explorer links are in `docs/TOOLCHAIN.md` and `docs/PROGRESS.md`.

### P1 — completeness and hardening

- [ ] **P-14** `leave_circle`, `cancel_circle`, `create_invite` (T-020). *Done when:* the rest of **PT-17** and the invite cases of **PT-04**.
- [ ] **P-15** `cover_missed` with default handling, the last-eligible rule and ascending order (T-021). *Done when:* **PT-13, PT-14**.
- [ ] **P-16** Draw expiry, re-request and attempt cap leading to `Fallback` (T-022). *Done when:* **PT-08**.
- [ ] **P-17** Security negatives, permissionless proof, event assertions, CU measurement (into `TOOLCHAIN.md`), ERR coverage matrix (T-023). *Done when:* **PT-15, PT-16, PT-19, PT-20, PT-22**.
- [ ] **P-18** CI job `rust`: `cargo fmt --check`, `clippy -D warnings`, `cargo test`, `cargo test --features demo` (T-005, Rust part). *Done when:* CI is green on `main`.

### P2 — only if a human asks

- [ ] **P-19** VRF adapter spike (ORAO or MagicBlock) (T-077). Write a report in `OPEN_ISSUES.md` (OI-3).

### Integration (with the team, `TEAM_PLAN.md` §7)

- [ ] **I-1** Publish the program ID and `.so` hash in `docs/TOOLCHAIN.md`.
- [ ] **I-2** With Member 3, run `pnpm check:idl` and fix any difference on your side if your code deviates from SRS/ARCHITECTURE.

## Rules to keep in mind

From `AGENTS.md` §2 (the full list is there):

- Names, seeds, enum order and error order are **verbatim** from the SRS. `pnpm check:idl` will catch a deviation.
- Use checked math only. No `unwrap`/`expect`/`panic!` in instruction paths. Validate every account.
- Read SlotHashes as raw account data, never through `Sysvar::get()`. LiteSVM `warp` does not populate SlotHashes, so use the `set_slot_hashes` helper.
- Feature `demo` may only relax `period_secs ≥ 30`.
- The only instructions that move vault tokens are `payout`, `claim_bond` and `leave_circle`.

## Estimated effort

P0 ≈ 11 h · P1 ≈ 4.6 h · total ≈ 16 h.
