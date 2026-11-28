# EqubChain — Architecture

| | |
|---|---|
| **Version** | 1.0 (2026-11-28) |
| **Precedence** | Below `SRS.md`, above all other docs. Requirement IDs (`FR-*`, `INV-*`, `ERR-*`) are defined in the SRS. |
| **Purpose** | Fix every technical decision so an agent never has to choose between alternatives. If something is not decided here, choose the simplest option, and record it in `docs/OPEN_ISSUES.md`. |

## 0. Non-negotiable architecture rules

| # | Rule |
|---|---|
| AR-1 | **Chain is the source of truth.** Money, membership, rounds and winners live on Solana. Supabase holds presentation data and a *verified mirror*; the app must run its core flow with Supabase unreachable (RPC-only degraded mode). |
| AR-2 | **No custody, no admin.** Vault authority is the `Circle` PDA. No instruction other than `payout`, `claim_bond`, `leave_circle` moves vault tokens (INV-02). |
| AR-3 | **State is bitmaps, not per-member-per-round accounts.** Use the `u64` masks in SRS §3.4. Never add an account per contribution. |
| AR-4 | **Permissionless cranks.** `activate_circle`, `cover_missed`, `request_draw`, `settle_draw`, `payout`, `open_next_round` can be called by any wallet. The keeper is a convenience, never a requirement. |
| AR-5 | **Verifiable draw.** The winner is a pure function of stored inputs (SRS FR-DRW-04). The same function exists in Rust (`draw.rs`) and TypeScript (`draw.ts`) and both are tested against the golden vectors. |
| AR-6 | **Classic SPL Token only**, `transfer_checked` only, token program address pinned. |
| AR-7 | **One source for names and constants.** Rust `constants.rs` ↔ TS `constants.ts` ↔ SRS §1. Change all three together. |
| AR-8 | **Server secrets stay on the server** (`import "server-only"`). Only `NEXT_PUBLIC_*` reaches the browser. |
| AR-9 | **Devnet by default**; mainnet requires `NEXT_PUBLIC_ENABLE_MAINNET=true` and explicit human approval. |
| AR-10 | **No clever abstractions.** Plain Anchor instructions, plain React components, plain SQL. Prefer duplication to indirection. |

## 1. System context

```mermaid
flowchart LR
  subgraph Client["Browser or Android (PWA)"]
    UI["Next.js UI (React)"]
    SDK["lib/equb SDK"]
    W["Wallet layer: Wallet Standard, MWA, Demo Wallets"]
  end
  subgraph Server["Next.js route handlers (server only)"]
    ING["/api/ingest"]
    KEEP["/api/keeper/*"]
    VOICE["/api/voice"]
    FAUCET["/api/faucet"]
    INV["/api/invites and /api/profile"]
  end
  subgraph Chain["Solana devnet"]
    PROG["equbchain program"]
    TOKEN["SPL Token program"]
    SH["SlotHashes sysvar"]
  end
  SB[("Supabase: Postgres, Auth, Realtime, Storage")]
  EL["ElevenLabs text-to-speech"]
  UI --> SDK --> W --> PROG
  PROG --> TOKEN
  PROG --> SH
  SDK -- "reads via RPC" --> Chain
  UI -- "reads and Realtime (RLS)" --> SB
  SDK -- "tx signature" --> ING
  ING -- "verify tx" --> Chain
  ING -- "service-role upsert" --> SB
  KEEP --> Chain
  KEEP --> SB
  VOICE --> EL
  VOICE --> SB
  FAUCET --> Chain
  INV --> SB
```

### Data flow rules

| Flow | Rule |
|---|---|
| **Read (critical)** | Circle, Round, Member balances and the verify page read from RPC (`confirmed`), with `onAccountChange` subscriptions on the open circle. |
| **Read (lists/feeds)** | Circle lists, activity, notifications and names read from Supabase (RLS). If Supabase fails, fall back to RPC (`program.account.*.all` with memcmp on `circle`) and hide names. |
| **Write** | Wallet signs and sends; client waits for `confirmed`; then `POST /api/ingest {signature}` (fire-and-forget). Mirror updates arrive by Realtime. |
| **Cranks** | Triggered by user gesture; backed up by the keeper (`/api/keeper/tick`, `/api/keeper/crank`). |

## 2. Repository layout (monorepo, pnpm workspace)

```
equbchain/
├─ Anchor.toml  Cargo.toml  rust-toolchain.toml  package.json  pnpm-workspace.yaml
├─ programs/equbchain/
│  ├─ Cargo.toml                    # features: default = [], demo = []
│  ├─ src/{lib.rs, constants.rs, errors.rs, events.rs, draw.rs, masks.rs}
│  ├─ src/state/{mod.rs, enums.rs, circle.rs, member.rs, round.rs, invite.rs}
│  ├─ src/instructions/{mod.rs, create_circle.rs, create_invite.rs, join_circle.rs,
│  │    leave_circle.rs, cancel_circle.rs, activate_circle.rs, contribute.rs,
│  │    cover_missed.rs, request_draw.rs, settle_draw.rs, payout.rs,
│  │    open_next_round.rs, claim_bond.rs}
│  └─ tests/                        # Rust LiteSVM tests (see TESTING_SPEC)
├─ app/                             # Next.js App Router (TypeScript)
│  ├─ src/app/{layout.tsx, page.tsx, create/, c/[pda]/, c/[pda]/round/[n]/verify/, j/[code]/, me/, api/}
│  ├─ src/components/
│  ├─ src/lib/equb/{constants,pda,program,accounts,ix,bundles,draw,safety,errors,format,masks}.ts
│  ├─ src/lib/wallet/{providers.tsx, demo-wallet.ts, mwa.ts}
│  ├─ src/lib/supabase/{client.ts, server.ts, types.ts}
│  ├─ src/lib/server/{env.ts, ingest.ts, keeper.ts, voice.ts, faucet.ts, ratelimit.ts}
│  ├─ src/i18n/{en.json, am.json, index.ts}
│  ├─ src/idl/{equbchain.json, equbchain.ts}      # copied from target/ by `pnpm sync:idl`
│  └─ public/{manifest.webmanifest, icons/}
├─ supabase/{config.toml, migrations/, seed.sql}
├─ scripts/{create-test-mint.ts, sync-idl.mjs, check-docs.mjs, golden-vectors.json}
├─ docs/  README.md  AGENTS.md  .env.example
```

## 3. Technology baseline

Versions below were verified on 2026-11-28 unless marked *resolve*. At scaffold time (T-001/T-002) run the version commands, **write the result to `docs/TOOLCHAIN.md`**, and do not upgrade later without a reason.

| Layer | Choice | Notes |
|---|---|---|
| Program | **Anchor 1.1.x** (baseline 1.1.2; check `avm list`), Rust ≥ 1.89, Solana/Agave **3.1.x** (3.1.10 recommended) | `anchor-lang`, `anchor-spl` (feature `token`) |
| Program tests | **LiteSVM** (Rust: `litesvm` 0.11, `anchor-litesvm` 0.4, `litesvm-token`) | `anchor init` LiteSVM template; `anchor test` runs through **Surfpool** ≥ 1.1.2 (`--validator legacy` as fallback) |
| TS client | `@anchor-lang/core` + **`@solana/web3.js@^1.98.4`** | web3.js v3/`@solana/kit` is **not** compatible with `@anchor-lang/core`: never install them in `app/` |
| Wallets | `@solana/wallet-adapter-react` + `-react-ui` (≥ 0.15.36), Wallet Standard auto-detect, `@solana-mobile/wallet-standard-mobile` (≥ 0.5.1) | `registerMwa` runs only in a client `useEffect` |
| Frontend | Next.js App Router + React + Tailwind CSS | *resolve* versions from `create-next-app@latest`; TS strict |
| Backend | Next.js route handlers (Node runtime), `zod` for validation | no separate server |
| Data | Supabase (Postgres, Auth Web3 sign-in, Realtime, Storage), `@supabase/supabase-js`, Supabase CLI migrations | see `DATABASE_DESIGN.md` |
| Voice | ElevenLabs REST, model `eleven_v4`, `mp3_22050_32` | Amharic works only on `eleven_v4` and `eleven_v4_turbo` |
| Hashing (TS) | `@noble/hashes/sha256` | sync, no WebCrypto async needed |
| Tooling | Node 22 LTS, pnpm ≥ 9, Vitest, Playwright, ESLint, Prettier, `cargo fmt`, `cargo clippy` | |
| Hosting | Vercel (app), Supabase cloud, Solana devnet | |
| APK (P2) | `solana-mobile webshell` CLI (WebView shell) | Trusted Web Activity is unreliable with current Chrome local-network rules |

## 4. Architecture decision records

| ADR | Decision | Why | Consequence |
|---|---|---|---|
| ADR-001 | Chain = source of truth; Supabase = verified mirror (writes by server after tx verification) | Prevents spoofed history; judges can audit | Ingest route and RLS are mandatory (NFR-SEC-03) |
| ADR-002 | Bitmap state (`u64` masks), max 32 seats | O(1) accounts per circle, cheap rent, simple invariants | `MAX_MEMBERS = 32`; seat indices are the member identity inside masks |
| ADR-003 | Two-phase draw: `request_draw` snapshots + commits to a future slot, `settle_draw` derives from SlotHashes; VRF adapter later | Closes simulate-and-revert grinding; no oracle dependency (Switchboard shut down 25 Sep 2026) | Needs `SlotHashes` raw read; labelled demo-grade |
| ADR-004 | **Next.js PWA + Mobile Wallet Adapter (web)** instead of Expo/React Native | One codebase, instant deploy, MWA supported in Android Chrome; WebView-shell APK (`webshell`) gives a Seeker-installable app | Must test on a real Android device; Phantom/Solflare in-app browser is the fallback |
| ADR-005 | Classic SPL Token only; mint is configuration; demo uses our own **test mint** (6 decimals) with devnet USDC also supported | Reliable demo funding (Circle faucet is 20 USDC per 2 h); regulatory flexibility | Faucet holds the test-mint authority (devnet key only) |
| ADR-006 | Permissionless cranks + optional keeper | Liveness without admin; no trust in the keeper | Every crank instruction is idempotent-safe (NFR-REL-02) |
| ADR-007 | Winner recorded at settle, money moves in `payout`; winner identified by **seat index**, resolved to a wallet at payout | A frozen/closed token account cannot brick the draw; smaller draw instruction | Clients need the member list to build `payout` |
| ADR-008 | Defaults handled by bond cover, ascending-order `cover_missed`, last-eligible rule | Keeps rounds live and outcomes deterministic | See SRS FR-RND-05/06 |
| ADR-009 | `demo` cargo feature + Demo Wallets adapter + faucet | A 2-minute demo cannot wait a week or pop wallet dialogs | Mainnet builds must never enable `demo` (the devnet demo deployment does); UI shows a banner |
| ADR-010 | Pin `@solana/web3.js` v1 with `@anchor-lang/core` | v3 is now npm `latest` but incompatible | `pnpm add @solana/web3.js@^1.98.4` explicitly |
| ADR-011 | Supabase Web3 sign-in bound to `profiles(user_id, wallet)`; RLS uses SQL `current_wallet()` | JWT claim path for the wallet is not documented | Verify in task T-041 |
| ADR-012 | `Round` accounts are kept after payout | They are the public draw receipts | Rent not refunded in MVP (≈0.0022 SOL per round) |
| ADR-013 | Settlement asset is pluggable (`mint` is a parameter; no USDC-specific code) | Ethiopia currently restricts virtual-asset use; a regulated rail may replace USDC later | Do not hard-code USDC addresses outside `constants.ts`/env |

## 5. On-chain design

### 5.1 Accounts and sizes

Sizes include the 8-byte Anchor discriminator. Rent = `(128 + size) × 6960` lamports (computed by `scripts` and re-asserted in tests).

| Account | Seeds | Size | Rent (SOL) | Paid by | Closed? |
|---|---|---|---|---|---|
| `Circle` | `["circle", organizer, circle_id_le_u64]` | 232 | 0.0025056 | organizer | no |
| vault (token) | `["vault", circle]` | 165 | 0.0020393 | organizer | no |
| `Member` | `["member", circle, wallet]` | 95 | 0.0015521 | member | yes (`leave_circle`, `claim_bond`) |
| `Round` | `["round", circle, [number]]` | 182 | 0.0021576 | caller of `activate_circle` / `open_next_round` | no |
| `Invite` | `["invite", circle, invitee]` | 81 | 0.0014546 | organizer | yes (on join) |

Full-lifecycle rent: N=3 → 0.01567 SOL; N=10 → 0.04164 SOL; N=32 → 0.12325 SOL (of which members' rent is refunded).

**`Circle`** (`#[account]`, `#[derive(InitSpace)]`)

| Field | Type | B | Notes |
|---|---|---|---|
| version | u8 | 1 | = 1 |
| bump, vault_bump | u8, u8 | 2 | canonical bumps |
| organizer | Pubkey | 32 | immutable |
| circle_id | u64 | 8 | client-chosen unique per organizer |
| mint, vault | Pubkey ×2 | 64 | immutable |
| metadata_hash | [u8;32] | 32 | FR-CIR-04 |
| max_members | u8 | 1 | N |
| contribution, bond | u64 ×2 | 16 | C, B (base units) |
| period_secs, grace_secs | u32 ×2 | 8 | |
| draw_mode, join_mode | u8 ×2 | 2 | enums as `u8` repr |
| status, current_round | u8 ×2 | 2 | |
| joined_mask, won_mask, defaulted_mask | u64 ×3 | 24 | |
| bonds_held, pot_held | u64 ×2 | 16 | INV-01/08 |
| created_at, activated_at | i64 ×2 | 16 | |

**`Member`**: bump u8 · circle Pubkey · wallet Pubkey · index u8 · status u8 · bond_remaining u64 · contributions_paid u8 · covered_count u8 · late_count u8 · won_round u8 (0 = none) · joined_at i64.

**`Round`**: bump u8 · circle Pubkey · number u8 · status u8 · opens_at i64 · deadline i64 · expected_mask u64 · paid_mask u64 · covered_mask u64 · collected u64 · eligible_mask u64 · draw_method u8 · draw_attempts u8 · request_slot u64 · commit_slot u64 · entropy_slot u64 · entropy [u8;32] · winner_index u8 (`NO_WINNER` = 255 until drawn) · pot u64 · settled_at i64 · paid_at i64.

**`Invite`**: bump u8 · circle Pubkey · invitee Pubkey · created_at i64.

Enums are stored as `u8` (`#[repr(u8)]`, explicit discriminants as in SRS §1.1 order). Never reorder.

### 5.2 Instruction reference

Common constraints on every instruction that takes them: `round` has `has_one = circle`, seeds `["round", circle, [round.number]]`, and `round.number == circle.current_round @ WrongRound`; `member` has `has_one = circle` and seeds `["member", circle, member.wallet]`; `vault` has `address = circle.vault`; `mint` has `address = circle.mint`; token accounts are `Account<TokenAccount>` with `token::mint = circle.mint`; `token_program: Program<Token>`.

| Instruction | Args | Accounts (m = mutable) | Notes |
|---|---|---|---|
| `create_circle` | `circle_id u64, max_members u8, contribution u64, bond u64, period_secs u32, grace_secs u32, draw_mode, join_mode, metadata_hash [u8;32]` | `organizer` (signer, m) · `circle` (init, m) · `vault` (init token acct, m) · `mint` · `token_program` · `system_program` | FR-CIR-01/02; emits `CircleCreated` |
| `create_invite` | `invitee Pubkey` | `organizer` (signer, m) · `circle` (has_one organizer) · `invite` (init, m) · `system_program` | `join_mode = InviteOnly`, `Forming` |
| `join_circle` | — | `wallet` (signer, m) · `circle` (m) · `member` (init, m) · `member_token` (m, owner = wallet, not frozen) · `vault` (m) · `mint` · `invite` (`Option`, m, close → wallet) · `token_program` · `system_program` | seat = `trailing_zeros(!joined_mask & full(N))`; if the `close` constraint on an `Option` account fails to compile, close the invite manually in the handler |
| `leave_circle` | — | `wallet` (signer, m) · `circle` (m) · `member` (m, close → wallet) · `member_token` (m) · `vault` (m) · `mint` · `token_program` | `Forming` only |
| `cancel_circle` | — | `organizer` (signer) · `circle` (m, has_one organizer) | `Forming` only |
| `activate_circle` | — | `payer` (signer, m) · `circle` (m) · `round` (init, m, number = 1) · `system_program` | FR-JOI-07 |
| `contribute` | — | `wallet` (signer, m) · `circle` (m) · `round` (m) · `member` (m) · `member_token` (m) · `vault` (m) · `mint` · `token_program` | amount = `circle.contribution` |
| `cover_missed` | — | `caller` (signer) · `circle` (m) · `round` (m) · `member` (m, target) | no token movement (bond already in vault) |
| `request_draw` | — | `caller` (signer) · `circle` (m) · `round` (m) | commit or deterministic finish |
| `settle_draw` | — | `caller` (signer) · `circle` (m) · `round` (m) · `slot_hashes` (`UncheckedAccount`, `address = sysvar::slot_hashes::ID`) | raw read, §5.4 |
| `payout` | — | `caller` (signer) · `circle` (m) · `round` (m) · `winner_member` (m, `index == round.winner_index`) · `vault` (m) · `destination` (m, `owner == winner_member.wallet`) · `mint` · `token_program` | completes the circle when no seat can still win |
| `open_next_round` | — | `payer` (signer, m) · `circle` (m) · `prev_round` (seeds with `current_round`) · `next_round` (init, m, number = `current_round + 1`) · `system_program` | require `current_round < max_members` |
| `claim_bond` | — | `wallet` (signer, m) · `circle` (m) · `member` (m, close → wallet) · `member_token` (m) · `vault` (m) · `mint` · `token_program` | `Completed` or `Cancelled` |

Vault CPIs are signed with `[b"circle", organizer, circle_id_le, [bump]]`.

### 5.3 Handler logic (normative pseudocode)

```rust
// cover_missed (FR-RND-05/06)
require!(circle.status == Active && round.status == Collecting);
require!(now > round.deadline + circle.grace_secs as i64, GraceNotOver);
let bit = 1u64 << member.index;
require!(round.expected_mask & bit != 0, NotExpectedThisRound);
let resolved = round.paid_mask | round.covered_mask | circle.defaulted_mask;
require!(resolved & bit == 0, AlreadyResolved);
let unresolved = round.expected_mask & !resolved;
require!(bit == unresolved & unresolved.wrapping_neg(), CoverOutOfOrder);   // lowest set bit
if member.bond_remaining >= circle.contribution {
    move C: bonds_held -= C; pot_held += C; round.collected += C; member.bond_remaining -= C;
    round.covered_mask |= bit; member.covered_count += 1; emit!(MissedCovered{partial:false,..});
} else {
    let r = member.bond_remaining;               // 0 <= r < C: forfeit all of it into the pot
    move r (same four counters); member.bond_remaining = 0;
    let eligible_after = circle.joined_mask & !circle.won_mask & !circle.defaulted_mask & !bit;
    if circle.won_mask & bit == 0 && eligible_after == 0 {   // last-eligible rule
        round.covered_mask |= bit; emit!(MissedCovered{partial:true, amount:r,..});
    } else {
        circle.defaulted_mask |= bit; member.status = Defaulted; emit!(MemberDefaulted{forfeited:r,..});
    }
}
```

```rust
// request_draw (FR-DRW-01/02/03/05)
require!(circle.status == Active);
match round.status {
  Collecting => require!(round_is_ready(&round, &circle), RoundNotReady),
  DrawRequested => require!(slot > round.commit_slot + SETTLE_WINDOW_SLOTS, DrawWindowStillOpen),
  _ => return err!(RoundNotCollecting),
}
let eligible = circle.joined_mask & !circle.won_mask & !circle.defaulted_mask;
require!(eligible != 0, NoEligibleMembers);
round.eligible_mask = eligible;
let (w, method) = if eligible.count_ones() == 1 { (eligible.trailing_zeros(), Sole) }
  else if circle.draw_mode == Rotation { (eligible.trailing_zeros(), Rotation) }
  else if round.draw_attempts >= MAX_DRAW_ATTEMPTS { (eligible.trailing_zeros(), Fallback) }
  else { round.draw_attempts += 1; round.request_slot = slot;
         round.commit_slot = slot + COMMIT_DELAY_SLOTS; round.status = DrawRequested;
         emit!(DrawRequested{..}); return Ok(()); };
finish_draw(&mut circle, &mut round, w, method, [0u8;32], 0);   // entropy zero for deterministic cases
```

```rust
// settle_draw (FR-DRW-04)
require!(round.status == DrawRequested, DrawNotRequested);
require!(slot > round.commit_slot, DrawTooEarly);
require!(slot <= round.commit_slot + SETTLE_WINDOW_SLOTS, DrawWindowExpired);
let data = slot_hashes.try_borrow_data()?;
let (entropy_slot, entropy) = find_entropy(&data, round.commit_slot).ok_or(SlotHashUnavailable)?;
let rnd = derive_randomness(&entropy, &circle.key(), round.number, round.eligible_mask);
let (w, _k, _n) = select_winner(round.eligible_mask, &rnd).ok_or(NoEligibleMembers)?;
finish_draw(&mut circle, &mut round, w, Lottery, entropy, entropy_slot);

fn finish_draw(..) { round.winner_index = w; round.draw_method = method; round.entropy = entropy;
  round.entropy_slot = entropy_slot; round.status = Drawn; round.settled_at = now;
  circle.won_mask |= 1 << w; emit!(DrawSettled{..}); }
```

```rust
// payout (FR-PAY-01)
require!(round.status == Drawn, RoundNotDrawn);
let amount = round.collected;
transfer_checked(vault -> destination, amount, mint.decimals) signed by Circle PDA;
circle.pot_held -= amount; round.pot = amount; round.status = PaidOut; round.paid_at = now;
winner_member.won_round = round.number; emit!(PayoutSent{..});
if circle.joined_mask & !circle.won_mask & !circle.defaulted_mask == 0 {
    circle.status = Completed; emit!(CircleCompleted{ rounds: round.number });
}
```

### 5.4 Draw module (`draw.rs`, pure Rust, unit-tested)

```rust
pub const DRAW_DOMAIN: &[u8] = b"EQUBCHAIN:DRAW:V1";
pub fn derive_randomness(entropy: &[u8;32], circle: &Pubkey, round_number: u8, eligible: u64) -> [u8;32];
//  sha256(DRAW_DOMAIN || entropy || circle || [round_number] || eligible.to_le_bytes())
pub fn nth_set_bit(mask: u64, k: u32) -> Option<u8>;               // k-th set bit from bit 0, 0-based
pub fn select_winner(eligible: u64, rnd: &[u8;32]) -> Option<(u8, u32, u32)>; // (winner, k, n); k = u64_le(rnd[..8]) % n
pub fn find_entropy(slot_hashes_data: &[u8], commit_slot: u64) -> Option<(u64, [u8;32])>;
```

`SlotHashes` raw layout: `u64 len` (LE) then `len` entries of `(u64 slot LE, [u8;32] hash)` ordered **newest first**. `find_entropy` walks from the start while `entry.slot >= commit_slot` and returns the **last** entry visited (the smallest slot ≥ `commit_slot`); it returns `None` if the first entry is `< commit_slot`. Do **not** call `SlotHashes::get()` / `Sysvar::get()` (unsupported for this sysvar). Entropy is the sysvar's recorded hash for that slot; it is stored in the round, so verification needs no archival RPC.

The TypeScript twin (`app/src/lib/equb/draw.ts`) exposes `deriveRandomness`, `nthSetBit`, `selectWinner`, `verifyRound`. Both implementations must reproduce `scripts/golden-vectors.json` (TESTING_SPEC §4).

### 5.5 Events (all `#[event]`, emitted with `emit!`)

| Event | Fields |
|---|---|
| `CircleCreated` | circle, organizer, mint, max_members u8, contribution u64, bond u64, period_secs u32, grace_secs u32, draw_mode u8, join_mode u8, metadata_hash [u8;32] |
| `InviteCreated` | circle, invitee |
| `MemberJoined` | circle, wallet, index u8, bond u64, joined_count u8 |
| `MemberLeft` | circle, wallet, index u8, refunded u64 |
| `CircleCancelled` | circle |
| `CircleActivated` | circle, activated_at i64 |
| `RoundOpened` | circle, round_number u8, opens_at i64, deadline i64, expected_mask u64 |
| `ContributionMade` | circle, round_number u8, wallet, index u8, amount u64, late bool, collected u64 |
| `MissedCovered` | circle, round_number u8, wallet, index u8, amount u64, partial bool |
| `MemberDefaulted` | circle, round_number u8, wallet, index u8, forfeited u64 |
| `DrawRequested` | circle, round_number u8, eligible_mask u64, request_slot u64, commit_slot u64, attempt u8 |
| `DrawSettled` | circle, round_number u8, winner_index u8, method u8, eligible_mask u64, entropy_slot u64, entropy [u8;32], randomness [u8;32] (zeros for deterministic methods) |
| `PayoutSent` | circle, round_number u8, winner Pubkey, amount u64, destination Pubkey |
| `CircleCompleted` | circle, rounds u8 |
| `BondClaimed` | circle, wallet, amount u64 |

### 5.6 Transaction bundles (client SDK `bundles.ts`)

| Bundle | Instructions (in order) | Used when |
|---|---|---|
| B1 `createAndJoin` | `createAssociatedTokenAccountIdempotent`, `create_circle`, `join_circle` | Wizard, organizer is a member |
| B2 `joinAndActivate` | ATA-idempotent, `join_circle`, `activate_circle` | Final seat |
| B3 `settleAndPayout` | `settle_draw`, `payout`, [`open_next_round` if `now ≥ prev.deadline`] | Lottery, after simulating `settle_draw` to learn the winner |
| B4 `deterministicPayout` | `request_draw`, `payout`, [`open_next_round`] | Rotation, Sole, Fallback |
| B5 `contribute` | ATA-idempotent, `contribute` | Every contribution |

All bundles must fit 1232 bytes and ≤ 400 k CU total (`ComputeBudgetProgram.setComputeUnitLimit` set from simulation + 20 %).

### 5.7 Compute budget targets (measure in tests; NFR-PERF-01)

`create_circle` ≤ 70 k · `join_circle` ≤ 70 k · `activate_circle` ≤ 40 k · `contribute` ≤ 50 k · `cover_missed` ≤ 20 k · `request_draw` ≤ 25 k · `settle_draw` ≤ 40 k · `payout` ≤ 50 k · `open_next_round` ≤ 40 k · `claim_bond`/`leave_circle` ≤ 50 k. These are estimates; tests print real numbers into `docs/TOOLCHAIN.md`.

## 6. Round lifecycle

```mermaid
sequenceDiagram
  participant M as Members
  participant P as equbchain program
  participant K as Anyone or keeper
  M->>P: contribute (each member, exactly C)
  Note over P: ready when every expected seat is paid, covered or defaulted
  K->>P: request_draw (snapshot eligible, commit_slot = slot + 3)
  Note over P: wait until slot is greater than commit_slot
  K->>P: settle_draw (entropy from SlotHashes, winner_index)
  K->>P: payout (pot to winner, may complete the circle)
  K->>P: open_next_round (when now is at or after the previous deadline)
```

```mermaid
stateDiagram-v2
  [*] --> Collecting
  Collecting --> DrawRequested: request_draw (Lottery, 2 or more eligible)
  Collecting --> Drawn: request_draw (Sole, Rotation, Fallback)
  DrawRequested --> DrawRequested: request_draw after window expired
  DrawRequested --> Drawn: settle_draw
  Drawn --> PaidOut: payout
  PaidOut --> [*]
```

## 7. Client architecture

- **Module boundaries** (`app/src/lib/equb/`): `constants` (mirrors Rust), `pda` (derivations), `program` (Anchor `Program` factory), `accounts` (fetch/decode + enum mapping), `ix` (instruction builders, one per instruction), `bundles` (B1–B5), `draw` (verification twin), `safety` (`safetyProfile`), `errors` (`EqubError` code → i18n key), `format` (money, time, short address), `masks` (bit helpers using `bigint`). Public signatures: `API_SPEC.md` §1.
- **Masks are `bigint` in TypeScript.** Never convert `u64` to `number`. Amounts are `bigint` base units; format with `mint.decimals`.
- **Wallet stack:** `WalletProvider` from wallet-adapter with Wallet Standard auto-detection; `mwa.ts` registers MWA inside a client effect; `demo-wallet.ts` implements a minimal adapter (in-memory `Keypair`s from `localStorage`) enabled only by `NEXT_PUBLIC_DEMO_WALLETS=true` on devnet.
- **State management:** React Query (TanStack) for RPC/Supabase reads; no global store library. Transaction status via a small `useTx` hook (idle → signing → sending → confirming → done/error).
- **Draw reveal flow (UI):** `request_draw` → poll slot until `> commit_slot` → simulate `settle_draw` → send B3 → show ceremony → link to verify page (`UI_UX_SPEC` §5.6).
- **Routing:** see `UI_UX_SPEC.md` §3. `/c/[pda]` takes the `Circle` public key; `/j/[code]` resolves a short code via Supabase to a circle PDA and redirects.

## 8. Server architecture

| Route group | Responsibility | Auth |
|---|---|---|
| `/api/ingest` | Verify a signature (success, program ID, slot), decode events, upsert mirror (`DATABASE_DESIGN.md` §6) | none (public, idempotent), rate-limited |
| `/api/keeper/tick` | Cron: re-sync active circles, run cranks, create notifications | `Authorization: Bearer CRON_SECRET` |
| `/api/keeper/crank` | Crank *one* circle once (demo safety net) | public, rate-limited per circle |
| `/api/voice` | Render allowlisted template → ElevenLabs → cache in Storage | public, rate-limited |
| `/api/faucet` | Devnet only: mint test tokens + SOL | public, rate-limited, caps |
| `/api/invites` | Create/resolve short invite codes | wallet-signed message |
| `/api/profile` | Bind Supabase user ↔ wallet; edit display name/locale | Supabase session + wallet-signed nonce |

Cron: Supabase `pg_cron` + `pg_net` (every minute) calling `/api/keeper/tick`; GitHub Actions schedule is the fallback. The tick has a 10 s budget, ≤ 20 circles and ≤ 8 transactions.

### Environment variables (single source; `.env.example` mirrors this table)

| Variable | Scope | Purpose / default |
|---|---|---|
| `NEXT_PUBLIC_CLUSTER` | client | `devnet` |
| `NEXT_PUBLIC_RPC_URL` | client | dedicated devnet RPC URL (avoid public rate limits) |
| `NEXT_PUBLIC_PROGRAM_ID` | client | from `anchor keys list` |
| `NEXT_PUBLIC_USDC_MINT` | client | test mint address (demo) or `4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU` (Circle devnet USDC) |
| `NEXT_PUBLIC_DEMO_WALLETS` | client | `true` in demo, ignored on mainnet |
| `NEXT_PUBLIC_ENABLE_MAINNET` | client | `false` (never set true without human approval) |
| `NEXT_PUBLIC_EQUB_CLIENT` | client | `mock` (in-memory client for parallel UI work, see `docs/TEAM_PLAN.md`) or `chain` (real SDK); production uses `chain` |
| `NEXT_PUBLIC_APP_URL` | client | canonical origin (MWA identity, invite links) |
| `NEXT_PUBLIC_SUPABASE_URL`, `NEXT_PUBLIC_SUPABASE_ANON_KEY` | client | Supabase public keys |
| `SUPABASE_SERVICE_ROLE_KEY` | server | mirror writes |
| `ELEVENLABS_API_KEY`, `ELEVENLABS_VOICE_ID_EN`, `ELEVENLABS_VOICE_ID_AM`, `ELEVENLABS_MODEL_ID` | server | voice (`eleven_v4`) |
| `FAUCET_SECRET_KEY` | server | test-mint authority + SOL source (devnet-only keypair, JSON array) |
| `KEEPER_SECRET_KEY` | server | keeper fee payer (devnet-only keypair) |
| `CRON_SECRET` | server | bearer for `/api/keeper/tick` |

## 9. Security and threat model

| Threat | Mitigation |
|---|---|
| Malicious organizer sets harsh or unfair rules | Parameters are public, immutable, shown on a consent screen; organizer has no later powers (BR-10) |
| Win-and-run; sybil seats | Bond + coverage meter + exposure disclosure; InviteOnly mode; ascending `cover_missed`; defaulted seats lose eligibility |
| Draw grinding by caller | Eligible set snapshotted before the commit slot; seed from a future slot; permissionless settle; window and attempt cap |
| Validator bias of slot hash | Documented limitation (FR-DRW-08); VRF adapter is the P2 upgrade |
| Account substitution / fake token accounts | Seeds, `has_one`, `address`, `token::mint`, owner checks; `transfer_checked`; vault address stored in `Circle` |
| Arithmetic errors | Checked math; masks use `u64` with `N ≤ 32` |
| Forged or replayed ingest | Server re-fetches the transaction, checks `err == null`, program ID and event decoding; `UNIQUE(signature, event_index)` |
| Service-role key leak | `server-only` modules; keys absent from the client bundle; CI grep for `SERVICE_ROLE` in `.next/static` |
| Faucet drain / TTS abuse | Devnet-only, per-IP and per-wallet limits, daily caps, template allowlist, ≤ 400 chars |
| XSS / clickjacking | React escaping; no `dangerouslySetInnerHTML`; CSP and `frame-ancestors 'none'` headers |
| Frozen token account | `payout` accepts any destination owned by the winner; funds remain safe in the vault |
| Dust donations to vault | INV-01 uses `≥`; donations are unrecoverable and never counted |
| Clock skew | Deadlines use `Clock.unix_timestamp`; grace period absorbs minor skew |
| Upgrade authority abuse | Devnet only; documented; mainnet needs multisig/immutability (NFR-SEC-05) |

## 10. Deployment and operations

1. `anchor build` → `anchor keys sync` → `anchor deploy --provider.cluster devnet`; copy the IDL (`pnpm sync:idl`).
2. `pnpm tsx scripts/create-test-mint.ts` → set `NEXT_PUBLIC_USDC_MINT`, `FAUCET_SECRET_KEY`.
3. `supabase db push` (migrations) → set env in Vercel → deploy.
4. Enable cron; smoke test with the "Quick demo" flow (FR-DEMO-03).
5. Fund `KEEPER_SECRET_KEY` and `FAUCET_SECRET_KEY` with devnet SOL (≥ 5 SOL each; use airdrop or the Solana faucet).

## 11. Known limitations (state them in the README and the pitch)

Lottery entropy is demo-grade; `Round` rent is not reclaimed; one mint (classic SPL) per circle; max 32 seats; keeper depends on cron availability but is never required; Amharic strings are draft; real regulatory approval does not exist.
