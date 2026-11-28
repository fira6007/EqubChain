# Member 2 — Frontend Engineer (Next.js / React / Wallets)

**Mission:** build the whole user experience — every screen, the wallet stack, EN/Amharic, PWA and E2E tests — so that the 2-minute demo (PRD §10) runs on a phone.

**Depends on:** only the docs (`UI_UX_SPEC.md` is your main spec; plus `SRS.md` §5.6–§5.9, `API_SPEC.md` §1, `ARCHITECTURE.md` §7) and the **shared contract** already in the repo:

| You use | File | Status |
|---|---|---|
| `EqubClient` interface: every read and write the UI needs | `app/src/lib/equb/client.ts` | ready |
| View types (`CircleView`, `RoundView`, `VerifyResult`, …) | `app/src/lib/equb/types.ts` | ready |
| `safetyProfile`, `formatAmount`, `parseAmount`, `formatCountdown`, `shortAddress`, `explorerUrl`, masks, `parseEqubError` | `app/src/lib/equb/{safety,format,masks,errors}.ts` | ready and tested |
| `getEqubClient()` | `app/src/lib/equb/index.ts` | ready (returns your mock while `NEXT_PUBLIC_EQUB_CLIENT=mock`) |

You **never** wait for the program (Member 1) or the SDK/backend (Member 3). You build against **your own `MockEqubClient`** (F-02). At integration, the flag switches to `chain` and the same UI runs on devnet.

**You own:** `app/src/app/**` except `app/src/app/api/**`, `app/src/components/**`, `app/src/i18n/**`, `app/src/lib/wallet/**`, `app/src/lib/ui/**`, `app/src/lib/equb/mock-client.ts` and `mock/**`, `app/public/**`, `app/e2e/**`, `app/playwright.config.ts`, `globals.css`.

## Setup

```bash
pnpm install
cp .env.example app/.env.local      # NEXT_PUBLIC_EQUB_CLIENT=mock, NEXT_PUBLIC_DEMO_WALLETS=true
pnpm -C app dev                     # http://localhost:3000
pnpm -C app lint && pnpm -C app typecheck && pnpm -C app test
```

## Task list

Do every **P0** before any **P1**.

### P0 — the Minimum Demoable Slice

- [ ] **F-01** App shell (T-050): layout, Tailwind tokens (UI_UX_SPEC §2), top bar, bottom tabs, banners (test tokens, demo wallets, cluster guard), `en.json` skeleton including **every** `errors.*` key from SRS §9, a `t()` helper, and the **UT-09** i18n lint test. *Done when:* UT-09 passes and the shell renders at 375 px.
- [ ] **F-02** **`MockEqubClient`** (`mock-client.ts` + `mock/`): an in-memory implementation of the whole `EqubClient` interface that simulates the program rules from SRS §3–§5. It covers seats as lowest free bit, auto-activate on the last join, contributions, request → wait 3 fake slots → settle, payout, next round after the deadline, bond claim, and `cover_missed`. It uses the shared `safetyProfile` and masks, emits `subscribeCircle` callbacks, keeps fake slots and time (1 slot ≈ 400 ms), applies demo latency (300–800 ms) and progresses through every `TxStatus`, can throw `EqubClientError` with real `errors.*` keys, and persists to `localStorage` behind try/catch. `verifyRound` returns a well-formed `VerifyResult`. *Done when:* a Vitest test drives a full N=3 lifecycle through the mock.
- [ ] **F-03** Wallet stack (T-033, wallet half): `lib/wallet/providers.tsx` (wallet-adapter + Wallet Standard auto-detect), `mwa.ts` (`registerMwa` **only inside a client `useEffect`**), `demo-wallet.ts` (three `Keypair`s in `localStorage`, enabled only when `NEXT_PUBLIC_DEMO_WALLETS=true` on devnet), cluster guard, `WalletButton`, demo-wallet switcher. A wallet object must satisfy `EqubSigner` from `client.ts`. *Done when:* **AT-04**-style check: a demo wallet signs a real devnet self-transfer or memo transaction in the browser. This needs no program.
- [ ] **F-04** `useTx` hook (idle → building → signing → sending → confirming → done/error), `TxButton`, toasts, error copy from `EqubClientError.i18nKey` / `parseEqubError` (UI_UX_SPEC §7–§8). *Done when:* the error state shows the translated text.
- [ ] **F-05** `primaryAction(circle, round, me, now)` as one pure function in `lib/ui/` (UI_UX_SPEC §6). *Done when:* **UT-07** passes, table-driven over every row of §6.
- [ ] **F-06** Home `/` (T-051): hero, My Equbs, Open Equbs, How it works, footer disclaimer; empty, loading and error states.
- [ ] **F-07** Create wizard `/create` (T-052): four steps, `SafetyMeter`, `ExposureTable`, a **Demo preset** (3 members, 10 USDC, 60 s, Lottery). It calls `client.createCircle`. *Done when:* the create part of **ET-01** passes on the mock.
- [ ] **F-08** Circle page, Forming state (T-053): rules, safety, consent gate (FR-SAF), join, share link, leave/cancel. *Done when:* **ET-02** (consent).
- [ ] **F-09** Circle page, Active state (T-054): progress ring, `Countdown`, member list, contribute, the `primaryAction` button, live updates via `subscribeCircle`. *Done when:* the pay part of **ET-01**.
- [ ] **F-10** Draw ceremony (T-055): `requestDraw` → wait on `getDrawProgress` → `settleAndPayout` → reveal animation → link to Verify; expiry handling; payout and open-next-round buttons. *Done when:* the draw part of **ET-01**.
- [ ] **F-11** Verify page `/c/[pda]/round/[n]/verify` (T-056): no wallet; `client.verifyRound`; checks list, inputs, copyable receipt. *Done when:* **ET-04** on the mock.
- [ ] **F-12** Completed and Cancelled screen + claim bond (T-057). *Done when:* the claim part of **ET-01**.
- [ ] **F-13** Quick demo (T-058): **Try the 60-second demo** creates a circle with one tap; the other demo wallets join; faucet button (`client.faucet`). *Done when:* **MT-02** first rehearsal runs on the mock in under 2 minutes.
- [ ] **F-14** Playwright E2E (T-059) for the happy path, consent, cluster guard and verify, on the **mock**. *Done when:* **ET-01…ET-04** pass. At integration the same tests run with `chain` (**Gate C**).

### P1 — product depth

- [ ] **F-15** Amharic (T-073): `am.json`, Ethiopic font, language toggle, "draft translation" tag (OI-4). *Done when:* **ET-05**, **MT-03**.
- [ ] **F-16** PWA (T-074): manifest, icons, a service worker that caches **no** data, Lighthouse accessibility ≥ 90. *Done when:* **ET-06, ET-07**.
- [ ] **F-17** Voice button 🔊 (T-072, UI half): `client.voice(...)`, play the MP3, English fallback with `speechSynthesis`, hide the button for Amharic on failure.
- [ ] **F-18** Notifications inbox `/me` and activity feed (T-070/T-071, UI half): `getNotifications`, `markNotificationRead`, `getActivity`.
- [ ] **F-19** Real Android MWA (T-075, **P0 at integration**): first check connect and `signMessage` on the phone with no program needed, then the full flow in `chain` mode. *Done when:* **MT-01** screen recording.

### P2 — only if asked

- [ ] **F-20** APK through `solana-mobile webshell` (T-076).

### Integration (`TEAM_PLAN.md` §7)

- [ ] **I-5** With `NEXT_PUBLIC_EQUB_CLIENT=chain`, run `pnpm -C app build && pnpm -C app e2e` against devnet (**Gate C**).
- [ ] **I-6** MWA on a real device (F-19).

## Rules to keep in mind

From `AGENTS.md` §2:

- UI code **only** talks to `getEqubClient()` and the shared helpers. Never build instructions, derive PDAs, decode accounts or call `fetch('/api/…')` from components.
- Amounts and masks are `bigint` all the way to formatting. Never convert them to `number`.
- Every visible string goes through `t('…')`, with no jargon (PDA, lamport, ATA, bump, sysvar).
- Keep the "Test tokens — no real value" banner. Make no regulatory claims.
- If the interface is missing something you need, follow the **contract change rule** (`TEAM_PLAN.md` §4). Don't work around it in the UI.

## Estimated effort

P0 ≈ 17 h (the mock adds about 2.5 h, which buys full independence) · P1 ≈ 5 h · total ≈ 22 h. The quickest relief if you fall behind: Member 3 can take F-18.
