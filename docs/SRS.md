# EqubChain — Software Requirements Specification (SRS)

| | |
|---|---|
| **Version** | 1.0 (2026-11-28) |
| **Authority** | Highest-precedence document. If any other file contradicts this one, this one wins. |
| **Audience** | AI coding agent. Every requirement is testable and has a stable ID. |
| **Companions** | `PRD.md` (why) · `ARCHITECTURE.md` (how) · `DATABASE_DESIGN.md` · `API_SPEC.md` · `UI_UX_SPEC.md` · `IMPLEMENTATION_PLAN.md` · `TESTING_SPEC.md` |

## 0. How to read this document

- **shall / shall not** = mandatory; **should** = strong default, deviate only with a written reason in `docs/OPEN_ISSUES.md`; **may** = optional.
- **IDs are permanent.** Never renumber. Prefixes: `BR` business rule · `FR` functional · `NFR` non-functional · `INV` invariant · `ERR` error · `AC` acceptance criterion.
- **Priority:** P0 = required for the demo; P1 = ship if time allows (cut first); P2 = roadmap, do not build unless asked.
- **Canonical names** (§1) are used verbatim in code, SQL, routes, UI keys and tests. Do not invent synonyms.
- **Units:** token amounts are `u64` base units (devnet USDC = 6 decimals, so `20 USDC = 20_000_000`); time is Unix seconds (`i64`) from the Solana `Clock`; slots are `u64`. Seat/bit numbering is **0-based**; round numbers are **1-based**.

## 1. Canonical names and constants

### 1.1 Program, instructions, accounts

| Kind | Canonical names |
|---|---|
| Program | `equbchain` (Anchor). Cargo feature `demo` (off by default). |
| Instructions (13) | `create_circle` · `create_invite` · `join_circle` · `leave_circle` · `cancel_circle` · `activate_circle` · `contribute` · `cover_missed` · `request_draw` · `settle_draw` · `payout` · `open_next_round` · `claim_bond` |
| Accounts (PDAs) | `Circle` seeds `["circle", organizer, circle_id_u64_le]` · `Member` seeds `["member", circle, wallet]` · `Round` seeds `["round", circle, round_number_u8]` · `Invite` seeds `["invite", circle, invitee]` · vault (SPL token account) seeds `["vault", circle]`, authority = `Circle` PDA |
| Enums | `CircleStatus {Forming, Active, Completed, Cancelled}` · `RoundStatus {Collecting, DrawRequested, Drawn, PaidOut}` · `MemberStatus {Active, Defaulted}` · `DrawMode {Lottery, Rotation}` · `JoinMode {Open, InviteOnly}` · `DrawMethod {Lottery, Rotation, Sole, Fallback}` |
| Events (15) | `CircleCreated` · `InviteCreated` · `MemberJoined` · `MemberLeft` · `CircleCancelled` · `CircleActivated` · `RoundOpened` · `ContributionMade` · `MissedCovered` · `MemberDefaulted` · `DrawRequested` · `DrawSettled` · `PayoutSent` · `CircleCompleted` · `BondClaimed` |
| Error enum | `EqubError` (§9). Codes start at 6000 in the listed order. |

### 1.2 Constants (shall appear as named `const` in `programs/equbchain/src/constants.rs` and mirrored in `app/src/lib/equb/constants.ts`)

| Name | Value | Meaning |
|---|---|---|
| `MIN_MEMBERS` / `MAX_MEMBERS` | 2 / 32 | Seats per circle |
| `WEEK_SECS` / `MONTH_SECS` | 604_800 / 2_592_000 | Only allowed periods in production builds (month = 30 days) |
| `DEMO_MIN_PERIOD_SECS` | 30 | Minimum period when built with feature `demo` |
| `COMMIT_DELAY_SLOTS` | 3 | `commit_slot = current_slot + 3` |
| `SETTLE_WINDOW_SLOTS` | 150 | Window after `commit_slot` in which `settle_draw` is valid |
| `MAX_DRAW_ATTEMPTS` | 5 | After this many expired attempts the next request resolves as `Fallback` |
| `DRAW_DOMAIN` | ASCII `EQUBCHAIN:DRAW:V1` (17 bytes) | Domain separation for the draw hash |
| `METADATA_DOMAIN` | ASCII `EQUBCHAIN:META:V1` | Prefix of the metadata hash preimage (§FR-CIR-04) |
| `NO_WINNER` | 255 | `winner_index` sentinel |

## 2. Product context

**System** = Solana program + Next.js PWA + Supabase + three server route groups (ingest, keeper, voice/faucet). **Chain is the source of truth** for money, membership, rounds and winners; Supabase stores presentation data and a *verified mirror* of chain data.

| Actor | Description | Capabilities |
|---|---|---|
| **Organizer** | Wallet that created the circle | Create; invite (InviteOnly); cancel while `Forming`. No powers afterwards. |
| **Member** | Wallet holding a seat | Join, leave (Forming), contribute, claim bond; may also crank. |
| **Cranker** | *Any* wallet or the **keeper** | Call `activate_circle`, `cover_missed`, `request_draw`, `settle_draw`, `payout`, `open_next_round`. |
| **Visitor** | No wallet | Read circles, verify draws. |
| **Keeper** | Server-side wallet driven by cron | Same powers as any cranker; never custodial. |

External systems: Solana RPC (devnet), SPL Token program, Associated Token program, SlotHashes sysvar, Supabase (Auth, Postgres, Realtime, Storage), ElevenLabs TTS API, Wallet Standard / Mobile Wallet Adapter.

Assumptions: devnet only (`NFR-COMP-01`); one mint per circle, classic SPL Token program (no Token-2022); wallets sign every member action; no PII beyond an optional display name.

## 3. Domain model and state machines

### 3.1 Circle

`Forming --activate_circle--> Active --payout (no eligible seat remains)--> Completed`; `Forming --cancel_circle--> Cancelled`. No other transitions exist (INV-11).

### 3.2 Round (exactly one non-`PaidOut` round exists at a time while `Active`)

`Collecting --request_draw (Lottery, ≥2 eligible)--> DrawRequested --settle_draw--> Drawn --payout--> PaidOut`
`Collecting --request_draw (Rotation, Sole, Fallback)--> Drawn` (no commit phase)
`DrawRequested --request_draw after expiry--> DrawRequested` (attempt counter +1)

### 3.3 Member

`Active --cover_missed (bond < C and not last eligible)--> Defaulted` (terminal; INV-05). A `Member` account disappears on `leave_circle` / `claim_bond`.

### 3.4 Bitmaps

All masks are `u64`; bit *i* = seat *i*. `full(N) = (1<<N) − 1`.

| Mask | Owner account | Meaning |
|---|---|---|
| `joined_mask` | `Circle` | Seats taken |
| `won_mask` | `Circle` | Seats that already won (set at `settle_draw`/deterministic draw) |
| `defaulted_mask` | `Circle` | Seats flagged `Defaulted` |
| `expected_mask` | `Round` | Seats that owe `C` this round = `joined_mask & ~defaulted_mask` at round open |
| `paid_mask` | `Round` | Paid their own `C` |
| `covered_mask` | `Round` | Missed, fully covered from bond |
| `eligible_mask` | `Round` | Snapshot taken at `request_draw` = `joined_mask & ~won_mask & ~defaulted_mask` |

A round is **ready** iff `expected_mask & ~(paid_mask | covered_mask | defaulted_mask) == 0`.

## 4. Business rules

| ID | Rule |
|---|---|
| BR-01 | **Zero-interest.** Over a completed circle each non-defaulted member pays `N×C` and receives exactly one pot. The protocol charges **no fee**. |
| BR-02 | **Exposure.** If the member who wins round *r* stops paying, the maximum unpaid obligation is `E(r) = (N − r) × C` (round-1 worst case `(N−1)×C`). |
| BR-03 | **Coverage ratio** `ρ = B / ((N−1)×C)` (the denominator is never 0 because `N ≥ 2` and `C > 0`). **Tier:** `None` if `B=0`; `Light` if `ρ < 0.20`; `Moderate` if `0.20 ≤ ρ < 0.50`; `Strong` if `ρ ≥ 0.50`. Tiers are advisory heuristics, never guarantees. |
| BR-04 | **Bond cover.** A member's bond fully covers `floor(B / C)` missed contributions. |
| BR-05 | **Default loss.** The defaulter's bond is consumed first; any remainder reduces the pots of *later* rounds (their winners bear it). The UI shall disclose this before joining (FR-SAF-02). |
| BR-06 | **One win per member.** A member who has won (`won_mask`) or defaulted (`defaulted_mask`) is never eligible. |
| BR-07 | **Rotation order** = ascending seat index among eligible members. **Seat** = lowest free bit of `joined_mask` at join time. |
| BR-08 | **Costs.** Organizer pays `Circle`+vault rent; each member pays `Member` rent (refunded at `claim_bond`/`leave_circle`); the caller of `activate_circle`/`open_next_round` pays `Round` rent (not refunded in MVP; ≈0.0022 SOL each — disclose in UI help). Network fees are paid by the signer. |
| BR-09 | **Pot** paid to the winner = `round.collected` (contributions + bond covers + forfeited bond remainders). It is below `N×C` only if someone defaulted. |
| BR-10 | **No admin.** No role may pause, upgrade parameters, override a winner, or withdraw funds. Parameters are immutable after creation (INV-14). |
| BR-11 | **Honest fairness label.** Lottery uses slot-hash entropy (demo-grade); the UI and docs shall say so wherever a draw is shown (FR-DRW-08). |

## 5. Functional requirements

### 5.1 Circle creation (CIR)

| ID | Pri | Requirement |
|---|---|---|
| FR-CIR-01 | P0 | `create_circle` shall create the `Circle` PDA and the vault token account (authority = `Circle`, mint = supplied classic-SPL mint) with `status = Forming`, `current_round = 0`, all masks 0. |
| FR-CIR-02 | P0 | It shall validate: `MIN_MEMBERS ≤ N ≤ MAX_MEMBERS`; `C > 0`; `period_secs ∈ {WEEK_SECS, MONTH_SECS}` (production) or `≥ DEMO_MIN_PERIOD_SECS` (feature `demo`); `grace_secs ≤ period_secs`; `bond ≤ N×C`; checked arithmetic on `N×C`. Errors: ERR-01..06. |
| FR-CIR-03 | P0 | The organizer is **not** auto-joined. The create wizard shall default "I am also a member" to ON and bundle `create_circle` + `join_circle` in one transaction. |
| FR-CIR-04 | P0 | `Circle.metadata_hash = sha256("EQUBCHAIN:META:V1\n" + name + "\n" + description)` (UTF-8, `\n` separators, name 1–40 chars, description 0–280 chars). The mirror shall refuse to display a name whose recomputed hash differs. |
| FR-CIR-05 | P1 | `cancel_circle`: organizer only, status `Forming`; sets `Cancelled`. Members then use `claim_bond`. |
| FR-CIR-06 | P0 | No instruction shall modify `organizer, mint, vault, max_members, contribution, bond, period_secs, grace_secs, draw_mode, join_mode, metadata_hash` after creation. |

### 5.2 Joining (JOI)

| ID | Pri | Requirement |
|---|---|---|
| FR-JOI-01 | P0 | `join_circle` (status `Forming`, a free seat exists) shall create `Member` (seat = lowest free bit), transfer `bond` from the member's token account to the vault with `transfer_checked` (skip if `bond=0`), set `joined_mask`, `bonds_held += bond`, and emit `MemberJoined`. |
| FR-JOI-02 | P0 | The member token account shall have `mint == circle.mint`, `owner == signer`, state `Initialized` (not frozen) even when `bond = 0`. Error ERR-12. |
| FR-JOI-03 | P1 | If `join_mode = InviteOnly`, an `Invite(circle, signer)` account shall exist; it is closed on join (rent to the joiner). Else ERR-11. |
| FR-JOI-04 | P0 | One seat per wallet per circle (PDA uniqueness). A wallet may join many circles. |
| FR-JOI-05 | P1 | `leave_circle`: status `Forming` only; refunds `member.bond_remaining` (= full bond), clears the seat bit, closes `Member` (rent to the member), emits `MemberLeft`. |
| FR-JOI-06 | P1 | `create_invite`: organizer only, status `Forming`, `join_mode = InviteOnly`; creates `Invite`; emits `InviteCreated`. |
| FR-JOI-07 | P0 | `activate_circle` (permissionless) shall require `Forming` and `joined_mask == full(N)`; set `Active`, `activated_at = now`, `current_round = 1`; create `Round 1` (`opens_at = now`, `deadline = now + period_secs`, `expected_mask = full(N)`, `Collecting`); emit `CircleActivated` and `RoundOpened`. Error ERR-13 if not full. The client shall bundle it after the final `join_circle`. |

### 5.3 Rounds and contributions (RND)

| ID | Pri | Requirement |
|---|---|---|
| FR-RND-01 | P0 | `contribute` shall require `Round.status = Collecting`, signer's bit in `expected_mask` and not in `paid_mask ∪ covered_mask ∪ defaulted_mask`; transfer exactly `C` to the vault; set the `paid_mask` bit; `collected += C`; `pot_held += C`; `contributions_paid += 1`; `late_count += 1` if `now > deadline`; emit `ContributionMade`. |
| FR-RND-02 | P0 | Contributions are accepted after the deadline and after grace until the member's slot is resolved by `cover_missed`. |
| FR-RND-03 | P0 | Partial or over-payment is impossible: the amount is fixed by the program, not an argument. |
| FR-RND-04 | P0 | `deadline = opens_at + period_secs`; **grace ends** at `deadline + grace_secs`. |
| FR-RND-05 | P1 | `cover_missed` (permissionless) shall require `Collecting`, `now > deadline + grace_secs`, target member expected and unresolved **and the lowest-index unresolved member** (ascending order makes outcomes deterministic and un-gameable; else ERR-30). **If** `bond_remaining ≥ C`: debit `C` from the bond → `covered_mask`, `collected += C`, `bonds_held -= C`, `pot_held += C`, `covered_count += 1`, emit `MissedCovered`. **Else** (bond < C): forfeit the whole remainder `R` into the pot (`collected += R`, `bonds_held -= R`, `pot_held += R`, `bond_remaining = 0`), set `Defaulted` and `defaulted_mask` (subject to FR-RND-06), emit `MemberDefaulted`. |
| FR-RND-06 | P1 | **Last-eligible rule.** If flagging the target `Defaulted` would leave **no eligible member** (target is the only non-winner, non-defaulted seat), the target shall **not** be flagged; their remainder is forfeited into the pot, they stay eligible and win a pot that is short by their own unpaid share (no one else is harmed). They are marked resolved for this round by setting their `covered_mask` bit, and `MissedCovered` is emitted with `partial = true`. |
| FR-RND-07 | P0 | Readiness is defined in §3.4. `request_draw` shall reject unready rounds (ERR-18). |
| FR-RND-08 | P1 | `Defaulted` members are excluded from `expected_mask` of later rounds and from eligibility. |
| FR-RND-09 | P0 | `open_next_round` (permissionless) shall require circle `Active`, the current round `PaidOut` (ERR-26) and `now ≥ prev.deadline` (ERR-27); it creates `Round(current_round+1)` with `opens_at = now`, `deadline = now + period_secs`, `expected_mask = joined_mask & ~defaulted_mask`; `current_round += 1`; emits `RoundOpened`. An `Active` circle always has at least one seat that can still win, because completion is evaluated inside `payout`. |

### 5.4 Draw (DRW)

| ID | Pri | Requirement |
|---|---|---|
| FR-DRW-01 | P0 | `request_draw` (permissionless) requires `Active`, round `Collecting` and ready. It snapshots `eligible_mask = joined & ~won & ~defaulted` into the round. `popcount(eligible_mask) ≥ 1` always (INV-15); otherwise ERR-25. |
| FR-DRW-02 | P0 | **Lottery with ≥ 2 eligible:** set `commit_slot = slot + COMMIT_DELAY_SLOTS`, `request_slot = slot`, `draw_attempts += 1`, `status = DrawRequested`; emit `DrawRequested`. |
| FR-DRW-03 | P0 | **Deterministic cases** resolve inside `request_draw` with no commit, checked in this order: exactly one eligible → that seat (method `Sole`, any draw mode); else `Rotation` mode → lowest set bit of `eligible_mask` (method `Rotation`). Then status `Drawn`, set the seat's bit in `won_mask`, emit `DrawSettled`. |
| FR-DRW-04 | P0 | `settle_draw` (permissionless) requires `DrawRequested` and `commit_slot < slot ≤ commit_slot + SETTLE_WINDOW_SLOTS`. **Algorithm (normative):** `entropy` = hash of the SlotHashes entry with the **smallest slot ≥ commit_slot** (record `entropy_slot`); `randomness = sha256(DRAW_DOMAIN ‖ entropy[32] ‖ circle_pubkey[32] ‖ round_number[1] ‖ eligible_mask as u64 little-endian[8])`; `n = popcount(eligible_mask)`; `k = u64_le(randomness[0..8]) mod n`; `winner_index` = position of the *k-th* (0-based, from bit 0) set bit. Set `status = Drawn`, `winner_index`, set the seat's bit in `won_mask`, emit `DrawSettled`. (The winner's wallet is resolved from the `Member` account with that index at `payout`.) SlotHashes shall be read as raw sysvar account data (or `PodSlotHashes`), never via `Sysvar::get()`. Golden vectors: `TESTING_SPEC.md` §4. |
| FR-DRW-05 | P1 | If status is `DrawRequested` and `slot > commit_slot + SETTLE_WINDOW_SLOTS`, `request_draw` may be called again: new snapshot, new `commit_slot`, `draw_attempts += 1`. If `draw_attempts ≥ MAX_DRAW_ATTEMPTS` the call resolves deterministically as lowest eligible seat with method `Fallback`. Calling earlier fails with ERR-22. |
| FR-DRW-06 | P0 | **Draw receipt.** The `Round` account and the events shall store/emit every input and output: `eligible_mask, request_slot, commit_slot, entropy_slot, entropy, draw_method, draw_attempts, winner_index`. |
| FR-DRW-07 | P0 | A recorded winner is final; `won_mask` bits are never cleared (INV-04/13). |
| FR-DRW-08 | P0 | Wherever a Lottery result is displayed, the UI shall show a "How fair is this?" note: *entropy comes from a future Solana slot hash chosen after the eligible set was locked; a block producer with a large stake in the outcome could in theory influence it; an oracle-grade VRF is planned.* |

### 5.5 Payout and completion (PAY, CLS)

| ID | Pri | Requirement |
|---|---|---|
| FR-PAY-01 | P0 | `payout` (permissionless) requires round `Drawn` and the `Member` account whose `index == round.winner_index`; transfers `round.collected` from the vault to the destination with `transfer_checked` signed by the `Circle` PDA; `pot = collected`; `pot_held -= pot`; `status = PaidOut`; `paid_at = now`; `member.won_round = round.number`; emit `PayoutSent`. **If `joined_mask & ~won_mask & ~defaulted_mask == 0` after this payout, it also sets the circle `Completed` and emits `CircleCompleted`.** |
| FR-PAY-02 | P0 | Destination shall satisfy `mint == circle.mint` and `owner == winner_member.wallet`. If the transfer fails (e.g., frozen account), the round stays `Drawn`; funds stay safe in the vault; `payout` can be retried with any valid destination. |
| FR-PAY-03 | P0 | One user gesture shall lead to payout without extra steps. **Lottery:** the client simulates `settle_draw` to learn `winner_index`, then sends `settle_draw` + `payout` (+ `open_next_round` when `now ≥ prev.deadline`) in one transaction; if simulation or the bundle fails it falls back to two sequential transactions. **Deterministic draws:** the client computes the winner from chain state and bundles `request_draw` + `payout`. A keeper may perform the same steps (FR-SYN-02). |
| FR-PAY-04 | P0 | Tokens leave the vault **only** through `payout`, `claim_bond`, `leave_circle` (INV-02). |
| FR-CLS-01 | P0 | Completion happens inside `payout` (FR-PAY-01). After `Completed`, no instruction other than `claim_bond` succeeds for members. |
| FR-CLS-02 | P0 | `claim_bond` (member signs) requires `Completed` or `Cancelled`; transfers `member.bond_remaining` to the member's token account (skip transfer if 0), `bonds_held -= amount`, closes `Member` (rent to member), emits `BondClaimed`. |

### 5.6 Safety, consent, verification (SAF, VER)

| ID | Pri | Requirement |
|---|---|---|
| FR-SAF-01 | P0 | The create-wizard review step and the join screen shall show: exposure table `E(1..N)`, coverage ratio, tier (BR-02/03). Pure function `safetyProfile(N, C, B)` in `app/src/lib/equb/safety.ts` with golden tests. |
| FR-SAF-02 | P0 | Join requires an explicit consent checkbox after showing: total commitment `N×C`, bond (refundable), schedule, draw mode, worst-case exposure, who bears default loss (BR-05), "test tokens only" notice (when not mainnet). The "Join" button stays disabled until checked. |
| FR-SAF-03 | P1 | The circle page shows a live "bond health" bar: `bonds_held ÷ E(current_round)`. |
| FR-VER-01 | P0 | Route `/c/[pda]/round/[n]/verify` shall read `Circle` + `Round` **directly from chain**, recompute the winner with an independent TypeScript implementation, and show ✓/✗, all inputs, the formula, and explorer links. |
| FR-VER-02 | P0 | Verification works without a wallet and without Supabase. |
| FR-VER-03 | P1 | "Copy receipt" exports JSON of the draw receipt (FR-DRW-06). |

### 5.7 Wallet, demo, auth (WAL, DEMO, AUT)

| ID | Pri | Requirement |
|---|---|---|
| FR-WAL-01 | P0 | Connect via Wallet Standard (Phantom, Solflare, Backpack). |
| FR-WAL-02 | P0 | On Android Chrome, register Mobile Wallet Adapter via `@solana-mobile/wallet-standard-mobile` `registerMwa`, **client-side only** (inside `useEffect`). |
| FR-WAL-03 | P0 | **Demo Wallets**: with `NEXT_PUBLIC_DEMO_WALLETS=true` on devnet, expose three in-browser keypairs ("Selam", "Abebe", "Hanna") persisted in `localStorage`, a switcher, and silent signing. Shows banner "Demo wallets — not secure". Never available on mainnet. |
| FR-WAL-04 | P0 | **Cluster guard**: write actions are disabled unless the RPC cluster is devnet or `NEXT_PUBLIC_ENABLE_MAINNET=true` (default false). |
| FR-DEMO-01 | P0 | Feature `demo` allows `period_secs ≥ 30`. The "Demo preset" fills N=3, C=10, bond=10, period=60 s, grace=20 s, Lottery, Open. |
| FR-DEMO-02 | P0 | `POST /api/faucet` mints test tokens (our own test mint) and tops up SOL for a given wallet; devnet only; rate-limited (API_SPEC). |
| FR-DEMO-03 | P1 | "Quick demo" button creates a demo circle and joins the two other demo wallets automatically. |
| FR-AUT-01 | P1 | Optional Sign-in with Solana (Supabase `signInWithWeb3`) is required only for private data (notifications, profile edit, invite codes). Public data needs no sign-in. |
| FR-AUT-02 | P1 | Profile: display name (≤ 24 chars), avatar URL or preset, locale `en` or `am`. |

### 5.8 Activity, reminders, voice, sync (ACT, SYN)

| ID | Pri | Requirement |
|---|---|---|
| FR-ACT-01 | P1 | Activity feed rows are created **only** from verified chain events (FR-SYN-01) and pushed to clients via Supabase Realtime. |
| FR-ACT-02 | P1 | Notifications (kinds): `round_opened`, `due_soon`, `late`, `draw_ready`, `you_won`, `payout_sent`, `circle_completed`, `bond_covered`. `due_soon` fires at 25 % of the period remaining (and ≤ 24 h). |
| FR-ACT-03 | P2 | Web Push delivery. |
| FR-ACT-04 | P1 | `POST /api/voice` renders a template (EN or AM) with ElevenLabs model `eleven_v4`, output `mp3_22050_32`, cached in Storage `voice-clips` by `sha256(locale‖voice_id‖model‖text)`; second request returns the cached clip. |
| FR-ACT-05 | P1 | Only server-side templates can be spoken (no arbitrary text); text ≤ 400 characters. |
| FR-SYN-01 | P1 | `POST /api/ingest {signature}` shall fetch the transaction, require success and program-ID match, decode events, and upsert mirror tables with the service role. Anything else is rejected. |
| FR-SYN-02 | P1 | `POST /api/keeper/tick` (cron, secret-protected) re-syncs active circles from chain and cranks deterministic transitions (`cover_missed`, `request_draw`, `settle_draw`, `payout`, `open_next_round`). |

### 5.9 Experience (UX, I18, PWA, EVT)

| ID | Pri | Requirement |
|---|---|---|
| FR-UX-01 | P0 | Mobile-first (360 px baseline), tap targets ≥ 44 px, every async view has loading, empty and error states. |
| FR-UX-02 | P0 | After a signed transaction, the UI shows pending → confirmed with an explorer link; failures show the human message mapped from `EqubError` (UI_UX_SPEC §8). |
| FR-I18-01 | P1 | English and Amharic UI via a dictionary; language toggle persisted; Ethiopic font loaded. Amharic strings are drafts needing native review. |
| FR-PWA-01 | P1 | Web app manifest + service worker; installable on Android. |
| FR-EVT-01 | P0 | Every state-changing instruction shall `emit!` its event (§1.1) including `circle` pubkey and `round_number` where applicable. |

## 6. Invariants (shall hold after every instruction; tested)

| ID | Invariant |
|---|---|
| INV-01 | `vault.amount ≥ bonds_held + pot_held` (equality unless someone donated tokens directly to the vault; donations are unrecoverable). |
| INV-02 | Tokens leave the vault only via `payout`, `claim_bond`, `leave_circle`. |
| INV-03 | `popcount(joined_mask) ≤ max_members`; `Active/Completed ⇒ joined_mask == full(N)`. |
| INV-04 | `won_mask ⊆ joined_mask`; `popcount(won_mask)` = number of rounds in `Drawn/PaidOut`. |
| INV-05 | `defaulted_mask` is monotonic (bits never cleared) and `defaulted_mask ∩ eligible_mask = ∅`. |
| INV-06 | `paid_mask ∩ covered_mask = ∅`, both ⊆ `expected_mask`. |
| INV-07 | `round.collected ≤ popcount(expected_mask) × C`. |
| INV-08 | `Σ member.bond_remaining == circle.bonds_held`. |
| INV-09 | Round status only moves forward (`DrawRequested → DrawRequested` re-request excepted). |
| INV-10 | Rounds `< current_round` are `PaidOut`; round `current_round` is the only open one. |
| INV-11 | Circle transitions only as in §3.1. |
| INV-12 | After `PaidOut`: `round.pot == round.collected ≤ N×C`. |
| INV-13 | A seat wins at most once. |
| INV-14 | Circle parameters are immutable (FR-CIR-06). |
| INV-15 | At `request_draw`, `popcount(eligible_mask) ≥ 1` (guaranteed by FR-RND-06 and the completion rule in FR-PAY-01). |

## 7. Non-functional requirements

| ID | Pri | Requirement |
|---|---|---|
| NFR-PERF-01 | P0 | Each instruction ≤ 100 k compute units (hard cap 200 k); bundled transactions ≤ 1232 bytes. |
| NFR-PERF-02 | P1 | Lighthouse mobile: LCP ≤ 2.5 s on `/`; circle page interactive ≤ 3 s after RPC responds. |
| NFR-SEC-01 | P0 | No secret keys or API keys in the repository or in `NEXT_PUBLIC_*` variables; only `.env.example` is committed. Server-only: `SUPABASE_SERVICE_ROLE_KEY`, `ELEVENLABS_API_KEY`, `FAUCET_SECRET_KEY`, `KEEPER_SECRET_KEY`, `CRON_SECRET`. |
| NFR-SEC-02 | P0 | Program: checked arithmetic; no `unwrap`/`expect` in instruction paths; every account validated by owner/seeds/`has_one`/address constraints; canonical bumps stored; `transfer_checked` only; token program pinned to classic SPL Token; no `remaining_accounts` for authority decisions. |
| NFR-SEC-03 | P0 | Off-chain mirror: writes only through server routes holding the service role **after** on-chain verification; RLS gives clients `SELECT` on mirrored tables only; private tables are owner-only. |
| NFR-SEC-04 | P1 | Routes are rate-limited (IP and wallet), validate input with a schema, and cap body size (≤ 4 KB). |
| NFR-SEC-05 | P0 | The program has no admin instruction. Upgrade authority (team key on devnet) is documented in README; mainnet requires a multisig/immutability decision by humans. |
| NFR-REL-01 | P1 | RPC failures retry with exponential backoff (max 3); UI shows a stale-data badge. |
| NFR-REL-02 | P0 | Every crank instruction is safe to call twice: the second call fails with a deterministic `EqubError`; it never double-pays. |
| NFR-USA-01 | P0 | Primary action reachable in ≤ 3 taps from the circle page; no jargon ("PDA", "lamports") in user-facing copy. |
| NFR-ACC-01 | P1 | WCAG 2.2 AA contrast, visible focus, labelled controls, `prefers-reduced-motion` respected; Lighthouse accessibility ≥ 90. |
| NFR-COMP-01 | P0 | When the cluster is not mainnet, every page shows "Test tokens — no real value". |
| NFR-COMP-02 | P0 | No claim of regulatory approval anywhere; footer disclaimer: prototype, not financial or legal advice. |
| NFR-COMP-03 | P0 | Settlement mint is configuration (`NEXT_PUBLIC_USDC_MINT`); the program is mint-agnostic. |
| NFR-COMP-04 | P1 | Data minimisation: wallet address, optional display name, locale only. No location, phone, or national ID. |
| NFR-MNT-01 | P0 | Lint, format, type-check and tests run in CI and locally with one command each (`AGENTS.md`). |
| NFR-OBS-01 | P1 | Server routes log structured JSON (no secrets); program emits events for every transition. |

## 8. Interfaces (summary; details in `ARCHITECTURE.md` and `API_SPEC.md`)

| Interface | Standard |
|---|---|
| Program ↔ client | Anchor IDL; TypeScript client `@anchor-lang/core` with `@solana/web3.js@^1.98.4` |
| Client ↔ Supabase | `@supabase/supabase-js` (RLS-protected reads, Realtime) |
| Client ↔ server | Next.js route handlers (JSON) |
| Server ↔ ElevenLabs | REST text-to-speech |
| Wallets | Wallet Standard, Mobile Wallet Adapter, Demo Wallets adapter |

## 9. Error catalogue

Codes are `6000 + (ERR number − 1)`. The enum order in `errors.rs` shall match this table exactly.

| ERR | Code | `EqubError::` | Raised when | UI key (`errors.*`) |
|---|---|---|---|---|
| ERR-01 | 6000 | `InvalidMemberCount` | `N` outside 2..=32 | `invalidMemberCount` |
| ERR-02 | 6001 | `InvalidContribution` | `C == 0` | `invalidContribution` |
| ERR-03 | 6002 | `InvalidPeriod` | period not allowed in this build | `invalidPeriod` |
| ERR-04 | 6003 | `InvalidGrace` | `grace_secs > period_secs` | `invalidGrace` |
| ERR-05 | 6004 | `InvalidBond` | `bond > N×C` | `invalidBond` |
| ERR-06 | 6005 | `MathOverflow` | checked arithmetic failed | `mathOverflow` |
| ERR-07 | 6006 | `NotOrganizer` | signer is not `circle.organizer` | `notOrganizer` |
| ERR-08 | 6007 | `CircleNotForming` | action requires `Forming` | `circleNotForming` |
| ERR-09 | 6008 | `CircleNotActive` | action requires `Active` | `circleNotActive` |
| ERR-10 | 6009 | `CircleFull` | no free seat | `circleFull` |
| ERR-11 | 6010 | `NotInvited` | `InviteOnly` without invite | `notInvited` |
| ERR-12 | 6011 | `InvalidTokenAccount` | wrong mint/owner or frozen | `invalidTokenAccount` |
| ERR-13 | 6012 | `NotReadyToActivate` | `joined_mask != full(N)` | `notReadyToActivate` |
| ERR-14 | 6013 | `NotExpectedThisRound` | member not in `expected_mask` | `notExpectedThisRound` |
| ERR-15 | 6014 | `AlreadyResolved` | paid/covered/defaulted already | `alreadyResolved` |
| ERR-16 | 6015 | `RoundNotCollecting` | round status ≠ `Collecting` | `roundNotCollecting` |
| ERR-17 | 6016 | `GraceNotOver` | `now ≤ deadline + grace` | `graceNotOver` |
| ERR-18 | 6017 | `RoundNotReady` | unresolved expected members remain | `roundNotReady` |
| ERR-19 | 6018 | `DrawNotRequested` | `settle_draw` without request | `drawNotRequested` |
| ERR-20 | 6019 | `DrawTooEarly` | `slot ≤ commit_slot` | `drawTooEarly` |
| ERR-21 | 6020 | `DrawWindowExpired` | `slot > commit_slot + window` | `drawWindowExpired` |
| ERR-22 | 6021 | `DrawWindowStillOpen` | re-request before expiry | `drawWindowStillOpen` |
| ERR-23 | 6022 | `SlotHashUnavailable` | no entry with slot ≥ `commit_slot` | `slotHashUnavailable` |
| ERR-24 | 6023 | `RoundNotDrawn` | `payout` before a winner exists | `roundNotDrawn` |
| ERR-25 | 6024 | `NoEligibleMembers` | eligible set empty (unreachable by INV-15) | `noEligibleMembers` |
| ERR-26 | 6025 | `RoundNotPaidOut` | `open_next_round` before payout | `roundNotPaidOut` |
| ERR-27 | 6026 | `TooEarlyForNextRound` | `now < prev.deadline` | `tooEarlyForNextRound` |
| ERR-28 | 6027 | `NotClaimable` | circle not `Completed`/`Cancelled` | `notClaimable` |
| ERR-29 | 6028 | `WrongRound` | round account ≠ `circle.current_round` | `wrongRound` |
| ERR-30 | 6029 | `CoverOutOfOrder` | `cover_missed` target is not the lowest-index unresolved member | `coverOutOfOrder` |

## 10. Acceptance criteria (Given / When / Then)

Each AC is mapped to automated or manual tests in `TESTING_SPEC.md` §3.

| AC | Pri | Scenario |
|---|---|---|
| AC-01 | P0 | **Create.** Given valid params (N=3, C=10 USDC, B=10, period 60 s with `demo`), when the organizer calls `create_circle`, then `Circle` and vault exist, `status=Forming`, masks are 0, `CircleCreated` is emitted. |
| AC-02 | P0 | **Create validation.** N=1, N=33, C=0, `grace>period`, `bond>N×C`, and (non-`demo` build) `period=3600` each fail with ERR-01/01/02/04/05/03. |
| AC-03 | P0 | **Join.** When three wallets join, each gets seats 0,1,2 in order, bond moves to the vault, `bonds_held = 3×B`; a second join by the same wallet fails; a 4th wallet fails with ERR-10. |
| AC-04 | P0 | **Activate.** After the last join, `activate_circle` makes the circle `Active` with Round 1 `Collecting`, `expected_mask=0b111`; calling it earlier fails with ERR-13. |
| AC-05 | P0 | **Contribute.** Each member pays exactly C; second payment fails ERR-15; non-member fails; token account with wrong mint fails ERR-12; `collected` and `pot_held` match. |
| AC-06 | P0 | **Lottery draw.** With all paid, `request_draw` → status `DrawRequested`; `settle_draw` before `commit_slot` fails ERR-20; after it, winner ∈ eligible and equals the TypeScript recomputation. |
| AC-07 | P1 | **Expiry.** If `settle_draw` is not called within the window it fails ERR-21; `request_draw` re-request succeeds only after expiry (ERR-22 before); after 5 attempts the result is `Fallback`. |
| AC-08 | P0 | **Payout.** `payout` moves the pot to the winner's token account, vault balance drops by the pot, status `PaidOut`; calling twice fails ERR-24. |
| AC-09 | P0 | **Rotation.** In a Rotation circle winners are seats 0,1,2 in order; with one eligible the method is `Sole`. |
| AC-10 | P0 | **Full lifecycle (N=3).** Three rounds complete, every seat wins once, `Completed`, all members `claim_bond`, vault balance is 0, `Σ` token balances conserved. |
| AC-11 | P1 | **Cover missed.** Before `deadline+grace` → ERR-17; after, with bond ≥ C → covered, bond reduced by C, round becomes ready, draw proceeds. |
| AC-12 | P1 | **Default.** With bond < C → forfeits remainder, member `Defaulted`, excluded from eligibility; last-eligible case (FR-RND-06) keeps the member eligible and the pot short. |
| AC-13 | P0 | **Permissionless cranks.** A wallet that is not a member can successfully call `request_draw`, `settle_draw`, `payout`, `open_next_round`. |
| AC-14 | P0 | **Non-custodial.** No instruction lets the organizer withdraw; `payout` with a destination not owned by the winner fails; `claim_bond` before completion fails ERR-28. |
| AC-15 | P0 | **Verify.** For every settled round, the Verify page shows ✓ and the TypeScript derivation matches golden vectors V1–V6. |
| AC-16 | P0 | **Safety.** `safetyProfile` returns the documented numbers (TESTING_SPEC §4.4). |
| AC-17 | P0 | **Consent.** The Join button is disabled until the consent box is ticked; the summary shows all FR-SAF-02 fields. |
| AC-18 | P0 | **Demo.** With demo wallets + faucet, a clean checkout reaches "3 members joined, Round 1 funded" in ≤ 60 s (manual, timed). |
| AC-19 | P1 | **Mirror integrity.** Ingesting a valid signature makes mirror rows equal chain state; a failed tx, a foreign program tx, or a replayed signature changes nothing. |
| AC-20 | P1 | **RLS.** Anon can `SELECT` mirrored tables but cannot `INSERT/UPDATE/DELETE`; a user cannot read another wallet's notifications. |
| AC-21 | P1 | **Voice.** Amharic and English clips are produced and the second identical request is served from cache. |
| AC-22 | P0 | **MWA.** On a real Android device the app connects through Mobile Wallet Adapter and signs a `contribute` (manual, screen-recorded). |
| AC-23 | P1 | **i18n/PWA.** Language toggle switches all visible strings; Lighthouse reports installable PWA. |
| AC-24 | P1 | **Leave/cancel.** A member can `leave_circle` while `Forming` (bond refunded, seat reusable); after `cancel_circle`, `claim_bond` refunds and closes the account. |
| AC-25 | P0 | **Cluster guard.** With cluster≠devnet and mainnet disabled, write buttons are disabled and a banner explains why. |

## 11. Traceability (P0 requirements → acceptance criteria)

| Requirement group | AC |
|---|---|
| FR-CIR-01..04,06 | AC-01, AC-02 |
| FR-JOI-01,02,04,07 | AC-03, AC-04 |
| FR-RND-01..04,07,09 | AC-05, AC-10 |
| FR-DRW-01..04,06,07,08 | AC-06, AC-09, AC-15 |
| FR-PAY-01..04, FR-CLS-01,02 | AC-08, AC-10, AC-13, AC-14 |
| FR-SAF-01,02 | AC-16, AC-17 |
| FR-VER-01,02 | AC-15 |
| FR-WAL-01..04, FR-DEMO-01,02 | AC-18, AC-22, AC-25 |
| FR-EVT-01 | all program ACs (event assertions) |
| FR-UX-01,02 | AC-17, AC-18 |
| INV-01..15 | `TESTING_SPEC.md` §3.4 invariant checker run after every instruction in AC-10 |

## 12. Out of scope (do not build unless asked)

Mainnet deployment; Token-2022 mints; multiple mints per circle; fees/revenue share; seat trading; yield on idle funds; in-app fiat on/off-ramp; KYC; private amounts; governance; account-closing/rent reclamation for `Round`; native iOS; VRF adapter (P2 spike only).

## 13. Open items (do not guess; record in `docs/OPEN_ISSUES.md`)

| # | Item | Default until resolved |
|---|---|---|
| OI-1 | Dev3pack deadline, judging criteria, AI-assistance and open-source rules | Public MIT repo, code freeze 4 h before the earliest plausible deadline |
| OI-2 | Supabase Web3 JWT claim holding the wallet address | Use `profiles(user_id, wallet)` + SQL function `current_wallet()` (DATABASE_DESIGN §5); verify in task T-041 |
| OI-3 | VRF provider (ORAO / MagicBlock) devnet + Anchor 1.x compatibility | Keep slot-hash draw; document as demo-grade |
| OI-4 | Amharic copy review | Show "draft translation" flag in settings |
| OI-5 | Exact versions generated by `anchor init` (Anchor/Solana/Surfpool/LiteSVM) | Run `anchor --version`, `solana --version`; record in `docs/TOOLCHAIN.md` at T-001 |
