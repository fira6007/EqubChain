# EqubChain — API Specification

| | |
|---|---|
| **Version** | 1.0 (2026-11-28) |
| **Precedence** | Below `SRS.md` / `ARCHITECTURE.md`. Instruction, enum, event and error names are defined there. |
| **Covers** | (1) the **client SDK** `app/src/lib/equb/*` — the only way UI code talks to the program; (2) **HTTP routes** under `app/src/app/api/*`; (3) the **Supabase contract**; (4) wallet-signed request auth; (5) voice templates. |
| **Rule** | UI components never build instructions, derive PDAs, decode accounts or call `fetch('/api/…')` directly; they use the SDK and the typed helpers in `app/src/lib/api.ts` (thin wrappers over §2). |

## 1. Client SDK (`app/src/lib/equb/`)

All amounts are `bigint` base units; all masks are `bigint`; seats and round numbers are `number`; times are Unix seconds (`number`) except where stated.

### 1.1 Types (`accounts.ts`)

```ts
export type CircleStatus = 'Forming' | 'Active' | 'Completed' | 'Cancelled';
export type RoundStatus  = 'Collecting' | 'DrawRequested' | 'Drawn' | 'PaidOut';
export type MemberStatus = 'Active' | 'Defaulted';
export type DrawMode     = 'Lottery' | 'Rotation';
export type JoinMode     = 'Open' | 'InviteOnly';
export type DrawMethod   = 'Lottery' | 'Rotation' | 'Sole' | 'Fallback';

export interface CircleView {
  pda: PublicKey; organizer: PublicKey; circleId: bigint; mint: PublicKey; vault: PublicKey;
  metadataHash: string;                    // lower-case hex
  maxMembers: number; contribution: bigint; bond: bigint; periodSecs: number; graceSecs: number;
  drawMode: DrawMode; joinMode: JoinMode; status: CircleStatus; currentRound: number;
  joinedMask: bigint; wonMask: bigint; defaultedMask: bigint; bondsHeld: bigint; potHeld: bigint;
  createdAt: number; activatedAt: number;
}
export interface MemberView {
  pda: PublicKey; circle: PublicKey; wallet: PublicKey; index: number; status: MemberStatus;
  bondRemaining: bigint; contributionsPaid: number; coveredCount: number; lateCount: number;
  wonRound: number; joinedAt: number;
}
export interface RoundView {
  pda: PublicKey; circle: PublicKey; number: number; status: RoundStatus; opensAt: number; deadline: number;
  expectedMask: bigint; paidMask: bigint; coveredMask: bigint; collected: bigint; eligibleMask: bigint;
  drawMethod: DrawMethod | null; drawAttempts: number;
  requestSlot: bigint; commitSlot: bigint; entropySlot: bigint; entropy: string;   // hex ('' before settle)
  winnerIndex: number | null;              // null while 255
  pot: bigint; settledAt: number; paidAt: number;
}
```

### 1.2 Reads (`accounts.ts`, `pda.ts`, `masks.ts`)

| Function | Returns / behavior |
|---|---|
| `findCirclePda(organizer, circleId: bigint)` | `[PublicKey, bump]` — seeds `["circle", organizer, u64le(circleId)]` |
| `findVaultPda(circle)` · `findMemberPda(circle, wallet)` · `findRoundPda(circle, number)` · `findInvitePda(circle, invitee)` | `[PublicKey, bump]` per SRS §1.1 |
| `fetchCircle(conn, pda)` | `CircleView \| null` |
| `fetchRound(conn, circle, number)` | `RoundView \| null` |
| `fetchMembers(conn, circle)` | `MemberView[]` sorted by `index`; uses `getProgramAccounts` with memcmp at `OFFSET_MEMBER_CIRCLE = 9` |
| `fetchRounds(conn, circle)` | `RoundView[]` sorted by `number`; memcmp at `OFFSET_ROUND_CIRCLE = 9` |
| `fetchCirclesByOrganizer(conn, organizer)` | memcmp at `OFFSET_CIRCLE_ORGANIZER = 11` |
| `fetchMembershipsByWallet(conn, wallet)` | `MemberView[]` via memcmp at `OFFSET_MEMBER_WALLET = 41`; used for "My Equbs" in RPC-only mode (then `fetchCircle` for each `circle`) |
| `subscribeCircle(conn, circle, cb)` | `onAccountChange` for Circle + current Round; returns unsubscribe |
| `isReady(circle, round)` | `(round.expectedMask & ~(round.paidMask \| round.coveredMask \| circle.defaultedMask)) === 0n` |
| `unresolvedSeats(circle, round)` | ascending seat indices still owing |
| `bit(i)` · `hasBit(m,i)` · `popcount(m)` · `fullMask(n)` · `seatsOf(m)` · `lowestSetBit(m)` | bigint helpers, `i` 0-based |

### 1.3 Instruction builders (`ix.ts`) — one per program instruction

Each returns a `TransactionInstruction` (Anchor `program.methods.<name>(...).accountsStrict({...}).instruction()`); account lists exactly as ARCHITECTURE §5.2. Arg names are camelCase of the Rust names.

```ts
createCircleIx(p: { organizer: PublicKey; circleId: bigint; mint: PublicKey; maxMembers: number;
  contribution: bigint; bond: bigint; periodSecs: number; graceSecs: number;
  drawMode: DrawMode; joinMode: JoinMode; metadataHash: Uint8Array }): Promise<TransactionInstruction>;
createInviteIx(p: { organizer: PublicKey; circle: PublicKey; invitee: PublicKey })
joinCircleIx(p: { wallet: PublicKey; circle: CircleView; useInvite: boolean })       // derives member, ATA, vault, invite
leaveCircleIx(p: { wallet: PublicKey; circle: CircleView })
cancelCircleIx(p: { organizer: PublicKey; circle: PublicKey })
activateCircleIx(p: { payer: PublicKey; circle: PublicKey })                         // round 1 PDA derived
contributeIx(p: { wallet: PublicKey; circle: CircleView })                           // round = circle.currentRound
coverMissedIx(p: { caller: PublicKey; circle: CircleView; targetWallet: PublicKey })
requestDrawIx(p: { caller: PublicKey; circle: CircleView })
settleDrawIx(p: { caller: PublicKey; circle: CircleView })                           // adds SlotHashes sysvar
payoutIx(p: { caller: PublicKey; circle: CircleView; winnerWallet: PublicKey; destination?: PublicKey }) // default = winner ATA
openNextRoundIx(p: { payer: PublicKey; circle: CircleView })
claimBondIx(p: { wallet: PublicKey; circle: CircleView })
```

### 1.4 Bundles (`bundles.ts`) — see ARCHITECTURE §5.6

```ts
buildCreateAndJoin(...)      // B1
buildJoinAndActivate(...)    // B2 (adds activate only if this join fills the last seat)
buildContribute(...)         // B5
buildSettleAndPayout(conn, p: { caller; circle; members: MemberView[]; now: number }): Promise<Transaction>
  // B3: simulate settle_draw with `accounts: [round]` to read winnerIndex, then add payout (+ open_next_round when now >= prev.deadline)
buildDeterministicPayout(p)  // B4: winner = lowestSetBit(eligible) computed locally
sendBundle(conn, wallet, tx, { onStatus }): Promise<string>   // sign → send → confirm('confirmed') → returns signature
```

`sendBundle` always sets a compute-unit limit from simulation + 20 % and, on success, calls `api.ingest(signature, meta?)` without awaiting it.

### 1.5 Draw verification (`draw.ts`) — independent twin of Rust `draw.rs`

```ts
deriveRandomness(entropy: Uint8Array, circle: PublicKey, roundNumber: number, eligibleMask: bigint): Uint8Array
  // sha256( "EQUBCHAIN:DRAW:V1" || entropy(32) || circle(32) || [roundNumber] || u64le(eligibleMask) )
nthSetBit(mask: bigint, k: number): number          // throws RangeError if k >= popcount
selectWinner(eligibleMask: bigint, randomness: Uint8Array): { winnerIndex: number; k: number; n: number }
  // k = u64le(randomness[0..8]) % n
verifyRound(circle: CircleView, round: RoundView): VerifyResult

export interface VerifyResult {
  ok: boolean; method: DrawMethod | null;
  recomputed?: { randomnessHex: string; k: number; n: number; winnerIndex: number };
  checks: { id: 'winner-set' | 'in-eligible' | 'recompute' | 'commit-order' | 'deterministic-rule' | 'won-mask';
            label: string; pass: boolean; detail?: string }[];
}
```

`verifyRound` checks: `winner-set` (winnerIndex ≠ null) · `in-eligible` (winner bit ∈ `eligibleMask`) · `won-mask` (winner bit ∈ `circle.wonMask`) · for `Lottery`: `recompute` (derived winner equals recorded) and `commit-order` (`requestSlot < commitSlot ≤ entropySlot` and `commitSlot − requestSlot == COMMIT_DELAY_SLOTS`) · for `Rotation`/`Sole`/`Fallback`: `deterministic-rule` (winner = lowest set bit of `eligibleMask`). `ok` = all applicable checks pass.

### 1.6 Safety (`safety.ts`) — pure, integer math (no floats for tiers)

```ts
safetyProfile(n: number, contribution: bigint, bond: bigint): SafetyProfile
export interface SafetyProfile {
  n: number; pot: bigint;                 // N*C
  maxExposure: bigint;                    // (N-1)*C
  exposureByRound: bigint[];              // index r-1 = (N-r)*C
  coveragePct: number;                    // floor(1000*B/maxExposure)/10
  missedCovered: number;                  // floor(B/C)
  tier: 'None' | 'Light' | 'Moderate' | 'Strong';   // BR-03
}
```

Tier rule: `None` if `B = 0`; `Strong` if `100·B ≥ 50·maxExposure`; `Moderate` if `100·B ≥ 20·maxExposure`; else `Light`. Golden outputs: TESTING_SPEC §4.4.

### 1.7 Errors and formatting

```ts
parseEqubError(e: unknown): { code: number; name: string; i18nKey: string } | null
  // Handles Anchor errors (error.errorCode.number) and logs "custom program error: 0x…" (0x1770 = 6000). Maps via SRS §9.
formatAmount(base: bigint, decimals: number, opts?: { maxFraction?: number }): string   // "20", "20.5"
formatCountdown(seconds: number): string                                                 // "2d 03h", "04:12", "00:09"
shortAddress(pk: PublicKey | string): string                                             // "7xKX…9fQ2"
explorerUrl(kind: 'tx' | 'address', id: string, cluster: string): string               // explorer.solana.com with ?cluster=devnet
metadataHash(name: string, description: string): Uint8Array                              // sha256("EQUBCHAIN:META:V1\n"+name+"\n"+description)
```

## 2. HTTP routes (Next.js route handlers, Node runtime)

### 2.0 Conventions

- JSON in/out; `Content-Type: application/json`; body ≤ 4 KB (reject larger with 413). Validate with `zod`; reject unknown keys.
- Success: `200` (or `201`) with the documented body. Failure: `{ "error": { "code": "<CODE>", "message": "<human text>", "retryAfterSec"?: number } }`.
- Same-origin only (no CORS headers). Server modules import `"server-only"`.
- Every route logs one structured JSON line (route, status, ms, ip hash) — never secrets or bodies with signatures.
- Rate limiting uses `rate_limit_hit` (DATABASE_DESIGN §4). Keys: `route:ip:{sha256(ip)}`, `route:wallet:{wallet}`, `route:circle:{pda}`.

| Code | HTTP | Meaning |
|---|---|---|
| `BAD_REQUEST` | 400 | schema/format error |
| `UNAUTHORIZED` | 401 | missing/invalid bearer or signature |
| `FORBIDDEN` | 403 | not allowed (e.g., not a member, wrong cluster) |
| `NOT_FOUND` | 404 | unknown circle/code |
| `TX_NOT_FOUND` | 404 | signature not visible yet (client retries) |
| `TX_FAILED` | 422 | transaction has `err` |
| `WRONG_PROGRAM` | 422 | transaction did not invoke `PROGRAM_ID` |
| `META_HASH_MISMATCH` | 422 | name/description hash ≠ on-chain `metadata_hash` |
| `RATE_LIMITED` | 429 | see `retryAfterSec` |
| `UPSTREAM_ERROR` | 502 | RPC/ElevenLabs/Supabase failure |
| `INTERNAL` | 500 | unexpected |

### 2.1 `POST /api/ingest` (FR-SYN-01) — P1

| | |
|---|---|
| Auth | none (public, idempotent) |
| Rate limit | 30/min per IP |
| Request | `{ "signature": "<base58>", "meta"?: { "name": string(1..40), "description"?: string(0..280) } }` |
| Response `200` | `{ "ok": true, "circles": ["<pda>"], "events": 3 }` |
| Errors | `TX_NOT_FOUND`, `TX_FAILED`, `WRONG_PROGRAM`, `META_HASH_MISMATCH`, `RATE_LIMITED`, `UPSTREAM_ERROR` |

Algorithm: (1) `getTransaction(signature, { commitment: 'confirmed', maxSupportedTransactionVersion: 0 })`; (2) require `meta.err == null`; (3) require that at least one top-level instruction has `programId == PROGRAM_ID`; (4) decode events from `meta.logMessages` with Anchor's `EventParser`, keep only this program's; (5) insert `activity` rows (`on conflict (signature, event_index) do nothing`); (6) for every distinct `circle` in the events, re-read `Circle`, all `Round`s, all `Member`s (plus closed members implied by `MemberLeft`/`BondClaimed` → set `left_at`) and upsert with `synced_slot = response.context.slot`, applying the DB-3 guard; (7) if `meta` is present and a `CircleCreated` event exists, recompute `metadataHash(name, description)`; reject on mismatch, else store name/description; (8) return the summary. Client retry policy for `TX_NOT_FOUND`: 3 tries, 1.5 s apart.

### 2.2 `POST /api/keeper/tick` (FR-SYN-02) — P1

| | |
|---|---|
| Auth | `Authorization: Bearer ${CRON_SECRET}` (constant-time compare) |
| Request | empty body |
| Response | `{ "circles": 7, "txs": [{ "circle": "<pda>", "action": "request_draw", "signature": "…" }], "notifications": 4, "errors": [] }` |

Per active circle (≤ 20, ≤ 8 txs, ≤ 10 s): read `Circle` + current `Round`; then by state — `Forming` and `joinedMask` full → `activate_circle`; `Collecting` and ready → `request_draw` (or B4 for deterministic); `Collecting` and `now > deadline + grace` → `cover_missed` for the lowest unresolved seat (repeat ≤ 3 times, ascending); `DrawRequested` and `slot > commitSlot` within window → B3; expired → `request_draw`; `Drawn` → `payout`; `PaidOut` and `now ≥ deadline` and `Active` → `open_next_round`. Afterwards sync mirror rows and create notifications (DATABASE_DESIGN §8).

### 2.3 `POST /api/keeper/crank` — P1 (demo safety net)

| | |
|---|---|
| Auth | none; rate limit 6/min per circle and 30/min per IP |
| Request | `{ "circle": "<pda>" }` |
| Response | `{ "action": "settle_draw+payout" \| "request_draw" \| "payout" \| "open_next_round" \| "cover_missed" \| "activate_circle" \| "none", "signature"?: "…" }` |

Performs **at most one** next legal transition (same decision table as the tick). Never passes user-supplied accounts: all addresses derive from chain state.

### 2.4 `POST /api/faucet` (FR-DEMO-02) — P0 (devnet only)

| | |
|---|---|
| Auth | none; allowed only if `NEXT_PUBLIC_CLUSTER = devnet`, else `FORBIDDEN` |
| Rate limit | 3/day per wallet, 10/day per IP, 200/day global |
| Request | `{ "wallet": "<base58>", "kind"?: "all" \| "tokens" \| "sol" }` (default `all`) |
| Response | `{ "signature": "…", "tokens": "100000000", "lamports": "100000000" }` |

Behavior: create the wallet's ATA for `NEXT_PUBLIC_USDC_MINT` idempotently (faucet pays), `mintTo` **100 tokens** (`100_000_000` base units) if the faucet key is the mint authority, otherwise skip tokens and return a hint to use Circle's devnet faucet; transfer **0.1 SOL** from the faucet wallet if the wallet balance is < 0.05 SOL. One transaction.

### 2.5 `POST /api/voice` (FR-ACT-04/05) — P1

| | |
|---|---|
| Auth | none; rate limit 10/min and 60/day per IP |
| Request | `{ "template": "round_open" \| "payment_due" \| "draw_result" \| "payout_sent" \| "circle_complete" \| "bond_covered", "locale": "en" \| "am", "vars": { "name"?: string(≤24), "amount"?: string(≤12), "circle"?: string(≤40), "round"?: int, "hours"?: int } }` |
| Response | `{ "url": "https://…/voice-clips/<hash>.mp3", "cached": true, "text": "…" }` |

Steps: build text from the server-side template table (§5; never from client text), sanitise variables (letters, digits, spaces, Ethiopic block U+1200–U+137F, `.,-`), compute `hash = sha256(locale|voice_id|model_id|text)` hex, return the cached row if present; else call ElevenLabs:

```
POST https://api.elevenlabs.io/v1/text-to-speech/{voice_id}?output_format=mp3_22050_32
xi-api-key: $ELEVENLABS_API_KEY        Content-Type: application/json
{ "text": "<text>", "model_id": "eleven_v4" }       // eleven_v4_turbo is an allowed fallback
```

store the MP3 at Storage `voice-clips/<hash>.mp3`, insert `voice_clips`, return the public URL. If ElevenLabs fails, return `UPSTREAM_ERROR`; the UI falls back to the browser `speechSynthesis` for English and hides the button for Amharic.

### 2.6 Invites — P1

`POST /api/invites` — create a short link.

| | |
|---|---|
| Auth | wallet-signed request (§4), action `invite.create` |
| Request | `{ "circle": "<pda>", "wallet": "<base58>", "message": "<§4 message>", "signature": "<base64>" }` |
| Response | `{ "code": "aB3dE5gH", "url": "https://…/j/aB3dE5gH" }` |
| Rules | `wallet` must be the circle's organizer or a current member (checked on chain); circle must be `Forming`; ≤ 5 active codes per circle; code = 8 random base62 chars; optional expiry 7 days |

`GET /api/invites/{code}` → `{ "circle": "<pda>" }` or `NOT_FOUND`. (UI may instead query `invite_links` through Supabase; both are valid.)

### 2.7 `POST /api/profile` — P1

| | |
|---|---|
| Auth | `Authorization: Bearer <supabase access token>` **and** wallet-signed request (§4), action `profile.upsert` |
| Request | `{ "wallet", "message", "signature", "displayName"?: string(1..24), "avatar"?: string, "locale"?: "en" \| "am" }` |
| Response | `{ "ok": true }` |

Verifies the Supabase session, verifies the Ed25519 signature (so the wallet binding does not depend on a JWT claim, OI-2), upserts `profiles`.

## 3. Supabase contract (client reads; RLS enforced)

| Use | Call |
|---|---|
| My circles | `from('members').select('circle_pda, seat, status, circles(*)').eq('wallet', me).is('left_at', null)` |
| Open circles | `from('circles').select('*').eq('status','Forming').eq('join_mode','Open').order('created_at',{ascending:false}).limit(20)` |
| Circle detail | `from('circles').select('*').eq('pda', pda).single()` + `members` + `rounds` by `circle_pda` |
| Activity | `from('activity').select('*').eq('circle_pda', pda).order('block_time',{ascending:false}).order('id',{ascending:false}).limit(30)` |
| Inbox | `from('notifications').select('*').order('created_at',{ascending:false}).limit(50)` (RLS limits to owner) |
| Mark read | `from('notifications').update({ read_at: new Date().toISOString() }).eq('id', id)` |
| Invite lookup | `from('invite_links').select('circle_pda, expires_at').eq('code', code).single()` |

**Realtime** (`supabase.channel('circle:'+pda)` with `postgres_changes`): `circles` filter `pda=eq.<pda>`; `rounds`, `members`, `activity` filter `circle_pda=eq.<pda>`; `notifications` filter `wallet=eq.<me>`. On any event, invalidate the matching React Query keys; chain subscription (`subscribeCircle`) remains authoritative for status.

Sign-in: `supabase.auth.signInWithWeb3({ chain: 'solana', statement: 'Sign in to EqubChain' })` using the connected Wallet Standard wallet (exact option shape: check the installed `@supabase/supabase-js` types at T-041); then call `POST /api/profile`.

## 4. Wallet-signed requests (invites, profile)

Message to sign with `signMessage` (UTF-8):

```
EQUBCHAIN-AUTH-V1
{action}
{wallet-base58}
{unix-ms}
{sha256-hex of the canonical JSON body without "message" and "signature"}
```

Server: verify Ed25519 signature over those bytes with the wallet public key (`@noble/curves/ed25519` or `tweetnacl`), require `|now − unix-ms| ≤ 5 min`, recompute the body hash, require the `action` to match the route. The `signature` field is base64. Replay within 5 minutes is harmless because every route using this scheme is idempotent or rate-limited.

## 5. Voice templates (server table `voice-templates.ts`; texts also in `UI_UX_SPEC.md` §9)

| Template | Variables | English (canonical) |
|---|---|---|
| `round_open` | circle, round, amount | "Round {round} of {circle} is open. Please pay {amount} USDC." |
| `payment_due` | circle, hours, amount | "Reminder: {amount} USDC is due in {hours} hours for {circle}." |
| `draw_result` | circle, round, name | "{name} won round {round} of {circle}. You can verify the draw in the app." |
| `payout_sent` | amount, name | "{amount} USDC has been sent to {name}." |
| `circle_complete` | circle | "{circle} is complete. You can claim your security deposit now." |
| `bond_covered` | name, amount | "A missed payment from {name} was covered from their deposit: {amount} USDC." |

Amharic variants: `UI_UX_SPEC.md` §9 (draft; native review pending, OI-4).

## 6. Examples

```bash
# ingest a confirmed transaction
curl -sX POST $APP/api/ingest -H 'content-type: application/json' \
  -d '{"signature":"<sig>","meta":{"name":"Selam Equb","description":"Monthly, friends"}}'

# faucet (devnet)
curl -sX POST $APP/api/faucet -H 'content-type: application/json' -d '{"wallet":"<pubkey>"}'

# keeper tick (cron)
curl -sX POST $APP/api/keeper/tick -H "authorization: Bearer $CRON_SECRET"

# voice
curl -sX POST $APP/api/voice -H 'content-type: application/json' \
  -d '{"template":"payment_due","locale":"am","vars":{"circle":"Selam Equb","hours":24,"amount":"20"}}'
```

## 7. Contract tests (see TESTING_SPEC §3.2)

Every route has tests for: schema rejection, rate-limit rejection, happy path, and one security case (ingest with a foreign-program tx → `WRONG_PROGRAM`; keeper without bearer → `UNAUTHORIZED`; faucet on non-devnet → `FORBIDDEN`; voice with unknown template → `BAD_REQUEST`; invite by a non-member → `FORBIDDEN`).
