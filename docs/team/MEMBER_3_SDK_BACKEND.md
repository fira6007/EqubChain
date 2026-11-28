# Member 3 — SDK & Backend Engineer (TypeScript / Supabase / APIs)

**Mission:** build everything between the UI and the chain: the client SDK and draw verifier, the real `ChainEqubClient`, all `/api/*` routes, the Supabase mirror, the keeper, the faucet and the voice service.

**Depends on:** only the docs (`API_SPEC.md` is your main spec; plus `ARCHITECTURE.md` §5–§8, `DATABASE_DESIGN.md`, `SRS.md` §1, §9; `TESTING_SPEC.md` §3.2–§3.3, §4) and the shared contract (`client.ts`, `types.ts`, `api-types.ts`, `constants.ts`, `masks.ts`, `errors.ts`, `safety.ts`, `format.ts`).

You **never** wait for the program (Member 1): you write a **spec IDL** from the SRS (S-01) and build and test the SDK against it. At integration, `pnpm check:idl` confirms that Member 1's generated IDL is identical. You **never** wait for the UI (Member 2): you implement the same `EqubClient` interface that the UI already codes against.

**You own:** `app/src/lib/equb/{pda,program,accounts,ix,bundles,draw,chain-client}.ts` + tests, `app/src/idl/**`, `app/src/lib/server/**`, `app/src/lib/supabase/**`, `app/src/lib/api.ts`, `app/src/app/api/**`, `supabase/**`, `scripts/create-test-mint.ts`, `scripts/smoke-sdk.ts`, `app/vitest.db.config.ts`, `.github/workflows/ts.yml`.

## Setup

```bash
pnpm install
pnpm -C app test                    # shared contract tests must already be green
# Supabase CLI (not installed on the init machine): https://supabase.com/docs/guides/local-development
supabase start && supabase db reset # applies supabase/migrations/0001_init.sql
```

## Task list

Do every **P0** before any **P1**.

### P0 — SDK and demo-critical server

- [ ] **S-01** **Spec IDL** (seam S3). Hand-write `app/src/idl/equbchain.json` in Anchor 1.x IDL format (spec `0.1.0`). It covers the 13 instructions with args and accounts in **ARCHITECTURE §5.2 order** (signer and writable flags, PDA seeds), the 4 account types with fields in **§5.1 order**, the 6 enums, the 15 events (§5.5) and the 30 errors (SRS §9). Discriminators are `sha256("global:<ix_name>")[0..8]`, `sha256("account:<Name>")[0..8]` and `sha256("event:<Name>")[0..8]`. Add the matching `equbchain.ts` type. *Done when:* a Vitest test encodes a sample `Circle` with `BorshAccountsCoder`, gets 232 bytes and round-trips (also Member 95, Round 182, Invite 81).
- [ ] **S-02** `pda.ts` + `program.ts` + `accounts.ts` (T-030): derivations, decode with enum mapping (`NO_WINNER` → `null`, entropy → hex), fetch helpers with memcmp offsets 9/11/41, `subscribeCircle`. Test with accounts encoded by the coder from S-01. *Done when:* the decode tests pass, along with the shared **UT-05, UT-10**.
- [ ] **S-03** `draw.ts` (T-032): `deriveRandomness`, `nthSetBit`, `selectWinner`, `verifyRound`. *Done when:* **UT-02, UT-03** (golden V1–V6) and **UT-11** tamper tests pass.
- [ ] **S-04** `ix.ts`: 13 builders (T-031) using `program.methods.<name>().accountsStrict()`. *Done when:* tests check that each instruction's data starts with the right discriminator and that account metas (order, signer, writable) match ARCHITECTURE §5.2.
- [ ] **S-05** `bundles.ts`: B1–B5, `sendBundle` (CU limit = simulation + 20 %, `confirmed`, fire-and-forget ingest), simulation of `settle_draw` for B3 (T-031). *Done when:* unit tests check bundle composition and size ≤ 1232 bytes.
- [ ] **S-06** Test mint + faucet (T-033, server half): `scripts/create-test-mint.ts` (6 decimals; faucet key = mint authority) and `POST /api/faucet` per API_SPEC §2.4 (devnet only, caps, rate limits). This works with **no program** because it only uses SPL Token. *Done when:* curl gives a fresh wallet 100 tokens + 0.1 SOL on devnet, and a non-devnet cluster returns `FORBIDDEN`.
- [ ] **S-07** **`ChainEqubClient`** (`chain-client.ts`) + `lib/api.ts`: implement every `EqubClient` method on top of S-02…S-06 and the routes. Map program errors to `EqubClientError(i18nKey)` with `parseEqubError`. Lists read from Supabase with an **RPC fallback** (AR-1); Supabase being down must never break the core flow. *Done when:* a Vitest test with a stubbed `Connection` shows that every method builds the expected bundle. The real devnet run happens at integration (I-4).

### P1 — mirror, keeper, voice, invites

- [ ] **S-08** Supabase (T-040): apply `0001_init.sql` locally and to the cloud project, `supabase gen types` into `lib/supabase/types.ts`, Realtime on. *Done when:* **DT-02, DT-03**.
- [ ] **S-09** Server utilities (T-042): `env.ts` (zod), `ratelimit.ts` (`rate_limit_hit`), RPC factory, structured JSON logger, `import "server-only"`. *Done when:* unit tests pass.
- [ ] **S-10** `POST /api/ingest` (T-043): verification algorithm (API_SPEC §2.1), event decoding with the IDL `EventParser`, upserts with the DB-3 guard, metadata-hash check. Test with synthetic transactions whose logs are built with the spec IDL's event coder, so you don't need the deployed program. *Done when:* **AT-01**, **DT-01**.
- [ ] **S-11** Keeper `/api/keeper/tick` and `/api/keeper/crank` (T-044): the decision table in API_SPEC §2.2, using your own `ix`/`bundles`. *Done when:* **AT-02, AT-03** with a stubbed RPC.
- [ ] **S-12** Voice `POST /api/voice` (T-072, server half): server-side template table (API_SPEC §5, UI_UX_SPEC §9), sanitising, sha256 cache key, ElevenLabs `eleven_v4`, Storage `voice-clips/`. Pre-generate the 6 demo clips. *Done when:* **AT-05**.
- [ ] **S-13** Invites + Web3 sign-in (T-045, T-041): `POST /api/invites`, `GET /api/invites/{code}`, `POST /api/profile` with the wallet-signed message (API_SPEC §4), and a ≤ 45 min spike on `signInWithWeb3` whose result goes in OI-2. *Done when:* **AT-06, AT-07**.
- [ ] **S-14** Cron (T-046): Supabase `pg_cron` + `pg_net` calling the tick every minute; GitHub Actions schedule as the fallback.
- [ ] **S-15** Realtime lists, activity and notifications in `ChainEqubClient` (T-070/T-071, data half), using the `notifications` dedupe rules in DATABASE_DESIGN §8.
- [ ] **S-16** CI job `ts`: `lint`, `typecheck`, `vitest`, `build` (T-005, TS part).

### Integration (`TEAM_PLAN.md` §7)

- [ ] **I-2** `pnpm check:idl` with Member 1. If your spec IDL deviates from the SRS, fix yours.
- [ ] **I-3** `pnpm sync:idl`, then `pnpm -C app test` green on the generated IDL.
- [ ] **I-4** `scripts/smoke-sdk.ts` runs a full lifecycle through `ix`/`bundles` on devnet and checks the winner with `verifyRound` (T-034, **Gate B**).
- [ ] **I-5** With Member 2: E2E in `chain` mode (**Gate C**).

## Rules to keep in mind

From `AGENTS.md` §2:

- Use `@solana/web3.js@^1.98.4` + `@anchor-lang/core`. **Never** install `@solana/kit` or web3.js v3 in `app/`, and never use `@coral-xyz/anchor`.
- `u64` values are `bigint` end to end. Validate every route input with `zod` and reject unknown keys.
- Service-role key and other secrets live only on the server (`import "server-only"`, no `NEXT_PUBLIC_`). Never disable RLS. Mirror tables are written only by the server after verifying the transaction.
- The faucet works on devnet only. Don't hard-code USDC; the mint comes from env.

## Estimated effort

P0 ≈ 7.5 h (S-01 adds about 1.2 h, which buys independence from the program) · P1 ≈ 8.6 h · integration ≈ 1 h · total ≈ 17 h. Member 3 has the most slack, so take over F-17 or F-18 from Member 2 if they fall behind.
