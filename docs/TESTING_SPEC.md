# EqubChain — Testing Specification

| | |
|---|---|
| **Version** | 1.0 (2026-11-28) |
| **Purpose** | Define *what must be verified, how, and with which exact expected values*, so implementation is provably correct against the SRS. |
| **Rule** | A requirement is "done" only when its mapped tests (§6, §7) pass. Tests are written **with** the code (same commit), not after. |
| **Golden data** | §4 is normative. Rust, TypeScript and the Python reference must all reproduce it. The same data ships as `scripts/golden-vectors.json`. |

## 1. Strategy

| Layer | Tooling | Runs | Scope |
|---|---|---|---|
| Program unit | `cargo test --lib` | every commit | `draw.rs`, `masks.rs`, size constants |
| **Program integration** | **LiteSVM** (`litesvm`, `anchor-litesvm`, `litesvm-token`), Rust tests in `programs/equbchain/tests/` | every commit; CI matrix `features: ["", "demo"]` | every instruction, invariants, security negatives |
| TS unit | Vitest in `app/` | every commit | SDK pure logic, UI logic (`primaryAction`), i18n lint |
| API/DB | Vitest + local Supabase (`supabase start`) and mocked RPC | CI + pre-release | routes, RLS, constraints |
| E2E | Playwright (Pixel 7 viewport) with Demo Wallets | pre-merge to `main`, gate C | browser happy path |
| Devnet smoke | `pnpm smoke:devnet`, `pnpm smoke:sdk` | gate A/B, before demo | real cluster behavior |
| Manual | checklists MT-* | gate D | MWA on Android, rehearsal, Amharic, audio |

Targets: every `ERR-*` triggered at least once (§5); every `INV-*` asserted after every instruction in PT-11; `app/src/lib/equb/**` line coverage ≥ 80 %; zero skipped tests without an `OPEN_ISSUES.md` entry.

## 2. Harness and environments

### 2.1 LiteSVM harness (`programs/equbchain/tests/common/mod.rs`)

Provide, and reuse everywhere:

- `Harness::new(features)` — creates LiteSVM, loads the compiled `equbchain.so` (default build or `--features demo` build chosen by env `EQUB_SO`), airdrops SOL to named wallets (`organizer`, `alice`, `bob`, `carol`, `stranger`).
- Token helpers (`litesvm-token`): `create_mint(decimals = 6)`, `create_ata(owner)`, `mint_to`, `balance(ata)`, `freeze(ata)`.
- Typed instruction senders mirroring the 13 instructions; each returns `Result<Meta, EqubErrorCode>`; failed sends must expose the **custom error number** so tests assert on codes `6000..6029` (SRS §9).
- `warp(slot, unix_ts)` — sets **both** `Clock.slot` and `Clock.unix_timestamp` consistently.
- `set_slot_hashes(entries)` — writes the **SlotHashes sysvar** with `(slot, hash)` entries (newest first), using `svm.set_sysvar`. Default helper: for each slot in `[from, to]` use `hash = sha256(slot.to_le_bytes())`. Warping alone does **not** populate SlotHashes; every draw test must call this before `settle_draw`.
- `Snapshot` + `assert_invariants` (§3.4) invoked by a wrapper `h.send(ix)` after every successful instruction in lifecycle tests.
- Event decoding: parse `Program data: <base64>` log lines, compare the first 8 bytes with `sha256("event:<Name>")[..8]`, Borsh-decode with the generated types. If `anchor-litesvm` event parsing is unreliable, keep the discriminator check and assert on account state; record the gap in `OPEN_ISSUES.md`.

### 2.2 Draw test control

A lottery test executes: `request_draw` at slot *s* → `commit_slot = s + 3` → `warp(slot = commit_slot + 1)` and `set_slot_hashes` containing entries for slots `commit_slot…commit_slot+1` → `settle_draw`. To test a **skipped commit slot**, omit the entry for `commit_slot` and assert `entropy_slot = commit_slot + 1`. The expected winner is computed with the crate's own `draw::select_winner` fed with the harness hash (already validated by UT-01).

### 2.3 TypeScript tests

Vitest with `jsdom` for components; fixtures in `app/tests/fixtures/` (recorded `getTransaction` JSON and account bytes from LiteSVM/devnet). Golden JSON is imported from `scripts/golden-vectors.json`. Randomized/property tests use fixed seeds.

### 2.4 Database tests

`supabase start` → `supabase db reset` → run Vitest suite `app/tests/db/*.test.ts` using the local anon and service keys from `supabase status`. Each test uses unique circle PDAs.

### 2.5 E2E

Playwright project "pixel7" (`devices['Pixel 7']`), base URL from env. Chain: local `solana-test-validator`/Surfpool with the program preloaded, **or** devnet. Demo Wallets with deterministic seeds; faucet route points at the same cluster. E2E covers Round 1 only (round 2 requires waiting one demo period); multi-round behavior is covered by PT-11/PT-12 and the devnet smoke scripts.

## 3. Test catalogue

### 3.1 Program integration tests (LiteSVM) — files `tests/{create,join,round,draw,payout,lifecycle,defaults,security}.rs`

| ID | Scenario | Key assertions | Covers |
|---|---|---|---|
| PT-01 | `create_circle` valid (N=3, C=10 USDC, B=10, period 60 s on `demo`, or `WEEK_SECS` on prod) | Circle fields exact; vault exists with authority = Circle; status `Forming`; masks 0; `CircleCreated` | AC-01, FR-CIR-01/04/06 |
| PT-02 | Validation matrix | N=1/33 → 6000; C=0 → 6001; period 3600 (prod build) → 6002; grace>period → 6003; bond>N×C → 6004; N×C overflow (C = u64::MAX/2) → 6005; `demo` build accepts 30 and rejects 29 | AC-02, FR-CIR-02 |
| PT-03 | Three `join_circle` calls | seats 0,1,2; bond moved; `bonds_held = 3B`; `Member` fields; `MemberJoined` | AC-03, FR-JOI-01/04 |
| PT-04 | `join_circle` and `create_invite` failures | duplicate wallet; 4th wallet → 6009; join after activation → 6007; wrong-mint ATA / frozen ATA / wrong owner → 6011; InviteOnly without invite → 6010; with invite → success and invite closed; `create_invite` by non-organizer → 6006 | AC-03, FR-JOI-02/03/06 |
| PT-05 | `activate_circle` | before full → 6012; after → `Active`, `current_round = 1`, Round 1 `Collecting`, `expected_mask = 0b111`, `deadline = now + period` | AC-04, FR-JOI-07 |
| PT-06 | `contribute` | exact C moved; `paid_mask`, `collected`, `pot_held`; `late_count` increments after deadline; second pay → 6014; contribute before activation → 6008; after draw request → 6015; wrong round account → 6028; wrong-mint account → 6011; non-member fails | AC-05, FR-RND-01..03 |
| PT-07 | Lottery draw | not ready → 6017; ready → `DrawRequested`, `commit_slot = slot+3`, `eligible_mask` snapshot; `settle_draw` without request → 6018; at `slot ≤ commit_slot` → 6019; after → winner equals `draw::select_winner(...)`; `won_mask` set; `entropy` stored; `DrawSettled` | AC-06, FR-DRW-01/02/04/06/07 |
| PT-08 | Expiry and fallback | `settle_draw` after window → 6020; `request_draw` before expiry → 6021; after expiry re-request OK (attempts+1, new commit); five expiries then request → `Fallback` with lowest eligible seat; settle with no SlotHashes entry ≥ commit → 6022; skipped commit slot uses next slot | AC-07, FR-DRW-05 |
| PT-09 | `payout` | pot to winner's ATA; vault −pot; `pot_held` 0; status `PaidOut`; `member.won_round`; second call → 6023; destination with wrong owner → rejected; frozen destination → fails, round stays `Drawn`, retry with another winner-owned account succeeds | AC-08, FR-PAY-01/02 |
| PT-10 | Rotation and Sole | Rotation winners seats 0,1,2 in order with method `Rotation`; last eligible → method `Sole`; no commit phase; `request_draw` alone sets `Drawn` | AC-09, FR-DRW-03 |
| PT-11 | **Lifecycle, Lottery, N=3, C=10, B=10** | all rounds complete (round 2/3 after warping to previous deadline); each seat wins once; `Completed` after round 3 payout; all `claim_bond`; vault = 0; token conservation (§4.6); invariants after every instruction | AC-10, INV-01..15 |
| PT-12 | **Lifecycle, Rotation, N=3, B=0** | same plus no bond transfers; `claim_bond` with 0 closes the account | AC-10 |
| PT-13 | `cover_missed` | before `deadline+grace` → 6016; paid member → 6014; out-of-order target → 6029; with bond ≥ C: bond −C, `covered_mask`, `collected += C`, `MissedCovered{partial=false}`; round then ready | AC-11, FR-RND-05 |
| PT-14 | Defaults | bond < C → remainder forfeited, member `Defaulted`, `defaulted_mask`, excluded next round (`contribute` → 6013) and from eligibility; pot short; **last-eligible rule**: only remaining non-winner with bond < C is *not* flagged, stays eligible, wins a short pot, circle completes | AC-12, FR-RND-06/08, INV-05/15 |
| PT-15 | Permissionless cranks | `stranger` successfully calls `activate_circle`, `request_draw`, `settle_draw`, `payout`, `open_next_round`, `cover_missed` | AC-13, AR-4 |
| PT-16 | Non-custodial negatives | organizer cannot move vault funds by any instruction; `payout` to non-winner account fails; wrong vault address fails; forged Round account (another circle's) fails; `claim_bond` while Active → 6027; `leave_circle` while Active → 6007 | AC-14, INV-02 |
| PT-17 | `leave_circle`, `cancel_circle`, `claim_bond` | leave while Forming: bond refunded, seat bit cleared, account closed, seat reusable; cancel by non-organizer → 6006; after cancel `claim_bond` refunds and closes; cancel when Active → 6007 | AC-24, FR-JOI-05, FR-CIR-05 |
| PT-18 | `open_next_round` timing | before payout → 6025; before `prev.deadline` → 6026; after → Round n+1 with `opens_at = now`; stale `prev_round` → 6028 | FR-RND-09 |
| PT-19 | Events | each instruction emits its event(s) with correct fields (best-effort, see §2.1) | FR-EVT-01 |
| PT-20 | Compute units | measure CU for every instruction; assert ≤ budgets in ARCHITECTURE §5.7; write the table to `docs/TOOLCHAIN.md` | NFR-PERF-01 |
| PT-21 | Account sizes and rent | `8 + INIT_SPACE` equals **232 / 95 / 182 / 81** for Circle / Member / Round / Invite; rent matches §4.5 | ARCH §5.1 |
| PT-22 | Error coverage | script verifies that every code 6000..6029 appears in at least one passing negative test (parse a test-run log of error numbers) | §5 |

### 3.2 Unit tests

| ID | Target | Assertions |
|---|---|---|
| UT-01 | Rust `draw.rs` | `derive_randomness` / `select_winner` reproduce §4.1 for V1–V6 byte-for-byte |
| UT-02 | TS `draw.ts` | same vectors from `golden-vectors.json` |
| UT-03 | `nth_set_bit` both languages | §4.2 vectors; `k ≥ popcount` → `None` / `RangeError`; mask `0` → `None` |
| UT-04 | TS `safetyProfile` | all rows of §4.4 incl. boundaries 19/20 % and 49/50 %; integer math only |
| UT-05 | `masks.ts` | `bit`, `fullMask(32)`, `popcount`, `seatsOf`, `lowestSetBit` with bigint beyond 2³¹ |
| UT-06 | `parseEqubError` | Anchor error object, log string `custom program error: 0x1771`, unknown code → `null`; every ERR maps to an i18n key present in `en.json` |
| UT-07 | `primaryAction` | every row of UI_UX_SPEC §6 (table-driven) |
| UT-08 | `metadataHash` | `sha256("EQUBCHAIN:META:V1\n" + name + "\n" + description)`; Unicode (Amharic) name round-trips |
| UT-09 | i18n lint | `en.json` and `am.json` have identical key sets or `am` ⊂ `en`; no placeholder mismatches (`{amount}`); no jargon (`PDA`, `lamport`, `ATA`, `bump`, `sysvar`) in any value; no `slot`/`blockhash` outside namespace `verify` |
| UT-10 | `format.ts` | `formatAmount(20_000_000n, 6) = "20"`, `(20_500_000n, 6) = "20.5"`, `formatCountdown` cases, `shortAddress` |
| UT-11 | `verifyRound` tamper tests | start from a valid Lottery receipt (V1-style) → `ok`; then flip each: `winnerIndex`, one bit of `eligibleMask`, one byte of `entropy`, `roundNumber`, `circle` key, `commitSlot` → `ok = false` with the expected failing check id |

### 3.3 API and database tests

| ID | Target | Cases |
|---|---|---|
| AT-01 | `/api/ingest` | valid recorded tx → rows equal chain state (circles/members/rounds/activity); replay → no duplicates; failed tx → `TX_FAILED`; foreign-program tx → `WRONG_PROGRAM`; unknown signature → `TX_NOT_FOUND`; wrong `meta.name` → `META_HASH_MISMATCH`; rate limit → 429 |
| AT-02 | `/api/keeper/tick` | no bearer → 401; with bearer: performs the right next action for fixtures in each state of the decision table; respects 8-tx cap |
| AT-03 | `/api/keeper/crank` | one action max; invalid PDA → 400; rate limit |
| AT-04 | `/api/faucet` | non-devnet → 403; valid → ATA created, 100 tokens, SOL top-up; 4th request/day → 429 |
| AT-05 | `/api/voice` | unknown template → 400; first call → ElevenLabs stub called once with `eleven_v4` and `mp3_22050_32`; second call → `cached: true`, no upstream call; text > 400 chars rejected; Amharic text preserved |
| AT-06 | `/api/invites` | non-member → 403; member → code with 8 chars; 6th active code → 429/403; resolve unknown → 404 |
| AT-07 | `/api/profile` | bad signature → 401; stale timestamp → 401; valid → row upserted |
| DT-01 | RLS | `anon` select allowed on mirror tables; `anon`/`authenticated` insert/update/delete denied; user A cannot read B's notifications; `notifications` update limited to `read_at`; `sync_state`/`rate_limits` unreadable; `rate_limit_hit` not callable by `anon` |
| DT-02 | Constraints | duplicate `(signature, event_index)` rejected; partial unique seat index permits reuse after `left_at`; check constraints reject bad enums and hashes |
| DT-03 | Migrations | `supabase db reset` from scratch succeeds; `supabase db push` afterwards reports no pending migrations |

### 3.4 Invariant checker (`assert_invariants`, run after every instruction in PT-11/12/14)

```rust
let c = circle(); let rs = rounds(); let ms = members(); let vault = balance(c.vault);
assert!(vault >= c.bonds_held + c.pot_held);                                         // INV-01
assert!(c.joined_mask.count_ones() <= c.max_members as u32);                         // INV-03
if matches!(c.status, Active | Completed) { assert_eq!(c.joined_mask, full(c.max_members)); }
assert_eq!(c.won_mask & !c.joined_mask, 0);                                          // INV-04
assert_eq!(c.won_mask.count_ones() as usize, rs.iter().filter(|r| matches!(r.status, Drawn | PaidOut)).count());
assert_eq!(prev.defaulted_mask & !c.defaulted_mask, 0);                              // INV-05 monotonic
for r in &rs { assert_eq!(r.paid_mask & r.covered_mask, 0);                          // INV-06
               assert_eq!((r.paid_mask | r.covered_mask) & !r.expected_mask, 0);
               assert!(r.collected <= r.expected_mask.count_ones() as u64 * c.contribution);   // INV-07
               if r.status == PaidOut { assert_eq!(r.pot, r.collected); } }          // INV-12
assert_eq!(ms.iter().map(|m| m.bond_remaining).sum::<u64>(), c.bonds_held);          // INV-08
for r in rs.iter().filter(|r| r.number < c.current_round) { assert_eq!(r.status, PaidOut); } // INV-10
// INV-09/11: status values only move forward vs. `prev`; INV-13: winner indexes are distinct;
// INV-14: immutable parameters equal the creation snapshot; INV-15: eligible_mask != 0 at request_draw.
```

### 3.5 End-to-end tests (Playwright)

| ID | Flow | Steps / assertions |
|---|---|---|
| ET-01 | **Happy path (MDS)** | Quick demo or manual: create with demo preset → faucet → three demo wallets join (consent ticked) → circle auto-activates → each pays → ring shows 3/3 → Reveal winner → ceremony success view → winner's balance increased by the pot → Verify page shows ✓ |
| ET-02 | Consent gate | Join disabled until checkbox ticked; summary lists all FR-SAF-02 facts |
| ET-03 | Cluster guard | with `NEXT_PUBLIC_CLUSTER=mainnet-beta` and mainnet disabled, write buttons disabled and banner visible; test-token banner on devnet |
| ET-04 | Verify | page loads without wallet and with Supabase down; shows ✓; with a tampered account fixture shows ✗ and the failing check |
| ET-05 | i18n | toggle to Amharic; key strings change; fallback to English for a missing key; `lang` attribute updates |
| ET-06 | PWA/Lighthouse | installable; accessibility ≥ 90 on `/` and `/c/[pda]` |
| ET-07 | Responsive | screenshots at 360×640, 768×1024, 1280×800; no horizontal overflow |

### 3.6 Manual tests

| ID | Procedure | Pass criteria |
|---|---|---|
| MT-01 | **MWA on a real Android phone** (Chrome + Phantom/Solflare/Seeker wallet): open the production URL, connect, `contribute`, screen-record | wallet sheet opens, signature returns, transaction confirms, UI resumes (AC-22) |
| MT-02 | **Demo rehearsal** per PRD §10 script, timer running, fresh browser profile | create → join ×3 → pay ×3 → reveal → verify in ≤ 2:00, twice in a row; fallback video recorded (AC-18) |
| MT-03 | Amharic review by a native speaker of `am.json` and voice templates | corrections applied or tag "draft translation" remains (OI-4) |
| MT-04 | Listen to the six voice templates in EN and AM | intelligible, correct numbers and names, no truncation |

## 4. Golden data (normative)

### 4.1 Draw vectors (V1–V6)

`randomness = sha256("EQUBCHAIN:DRAW:V1" ‖ entropy[32] ‖ circle[32] ‖ round[1] ‖ eligible u64 LE[8])`; `k = u64_le(randomness[0..8]) mod n`; winner = k-th set bit (0-based from bit 0). Entropy/circle are given as repeated or sequential bytes.

| ID | entropy | circle | round | eligible | randomness (hex) | seed u64 LE | n | k | winner |
|---|---|---|---|---|---|---|---|---|---|
| V1 | `00 01 … 1f` | `11`×32 | 1 | 0x3ff | `f5b923a74b4497e74468d44f19734213711fa73972120a308b5bf3beb4553531` | 16687882035962034677 | 10 | 7 | **7** |
| V2 | `00 01 … 1f` | `11`×32 | 2 | 0x3fe | `a33c1965bb4215f86dd3e1d020c81c1feb7b3309392e5440d3cdbdacd24302aa` | 17876267668539522211 | 9 | 4 | **5** |
| V3 | `ab`×32 | `22`×32 | 5 | 0x294 | `87b18c65245cbc4dab6848f9e4597f9077a86236600ed3422c351c16786ab7a2` | 5601453347934351751 | 4 | 3 | **9** |
| V4 | `00 01 … 1f` | `11`×32 | 10 | 0x80 | `da574d5877a8d27e28165aea85d2b781efd61f97db26a45bf818f7212be9ad0f` | 9138551824424196058 | 1 | 0 | **7** |
| V5 | `ff`×32 | `33`×32 | 3 | 0x80000001 | `df88b6a00202f371de70bccaa1ad5f75045a7d9ebc0132af740277cb80f1e353` | 8210908755936053471 | 2 | 1 | **31** |
| V6 | `20 21 … 3f` | `44`×32 | 7 | 0xffffffff | `610636e03c947342249a07f6f0b45bf9040975e8a6b544d6c63ac50331421711` | 4788333818005554785 | 32 | 1 | **1** |

### 4.2 `nth_set_bit`

`nth_set_bit(0b10110110, k)` for `k = 0,1,2,3,4` → **1, 2, 4, 5, 7**; `k = 5` → none. Mask `0` → none.

### 4.3 Exposure table (N = 10, C = 20 USDC)

| Round r | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| `(N−r)×C` (USDC) | 180 | 160 | 140 | 120 | 100 | 80 | 60 | 40 | 20 | 0 |

### 4.4 Safety vectors (`safetyProfile(N, C, B)`, USDC shown; tests use ×10⁶ base units)

| N | C | B | pot | maxExposure | coveragePct | missedCovered | tier |
|---|---|---|---|---|---|---|---|
| 10 | 20 | 0 | 200 | 180 | 0.0 | 0 | None |
| 10 | 20 | 10 | 200 | 180 | 5.5 | 0 | Light |
| 10 | 20 | 40 | 200 | 180 | 22.2 | 2 | Moderate |
| 10 | 20 | 90 | 200 | 180 | 50.0 | 4 | Strong |
| 3 | 10 | 10 | 30 | 20 | 50.0 | 1 | Strong |
| 5 | 20 | 20 | 100 | 80 | 25.0 | 1 | Moderate |
| 2 | 5 | 5 | 10 | 5 | 100.0 | 1 | Strong |
| 11 | 10 | 19 | 110 | 100 | 19.0 | 1 | Light |
| 11 | 10 | 20 | 110 | 100 | 20.0 | 2 | Moderate |
| 11 | 10 | 49 | 110 | 100 | 49.0 | 4 | Moderate |
| 11 | 10 | 50 | 110 | 100 | 50.0 | 5 | Strong |
| 32 | 100 | 3100 | 3200 | 3100 | 100.0 | 31 | Strong |

### 4.5 Account sizes and rent (lamports = `(128 + size) × 6960`)

| Account | Size (bytes) | Rent (lamports) | SOL |
|---|---|---|---|
| Circle | 232 | 2,505,600 | 0.0025056 |
| Member | 95 | 1,552,080 | 0.0015521 |
| Round | 182 | 2,157,600 | 0.0021576 |
| Invite | 81 | 1,454,640 | 0.0014546 |
| Vault (token) | 165 | 2,039,280 | 0.0020393 |

Full-lifecycle rent: N=3 → 0.01567 SOL; N=10 → 0.04164 SOL; N=32 → 0.12325 SOL.

### 4.6 Token-flow conservation (PT-11 expected values)

N = 3, C = 10, B = 10; alice, bob, carol each start with 100 tokens; the vault starts at 0. `w1`, `w2`, `w3` are the winners of rounds 1, 2, 3 (a permutation of the three members; the order depends on the draw).

| Step | `w1` | `w2` | `w3` | Vault | Σ |
|---|---|---|---|---|---|
| After 3 joins (bonds locked) | 90 | 90 | 90 | 30 | 300 |
| After round-1 contributions | 80 | 80 | 80 | 60 | 300 |
| After round-1 payout (30 to `w1`) | 110 | 80 | 80 | 30 | 300 |
| After round-2 contributions | 100 | 70 | 70 | 60 | 300 |
| After round-2 payout (30 to `w2`) | 100 | 100 | 70 | 30 | 300 |
| After round-3 contributions | 90 | 90 | 60 | 60 | 300 |
| After round-3 payout (30 to `w3`) — circle `Completed` | 90 | 90 | 90 | 30 | 300 |
| After 3 × `claim_bond` | 100 | 100 | 100 | 0 | 300 |

Assertions: `Σ = 300` after every instruction that moves tokens; at the end the vault is 0 and every member is back at 100 (zero-interest, BR-01).

### 4.7 Reference implementation (Python, regenerates §4.1)

```python
import hashlib, struct
def derive(entropy, circle, rnd, eligible):
    return hashlib.sha256(b"EQUBCHAIN:DRAW:V1" + entropy + circle + bytes([rnd]) + struct.pack("<Q", eligible)).digest()
def nth_set_bit(mask, k):
    for i in range(64):
        if (mask >> i) & 1:
            if k == 0: return i
            k -= 1
def select(eligible, rnd):
    n = bin(eligible).count("1"); k = int.from_bytes(rnd[:8], "little") % n
    return nth_set_bit(eligible, k), k, n
```

## 5. Error coverage matrix (PT-22)

| ERR | Code | Name | Triggered in |
|---|---|---|---|
| 01 | 6000 | InvalidMemberCount | PT-02 |
| 02 | 6001 | InvalidContribution | PT-02 |
| 03 | 6002 | InvalidPeriod | PT-02 (prod build) |
| 04 | 6003 | InvalidGrace | PT-02 |
| 05 | 6004 | InvalidBond | PT-02 |
| 06 | 6005 | MathOverflow | PT-02 |
| 07 | 6006 | NotOrganizer | PT-04, PT-17 |
| 08 | 6007 | CircleNotForming | PT-04, PT-16, PT-17 |
| 09 | 6008 | CircleNotActive | PT-06, PT-15 |
| 10 | 6009 | CircleFull | PT-04 |
| 11 | 6010 | NotInvited | PT-04 |
| 12 | 6011 | InvalidTokenAccount | PT-04, PT-06 |
| 13 | 6012 | NotReadyToActivate | PT-05 |
| 14 | 6013 | NotExpectedThisRound | PT-14 |
| 15 | 6014 | AlreadyResolved | PT-06, PT-13 |
| 16 | 6015 | RoundNotCollecting | PT-06 |
| 17 | 6016 | GraceNotOver | PT-13 |
| 18 | 6017 | RoundNotReady | PT-07 |
| 19 | 6018 | DrawNotRequested | PT-07 |
| 20 | 6019 | DrawTooEarly | PT-07 |
| 21 | 6020 | DrawWindowExpired | PT-08 |
| 22 | 6021 | DrawWindowStillOpen | PT-08 |
| 23 | 6022 | SlotHashUnavailable | PT-08 |
| 24 | 6023 | RoundNotDrawn | PT-09 |
| 25 | 6024 | NoEligibleMembers | unreachable (INV-15): unit-tested via `select_winner(0, …) == None` in UT-03 |
| 26 | 6025 | RoundNotPaidOut | PT-18 |
| 27 | 6026 | TooEarlyForNextRound | PT-18 |
| 28 | 6027 | NotClaimable | PT-16 |
| 29 | 6028 | WrongRound | PT-06, PT-18 |
| 30 | 6029 | CoverOutOfOrder | PT-13 |

## 6. Acceptance-criteria traceability

| AC | Tests | AC | Tests |
|---|---|---|---|
| AC-01 | PT-01 | AC-14 | PT-16 |
| AC-02 | PT-02 | AC-15 | UT-01, UT-02, UT-11, ET-04 |
| AC-03 | PT-03, PT-04 | AC-16 | UT-04 |
| AC-04 | PT-05 | AC-17 | ET-02 |
| AC-05 | PT-06 | AC-18 | MT-02, ET-01 |
| AC-06 | PT-07 | AC-19 | AT-01 |
| AC-07 | PT-08 | AC-20 | DT-01 |
| AC-08 | PT-09 | AC-21 | AT-05, MT-04 |
| AC-09 | PT-10 | AC-22 | MT-01 |
| AC-10 | PT-11, PT-12 | AC-23 | ET-05, ET-06 |
| AC-11 | PT-13 | AC-24 | PT-17 |
| AC-12 | PT-14 | AC-25 | ET-03 |
| AC-13 | PT-15 | | |

## 7. Commands (also in README)

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings
cargo test                                   # unit + LiteSVM integration (default build)
cargo test --features demo                   # same suite on the demo build
anchor test                                  # optional; add --validator legacy if Surfpool misbehaves
pnpm -C app lint && pnpm -C app typecheck && pnpm -C app test
supabase start && pnpm -C app test:db        # AT/DT suites
pnpm -C app e2e                              # Playwright (needs chain + app running)
pnpm smoke:devnet                            # program lifecycle on devnet
pnpm smoke:sdk                               # SDK lifecycle on devnet
pnpm check:docs                              # docs consistency (scripts/check-docs.mjs)
```

CI matrix: `rust` (default and `demo` features), `ts`, `build`; `db` and `e2e` on pull requests to `main`.

## 8. Go / no-go checklist before presenting (Gate D)

- [ ] Gates A, B, C tagged and green; `cargo test` and `pnpm -C app test` pass on a clean checkout.
- [ ] Program ID in `.env`/Vercel equals the deployed one; IDL synced; faucet and keeper wallets funded (≥ 2 SOL).
- [ ] Production URL loads on a real phone; MT-01 recorded; MT-02 twice under 2:00.
- [ ] Fallback video recorded and available offline; explorer links bookmarked.
- [ ] Test-token banner visible; disclaimer present; no secrets in the repository (`gitleaks` or manual grep).
- [ ] Draw verification demonstrated once with a deliberately wrong input (✗) to show the check is real.
- [ ] Judge Q&A answers (PRD §10) rehearsed, including the regulatory answer.
