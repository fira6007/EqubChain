# EqubChain — Product Requirements Document (PRD)

| | |
|---|---|
| **Version** | 1.0 (2026-11-28) |
| **Status** | Approved for implementation |
| **Audience** | AI coding agent first; human team second |
| **Purpose of this file** | Give the agent the *whole-product* picture: what we build, for whom, why, what is in/out of scope, and which decisions are already made. |
| **Read next** | `SRS.md` (precise rules) → `ARCHITECTURE.md` → `DATABASE_DESIGN.md` → `API_SPEC.md` → `UI_UX_SPEC.md` → `IMPLEMENTATION_PLAN.md` → `TESTING_SPEC.md` |

**Document precedence when files disagree:** `SRS.md` > `ARCHITECTURE.md` > `DATABASE_DESIGN.md` / `API_SPEC.md` > `UI_UX_SPEC.md` > `IMPLEMENTATION_PLAN.md` > this PRD. If you find a conflict, do not guess: record it in `docs/OPEN_ISSUES.md` and follow the higher-precedence file.

---

## 1. Executive summary

**EqubChain** puts the *Equb* (Ethiopian rotating savings and credit association, ROSCA) on Solana. A group of N people each contribute a fixed amount of a stablecoin every period; each period one member who has not yet won receives the whole pot; after N periods everyone has paid in N×C and received N×C once. EqubChain replaces the notebook, the trusted collector and the manual draw with a **non-custodial smart contract** that holds the money, enforces the rules, picks the winner in a way **anyone can re-verify**, and pays out instantly.

**One-line pitch:** *Your community's Equb — with a ledger nobody can edit, a draw nobody can rig, and a payout nobody can delay.*

**Event context:** built for the **Dev3pack Global Hackathon (27–29 Nov 2026)**. Tracks we target: *Best App Overall on Solana* and *Best Mobile App on Solana Mobile*; sponsor tech used: Solana, Solana Mobile (MWA), Supabase, ElevenLabs. The submission deadline and judging criteria are **not published on the public site** (checked 2026-11-28) — confirm in the organisers' FAQ/Telegram.

## 2. What we changed from the original idea (and why)

We stress-tested the original concept. These are the weaknesses we found and how the product is strengthened. Each row points to the requirement that implements it.

| # | Original idea | Weakness | Strengthening | Spec |
|---|---|---|---|---|
| 1 | "When the pool is full, the contract picks the winner" | One non-payer deadlocks the circle forever | Round **deadline + grace**; after grace anyone can call `cover_missed`, which pays the missing share **from that member's bond**; if the bond is too small the member is flagged **Defaulted** and the pot is paid short (never stuck) | FR-RND-04, FR-RND-05 |
| 2 | "Slot/blockhash randomness, or Switchboard VRF if time allows" | A caller can simulate off-chain and only submit when they win; Switchboard **shut down on 25 Sep 2026**, so it is not an option | **Two-phase draw**: `request_draw` snapshots the eligible set and commits to a **future slot**; `settle_draw` (permissionless) derives the seed from that slot hash. Every input is stored on-chain, so anyone can recompute the winner on a public **Verify page**. A VRF adapter (ORAO / MagicBlock) is a P2 spike | FR-DRW-01..06 |
| 3 | "Optionally lock a small bond" | Nobody can tell whether a bond is "enough" | **Exposure formula + Safety Meter + consent screen**: the UI shows the worst-case win-and-run exposure and what fraction the bond covers | FR-SAF-01/02 |
| 4 | "Instant payout to the winner's wallet" | A missing or frozen token account would brick the whole round | Winner is *recorded* by `settle_draw`, money moves in a separate `payout`; token accounts are validated at join; client sends both in one transaction for the "instant" UX | FR-PAY-01/02 |
| 5 | "Supabase for names, profiles, notifications" | Off-chain data can contradict the chain or be spoofed | **Chain is the source of truth.** The server only mirrors chain data after verifying the transaction; clients get read-only access via RLS | NFR-SEC-03 |
| 6 | "Join via link" | Anyone with the link can fill seats; one person can hold many seats | `join_mode` = Open or InviteOnly; one seat per wallet (PDA); bond per seat | FR-JOI-03/04 |
| 7 | "2-minute demo with 3 wallets" | Wallet pop-ups, funding and week-long periods kill a live demo | **Demo wallets** adapter, in-app **faucet**, `demo` build with 60-second periods, **early draw as soon as the pool is full** | FR-WAL-03, FR-DEMO-01 |
| 8 | "Next.js or React Native" | Undecided stack costs hours | **Next.js PWA + Mobile Wallet Adapter (web)**; Android APK via Solana Mobile *webshell* as stretch | ADR-004 |
| 9 | "ElevenLabs voice in Amharic" | Amharic is supported only by `eleven_v4` / `eleven_v4_turbo` | Use `eleven_v4`; cache clips; Amharic copy flagged for native-speaker review | FR-ACT-04 |
| 10 | "Real local utility in Ethiopia" | Ethiopia's central bank restricts virtual-asset activity (§11) | Devnet **prototype**, "test tokens only" banner, diaspora-first positioning, settlement-asset-agnostic design | §11, NFR-COMP |

## 3. Problem, users, jobs-to-be-done

**Problem.** Equbs run on trust and manual bookkeeping. Common failures: (a) the collector holds everyone's cash; (b) "who paid, who won?" disputes; (c) payout delays; (d) a winner stops paying; (e) the draw is not provably fair; (f) members in different cities cannot participate.

Illustrative personas (hypotheses to validate, not research findings):

| Persona | Context | Pain | Needs |
|---|---|---|---|
| **Selam – Organizer** | Runs a 10-person monthly Equb | Chasing payments, disputes, carrying the blame | A ledger nobody can alter; automatic reminders; no custody of others' money |
| **Abebe – Member** | Small-business owner, phone-only, prefers Amharic | Fear the pot will not reach him; reading small print | Proof of payment, instant payout, **voice** reminders in Amharic |
| **Hanna – Diaspora saver** | Pays in USD from abroad, cannot attend meetings | Time zones, cash logistics | Join and pay remotely in a stablecoin |

**Jobs-to-be-done:** "When my group saves together, help me *trust the process without trusting a person*."

## 4. Goals, non-goals, success metrics

**Goals (hackathon MVP)**
1. A complete Equb lifecycle on **Solana devnet**: create → join (with bond) → contribute → draw → payout → next round → completion → bond refund.
2. A draw anyone can **verify in the browser**.
3. A **mobile-first** UI that works with Mobile Wallet Adapter on Android and with desktop wallets.
4. A **2-minute demo** that never depends on luck (demo wallets, faucet, short periods).
5. Honest handling of defaults (bond cover, Safety Meter).

**Non-goals (MVP):** mainnet deployment; fiat on/off-ramps; interest/yield; secondary markets for Equb positions; KYC; multi-token circles; governance/DAO; native iOS app; token-2022 mints; private (hidden) amounts.

**Success metrics**

| Metric | Target |
|---|---|
| Lifecycle of a 3-member demo circle (demo build, UI, demo wallets) | ≤ 90 s end-to-end |
| All **P0** acceptance criteria in `SRS.md` | 100 % pass |
| Draw verification page recomputes winner for every settled round | 100 % |
| MWA connect + sign on a real Android device | works (screen-recorded) |
| Lighthouse PWA installability / a11y score on `/` and `/c/[pda]` | installable / ≥ 90 |
| Program compute use per instruction | ≤ 100 k CU (see `TESTING_SPEC.md`) |

## 5. Scope — feature list with priority

Priority: **P0** = must ship for the demo; **P1** = should ship, cut first if time is short; **P2** = stretch / roadmap. IDs map to `SRS.md`.

| Area | Feature | Pri |
|---|---|---|
| Circle | Create circle with rules (members 2–32, amount, period, grace, draw mode, join mode, bond) | P0 |
| Circle | Cancel while forming; bonds refundable | P1 |
| Join | Open join via link; bond escrow; consent screen; auto-activate when full | P0 |
| Join | Invite-only mode (per-wallet invite PDAs) | P1 |
| Rounds | Contribute (incl. late within grace) | P0 |
| Rounds | `cover_missed` from bond; Defaulted state; short pot | P1 |
| Draw | Lottery (two-phase commit/settle) and Rotation (join order); deterministic last winner | P0 |
| Draw | Draw receipt + public Verify page | P0 |
| Draw | Re-request after expiry; attempt cap | P1 |
| Payout | Instant payout, completion, bond refund | P0 |
| Safety | Safety Meter, exposure maths, consent summary | P0 |
| Wallet | Wallet Standard + MWA (Android) + **Demo wallets** | P0 |
| Demo | In-app faucet (devnet SOL + test USDC) | P0 |
| Off-chain | Supabase mirror, activity feed, Realtime | P1 |
| Off-chain | Sign-in with Solana (Supabase Web3 auth), profiles | P1 |
| Off-chain | Invite short-links `/j/{code}` | P1 |
| Voice | ElevenLabs voice summaries (EN + Amharic) | P1 |
| Reminders | In-app reminders; Web Push | P1 / P2 |
| i18n | English + Amharic UI | P1 |
| PWA | Installable PWA | P1 |
| Mobile | WebView-shell APK via `solana-mobile webshell` | P2 |
| Reputation | On-chain track record (completed circles, missed payments) | P2 |
| Randomness | VRF adapter (ORAO or MagicBlock) | P2 |
| Growth | Telegram bot reminders; Solana Actions "Join" blink; Firecrawl-fed Equb FAQ | P2 |

## 6. Core concepts and glossary

| Term | Meaning |
|---|---|
| **Equb (እቁብ)** | Rotating savings group; also the name of the circle |
| **Circle** | One on-chain Equb instance (`Circle` account + vault) |
| **Member / seat** | One wallet = one seat (index 0..N-1 by join order) |
| **Contribution (መዋጮ)** | Fixed amount **C** each member pays per round |
| **Round (ዙር)** | One period; one winner. A circle with N members has up to N rounds |
| **Pot** | Sum collected in a round (normally N×C) |
| **Bond / security deposit (ዋስትና)** | Amount **B** locked at join, auto-used to cover missed payments, refunded at the end |
| **Draw (ዕጣ)** | Selecting the round winner among *eligible* members (not yet won, not defaulted) |
| **Rotation** | Draw mode where the lowest join index among eligible members wins |
| **Grace period** | Time after the deadline during which a late payment is still accepted without penalty before others can trigger bond cover |
| **Coverage ratio** | B ÷ ((N−1)×C): share of the worst-case win-and-run loss that the bond covers |

Amharic terms are **draft translations needing native-speaker review** before public use.

## 7. Key user journeys

1. **Organizer creates** → wizard (basics → rules → safety → review) → one transaction creates circle + vault and (optionally) joins the organizer → shares invite link.
2. **Member joins** → opens `/j/{code}` → sees rules, total commitment (N×C), bond, Safety Meter → connects wallet → *Join & lock bond* → when the last seat is taken the circle **activates** and Round 1 opens.
3. **Contribute** → "Pay 20 USDC" card with countdown → sign → progress ring fills → activity feed shows the payment.
4. **Draw** → when everyone is resolved, "Reveal winner" appears for *every* member → `request_draw` → ~3 slots later `settle_draw` + `payout` (the next round opens when its schedule allows) → **draw ceremony** screen with receipt, ✓ Verify, explorer links → winner is paid.
5. **Someone misses** → after grace, any member (or the keeper) calls `cover_missed`; bond is debited; round proceeds. If the bond is exhausted the member is Defaulted and loses future eligibility.
6. **Completion** → last payout flips the circle to Completed → *Claim bond* for everyone.

## 8. Economics and risk model

An Equb is **zero-interest**: each member pays N×C in total and receives N×C once. The benefit is *timing* (an interest-free advance for early winners, discipline for late ones), not yield. The product must say this plainly.

**Exposure.** If a member wins in round *r* and then stops paying, the group loses at most **(N − r) × C**, reduced by that member's remaining bond. Worst case is round 1: **(N − 1) × C**.

**Worked example** (verified by script): N = 10, C = 20 USDC → pot 200 USDC.

| Round won | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| Max unpaid exposure (USDC) | 180 | 160 | 140 | 120 | 100 | 80 | 60 | 40 | 20 | 0 |

| Bond B | Coverage ratio (vs round-1 exposure) | Missed payments auto-covered |
|---|---|---|
| 0 | 0 % | 0 |
| 40 | 22.2 % | 2 |
| 90 | 50.0 % | 4 |

**Safety Meter tiers (UX heuristic, not a guarantee):** None (B = 0) · Light (< 20 %) · Moderate (20–49 %) · Strong (≥ 50 %). Demo preset: N = 3, C = 10, B = 10 → 50 % (Strong).

**Who bears a default loss?** The defaulter's bond first; any remainder reduces the pot of *later* rounds (their winners bear it). The UI must disclose this on the consent screen.

## 9. Trust model (what the contract guarantees)

| Question | Answer |
|---|---|
| Who holds the money? | A **PDA-owned token vault** per circle. No admin key can move it. |
| What can the organizer do? | Set rules at creation, invite members, cancel **before activation**. **Nothing else.** No withdraw, no pause, no winner override. |
| Who can trigger draw / payout / cover? | **Anyone** (permissionless cranks); outcomes are deterministic from on-chain data. |
| Can the winner be chosen after seeing the result? | No: the eligible set is snapshotted and the seed comes from a *future* slot hash. |
| What is *not* guaranteed? | A validator who leads the commit slot could theoretically bias the hash (economically irrational for small pots; mitigated by VRF later). Program upgrade authority is held by the team on devnet; mainnet would need a multisig/immutability decision. Token issuer (USDC) can freeze accounts. |

## 10. Hackathon strategy

**Sponsor alignment**

| Sponsor / track | What we show |
|---|---|
| **Solana** (Best App Overall) | Anchor program with PDAs, SPL token escrow, verifiable draw, ~sub-cent fees make weekly 20-USDC contributions viable |
| **Solana Mobile** (Seeker prize) | PWA with **Mobile Wallet Adapter** on Android; optional signed APK via `solana-mobile webshell` |
| **Supabase** | Postgres mirror + RLS, **Sign in with Solana**, Realtime feed, Storage for voice clips, scheduled keeper |
| **ElevenLabs** | Amharic + English **voice reminders / draw announcements** (`eleven_v4`) |
| **Firecrawl** (optional, P2) | Fetching public Equb-education content into an in-app FAQ |

**2-minute demo script**

| Time | Beat |
|---|---|
| 0:00–0:15 | "Equb is the savings circle most Ethiopian families know. It runs on notebooks and trust." |
| 0:15–0:35 | Create a 3-member circle (10 USDC, 60 s periods). Show the **Safety Meter**. |
| 0:35–1:05 | Switch demo wallets (and one real phone via MWA): join + lock bond; all three pay; ring fills. |
| 1:05–1:35 | **Reveal winner** → receipt → ✓ *Verify* → pot lands in the winner's wallet. |
| 1:35–1:50 | Tap 🔊: Amharic payment reminder. Show activity feed. |
| 1:50–2:00 | "Non-custodial, verifiable, mobile-first. Next: diaspora pilot and VRF." |

**Judge Q&A cheat-sheet**

| Question | Answer |
|---|---|
| Is this legal in Ethiopia? | Today, the NBE restricts virtual-asset use unless expressly authorised (notices of 27 Feb and 23 Jul 2026). This is a **devnet prototype with valueless test tokens**; real deployment needs regulatory engagement. We start diaspora-first and keep the settlement asset pluggable. *(Not legal advice.)* |
| What if a winner runs? | Bond + auto-cover + disclosed exposure + invite-only mode. We show the exact residual risk instead of hiding it. |
| Can the organizer rig the draw? | No admin path exists; eligible set is snapshotted before the commit slot; anyone can recompute the winner. |
| Why not use Switchboard VRF? | The service shut down on 25 Sep 2026; we avoided a single-oracle dependency and designed a VRF adapter. |
| Why Solana? | Fees are fractions of a cent; confirmation in seconds; mobile wallet standard. |
| Why a stablecoin? | Members save in value that does not swing; USDC devnet mint is supported. |

## 11. Regulatory and responsible positioning

*This section is informational, not legal advice.*

- The **National Bank of Ethiopia** issued a public notice on 27 Feb 2026 prohibiting Birr-paired peer-to-peer crypto trading, and a notice on 23 Jul 2026 stating that use, purchase, sale, exchange, transfer, trading, settlement and **facilitation** of virtual assets are prohibited unless expressly authorised. Commentators note that stablecoins ordinarily fall within scope, that "technology/peer-to-peer" labels do not settle the analysis, and that licensed Birr e-money and mining are treated separately.
- **Consequences for us:** (1) the hackathon build runs on **devnet with valueless tokens**; (2) the UI shows a persistent "Test tokens — no real value" banner; (3) mainnet is disabled by default (`NEXT_PUBLIC_ENABLE_MAINNET=false`) and the agent must **not** add mainnet flows without explicit human approval; (4) the product is **non-custodial** and has no fiat ramp; (5) go-to-market hypothesis is **Ethiopian diaspora communities** where stablecoin use is lawful, plus engagement with regulators/sandboxes; (6) architecture keeps the **settlement asset pluggable** so a licensed e-money or other regulated rail could replace USDC.
- Do not claim regulatory approval anywhere in the product or pitch.

## 12. Risks and mitigations

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Time: deadline unknown, hours left are few | High | High | Vertical slice first; hard cut lines (`IMPLEMENTATION_PLAN.md`); always keep a demoable build |
| Dependency drift (`@solana/web3.js` v3 is now the default `latest`; Anchor TS needs v1) | High | High | Pin exact versions; AGENTS.md rules |
| Randomness weakness | Medium | Medium | Commit-to-future-slot + public verification; disclose; VRF spike later |
| Devnet/RPC instability or rate limits | Medium | High | Dedicated RPC key; retries; recorded demo video as fallback |
| Mobile wallet connectivity (Chrome Local Network Access changes) | Medium | Medium | MWA ≥ 0.5.1; WebView-shell APK; Phantom/Solflare in-app browser fallback |
| Frozen/missing token account | Low | High | ATA validated at join; payout separated from draw |
| Default losses | Medium | Medium | Bond cover, disclosure, invite-only |
| Regulatory | High (for real use) | High | §11 |
| Amharic copy errors | Medium | Low | Draft flag; native review before publishing |
| Supabase JWT claim shape for wallet address undocumented | Medium | Low | Task T-041 verifies; `profiles` binding avoids dependency |

## 13. Roadmap after the hackathon

VRF adapter and attempt-cap fallback → seat release / top-up bond / closing accounts to reclaim rent → on-chain reputation → Telegram/WhatsApp-style reminders and Solana Actions invite → multi-sig/immutable program and audit → regulated settlement-rail integration → diaspora pilot with real organizers.

## 14. Assumptions and open questions

| # | Item | Default we use | Owner |
|---|---|---|---|
| A1 | Submission deadline & required materials | Assume code freeze 4 h before the earliest plausible deadline; read FAQ | Team |
| A2 | AI-assisted coding allowed? Must repo be open source? | Assume allowed and public repo (MIT) | Team |
| A3 | Which Android device for MWA test | Any Android with Phantom or Solflare; Seeker if available | Team |
| A4 | ElevenLabs voice IDs for Amharic/English | Pick in dashboard; set env | Team |
| A5 | Amharic strings | Draft in `UI_UX_SPEC.md` §9; review before showing judges | Native speaker |

## Appendix A — External facts verified on 2026-11-28

Re-verify before relying on them if more than a few days pass.

| Fact | Source |
|---|---|
| Dev3pack Global Hackathon 27–29 Nov 2026; prizes incl. Best App on Solana and Best Mobile App on Solana Mobile (Seeker phones); sponsors Solana, Solana Mobile, ElevenLabs, Supabase, Firecrawl | https://hack.dev3pack.xyz/ |
| Switchboard shut down; support ended 25 Sep 2026 | https://solanacompass.com/news/switchboard-oracle-protocol-shuts-down-giving-solana-defi-six-days-to-migrate |
| Anchor 1.0 stable; Solana 3.x (3.1.10 recommended); TS package `@anchor-lang/core`; LiteSVM default test template; `anchor test` uses Surfpool | https://www.anchor-lang.com/docs/updates/release-notes/1-0-0 |
| `@anchor-lang/core` works only with `@solana/web3.js` v1 | https://v2.anchor-lang.com/docs/v1/clients/ |
| `@solana/web3.js` v3 announced 6 Oct 2026; v1 maintenance-only | https://solanacompass.com/news/solana-foundation-announces-at-solanaweb3js-v3-a-kit-based-rebuild-of-the-classic-javascript-api-with-a-new-wallet-adapter |
| Circle devnet USDC mint `4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU`; faucet 20 USDC / 2 h | https://developers.circle.com/stablecoins/quickstart-transfer-10-usdc-on-solana |
| MWA on web via `@solana-mobile/wallet-standard-mobile` `registerMwa` (client-only) | https://docs.solanamobile.com/mobile-wallet-adapter/web-installation |
| WebView-shell APK (`solana-mobile webshell`), MWA ≥ 0.5.1 | https://docs.solanamobile.com/dapp-publishing/publishing-a-pwa |
| Supabase `signInWithWeb3({chain:'solana'})` | https://supabase.com/docs/guides/auth/auth-web3 |
| ElevenLabs Amharic only on `eleven_v4`, `eleven_v4_turbo` | https://elevenlabs.io/docs/overview/models.md |
| NBE notices (Birr-paired P2P, 27 Feb 2026; virtual assets, 23 Jul 2026) | https://nbe.gov.et/nbe_news/public-notice-notice-on-illegal-birr-paired-peer-to-peer-p2p-transactions-via-trading-platforms/ and https://www.afriwise.com/blog/ethiopias-virtual-asset-ban-explained-what-the-nbes-july-2026-notice-actually-covers |
