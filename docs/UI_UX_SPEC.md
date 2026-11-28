# EqubChain — UI/UX Specification

| | |
|---|---|
| **Version** | 1.0 (2026-11-28) |
| **Precedence** | Below `SRS.md`, `ARCHITECTURE.md`, `API_SPEC.md`. Behavior is defined by the SRS (`FR-*`); this file defines *how it looks, reads and feels*. |
| **Audience** | AI coding agent building the Next.js PWA (mobile-first, Android Chrome + MWA is the primary device). |
| **Stack** | Next.js App Router, React, Tailwind CSS, `lucide-react` icons, no component library other than small local primitives. |

## 1. Design principles

1. **Trust through visibility.** Every number that matters (pot, deposit, exposure, deadline, who paid) is on screen, plain, and verifiable. Every on-chain claim has an explorer link or a Verify button.
2. **Plain words.** Never show "PDA", "lamports", "slot", "ATA", "bump" (the Verify page's technical inputs table is the one exception). Say "block", "network fee", "deposit", "your token account". Amounts always with unit (`20 USDC`; test mint is labelled `USDC (test)`).
3. **One primary action per screen state** (state matrix §6). Secondary actions are quiet.
4. **Calm money motion.** Animations explain state changes (ring fills, pot slides to winner) and respect `prefers-reduced-motion`.
5. **Familiar Equb language.** Use Equb vocabulary (round, pot, deposit, draw) in English and Amharic (§9). Warm, communal tone; no crypto jargon, no hype.
6. **Honest about risk.** Safety Meter, exposure and "how fair is this?" are first-class, not footnotes (FR-SAF-*, FR-DRW-08).
7. **Works one-handed on a 360 px Android phone**, on flaky networks, with a wallet that may pop up a native sheet.

## 2. Visual system

| Token | Value | Use / contrast (verified) |
|---|---|---|
| `ink` | `#14211B` | Body text on `paper` — 15.7:1 |
| `paper` | `#FBF8F1` | App background (warm) |
| `card` | `#FFFFFF` | Cards, sheets |
| `line` | `#E6E1D4` | Borders, dividers |
| `muted` | `#5B665F` | Secondary text — 5.6:1 on paper |
| `primary` | `#0E7A4F` | Buttons, links; white on primary 5.4:1 |
| `primary-soft` | `#E3F3EA` | Success tints; `primary` text on it 4.7:1 |
| `gold` | `#E0B020` | Winner/accent fills only (never text on white); `ink` on gold 8.2:1 |
| `gold-text` | `#8A6400` | Gold-ish text on white — 5.4:1 |
| `gold-soft` | `#FFF3C4` | Notices; `#7A4B00` text on it 6.7:1 |
| `danger` | `#B42318` / soft `#FDECEA` | Errors, defaulted; white on danger 6.6:1 |
| `info` | `#1D4E89` | Info links, 8.4:1 on white |

- **Type:** Inter (UI) + Noto Sans Ethiopic (Amharic) via `next/font`; base 16 px; scale 12/14/16/18/22/28/36; line-height 1.5; numbers use `tabular-nums`.
- **Spacing/radius/shadow:** 4-px grid (4, 8, 12, 16, 24, 32); radius 12 (cards), 999 (chips), 10 (inputs); shadow `0 1px 2px rgba(20,33,27,.08)`.
- **Touch:** min target 44 × 44 px; bottom-sheet modals on mobile, centered dialogs ≥ 768 px.
- **Iconography:** simple line icons; meaning is never conveyed by color alone (icon + text label always).
- **Logo/PWA icon:** a ring of N dots with one gold dot (the winner) over `primary`; wordmark "EqubChain" with "እቁብ" subtitle. Generate 192/512 px plus maskable PNGs from one SVG (`public/icons/`).
- **Motion:** 150–250 ms ease-out for UI; draw ceremony ≤ 4 s total; reduced-motion = instant state swaps, no confetti.

## 3. Information architecture and routes

| Route | Screen | Auth | Pri |
|---|---|---|---|
| `/` | Home (my circles, open circles, Quick demo, How it works) | none | P0 |
| `/create` | Create wizard | wallet | P0 |
| `/c/[pda]` | Circle page (all states) | none to view; wallet to act | P0 |
| `/c/[pda]/round/[n]/verify` | Verify a draw | none | P0 |
| `/j/[code]` | Invite landing → redirects to `/c/[pda]?invite=1` | none | P1 |
| `/me` | Inbox, profile, language, voice, demo tools | wallet (sign-in optional) | P1 |
| `/learn` | "How Equb works" (static, 5 short cards, EN/AM) | none | P1 |

Navigation: mobile bottom tabs **Home · Create · Me**; desktop top bar with the same links. Top bar always shows: logo, **network badge** ("Devnet · test tokens"), language switch (EN | አማ), wallet button (or demo-wallet switcher).

**Persistent banners** (stacked, dismissible only where noted): (1) *Test tokens — no real value* (NFR-COMP-01, not dismissible when cluster ≠ mainnet); (2) *Demo wallets — not secure* when `NEXT_PUBLIC_DEMO_WALLETS=true`; (3) *Wrong network / writes disabled* (FR-WAL-04, AC-25) with a link to the explanation.

## 4. Shared components

| Component | Spec |
|---|---|
| `WalletButton` | Disconnected: "Connect wallet" (opens Wallet Standard list; on Android Chrome shows "Mobile wallet" first). Connected: short address chip + menu (copy, explorer, disconnect). Demo mode: name chip ("Selam ▾") with a 3-item switcher. |
| `TxButton` | Wraps an async action; states: idle → *Check wallet…* (signing) → *Sending…* → *Confirming…* → success check (800 ms) or error toast. Disables itself while busy. Shows the explorer link after send. |
| `AmountBadge` | `20 USDC` using `formatAmount`; optional secondary line with total commitment. |
| `Countdown` | Live, 1 s tick; uses on-chain deadline. Variants: *Due in 2d 03h* → *Grace: 1d 02h left* → *Late — covers start in …*. Announce changes with `aria-live="polite"` at most once per minute. |
| `ProgressRing` | `role="progressbar"`, `aria-valuenow = resolved`, `aria-valuemax = expected`; center text "2 / 3". |
| `MemberRow` | Avatar (initial), name or short address, "(you)", status chip (below), seat number in a small badge. |
| `StatusChip` | **Paid** (check, green) · **Pending** (hourglass, muted) · **Late** (clock, amber) · **Covered** (shield, info) · **Defaulted** (alert, red) · **Winner R2** (crown, gold). Always icon + text. |
| `SafetyMeter` | Four-segment bar + label `Strong · 50%`; `role="meter"`, `aria-valuenow = coveragePct (cap 100)`, `aria-valuetext = "Strong, deposit covers 50 percent of worst-case loss"`. Tap → bottom sheet "What does this mean?" with the exposure table (`E(1..N)`), the formula in words, and the sentence from BR-05. Tier colors: None gray, Light amber, Moderate gold, Strong green — each with its text label. |
| `ExposureTable` | Rows round → max unpaid obligation, using `exposureByRound`; current round highlighted. |
| `ActivityFeed` | Newest first; each row: icon, sentence ("Abebe paid 10 USDC"), relative time, 🔊 (if voice enabled), tx link. Realtime-updated; skeleton while loading; empty text "Nothing yet — be the first to pay." |
| `AddressChip` | Short address + copy + explorer link; used for circle, vault, winner. |
| `FairnessNote` | The FR-DRW-08 text, collapsible, always present beside a Lottery result. |
| `EmptyState`, `ErrorState`, `Skeleton` | Every list/page has all three; error state has *Retry* and, if the cause is RPC, a "Switch to backup RPC" hint only in dev. |
| `Toast` | Bottom, 4 s, max 2 stacked; errors persist until dismissed. |

## 5. Screens

### 5.1 Home (`/`)

Sections in order: (1) hero — "Your Equb, with nothing hidden." + two buttons **Create an Equb** / **Try the 60-second demo** (Quick demo, FR-DEMO-03; visible only with demo wallets); (2) **My Equbs** (cards: name, status chip, round x/N, next due countdown, my state); (3) **Open Equbs** (Forming + Open, 20 max; card shows seats left, contribution, period, Safety tier); (4) **How it works** — 4 steps with icons: *Join → Pay each round → Draw is verifiable → Winner is paid instantly*; (5) footer: disclaimer (NFR-COMP-02), links.
States: not connected → My Equbs shows a connect prompt; no circles → empty state with Create CTA.

### 5.2 Create wizard (`/create`) — 4 steps, progress dots, back/next

| Step | Fields (validation = SRS FR-CIR-02) |
|---|---|
| 1 Basics | Name (1–40), description (0–280), "I'm also a member" (default on) |
| 2 Rules | Members N (stepper 2–32, default 10), contribution per round (USDC, step 1), frequency **Weekly / Monthly** (segmented), draw **Lottery (fair draw) / Rotation (fixed order)**, joining **Open link / Invite only** |
| 3 Safety | Deposit B (slider 0…N×C, quick chips `0`, `1×C`, `½ pot-exposure`); live `SafetyMeter`, `ExposureTable`, sentence "If someone wins round 1 and stops paying, the group could lose up to **X USDC**; deposits cover **Y %**."; warning (gold-soft) if B = 0 and joining = Open: "Anyone with the link can take a seat without a deposit." |
| 4 Review | Read-only summary; total each member commits (`N×C`), the schedule ("{N} rounds, one {weekly/monthly}"), costs note (network fees, ≈0.0045 SOL one-time setup, plus ≈0.0016 SOL member rent refunded at the end — BR-08), checkbox "I understand these rules can't be changed after creation (FR-CIR-06)". CTA **Create Equb** → B1; on success navigate to `/c/[pda]` and offer **Share invite** (native share sheet or copy link). |

**Demo preset** chip on step 2: fills N=3, C=10, B=10, 60 s period, 20 s grace, Lottery, Open (FR-DEMO-01); only with the `demo` build flag and demo wallets. In demo, frequency shows "Every 60 seconds".

### 5.3 Forming circle / invite landing

Top: circle name, organizer chip, seats `2 / 3 joined` with member avatars. **Rules card** (contribution, frequency, draw mode, joining mode, deposit, total commitment `N×C`). **Safety card** (Meter + one-paragraph explanation). **Consent block** (FR-SAF-02): the FR-SAF-02 facts (test-token notice only when not on mainnet) and a checkbox *"I understand and accept"*. Primary CTA: **Join and lock {B} USDC deposit** (disabled until checked and wallet connected; if no tokens → inline "Get test tokens" button calling the faucet). After the final seat, bundle B2 so the circle starts automatically; show "Equb started 🎉 Round 1 is open".
Secondary: *Share link*, *Leave* (members; refunds deposit), *Cancel* (organizer). InviteOnly without invite: CTA replaced by "Ask the organizer to invite {your address}" + copy-address button.

### 5.4 Active circle page (`/c/[pda]`)

```
┌────────────────────────────────┐
│ ←  Selam Equb          🔊   ⋯  │
│ Round 2 of 3 · every month     │
├────────────────────────────────┤
│          ◜  2 / 3  ◝           │   ProgressRing (paid or covered / expected)
│      Pot so far: 20 USDC       │
│     Due in 02d 03h             │   Countdown
│   [      Pay 10 USDC      ]    │   primary CTA from the state matrix
├────────────────────────────────┤
│ Safety  ▓▓▓▓▓░ Strong · 50 %   │   tap for details
├────────────────────────────────┤
│ Members                        │
│  ① Selam (you)   ✓ Paid        │
│  ② Abebe         ✓ Paid        │
│  ③ Hanna         ⏳ Pending     │
├────────────────────────────────┤
│ Rounds   1 ✓ Abebe · 2 … · 3 … │   each winner links to Verify
│ Activity                       │
│  Abebe paid 10 USDC · 2 m  🔊  │
└────────────────────────────────┘
```

Header menu: share, copy circle address, view vault, view program on explorer, rules, leave (Forming only). **Rules** and **Bond health** (FR-SAF-03) live in an expandable "Details" card. On desktop (≥ 1024 px) use two columns: left = round card + members; right = rounds + activity.

### 5.5 Draw ceremony (modal/page opened by *Reveal winner*)

Four-step vertical stepper, each step with a short plain sentence and a status icon:

```
1  Locking the list of eligible members      ✓
2  Waiting for a future block (3 blocks)     ⏳ ~2 s
3  Picking the winner from that block        …
4  Sending the pot to the winner             …
```

Copy under step 2: "We lock the list first, then use a block that doesn't exist yet. Nobody can change the result." Success view: winner avatar + name with gold ring, **"Abebe wins 30 USDC"**, pot-slides-to-winner animation (omit under reduced motion), buttons **Verify this draw** (→ `/c/[pda]/round/[n]/verify`), **🔊 Hear it** (voice, FR-ACT-04), **Share**, and the `FairnessNote`. Deterministic methods (Rotation/Sole) skip steps 2–3 and say "Next in line" or "Last member left". If the reveal window expired: error banner + **Try again** (calls `request_draw`). If the keeper already settled, the dialog jumps to the success view.

### 5.6 Verify page (`/c/[pda]/round/[n]/verify`) — chain-only, no wallet, no Supabase (FR-VER-01/02)

Layout: result banner (✓ green "Draw verified" / ✗ red "Mismatch — do not trust this result"); **Summary** (winner seat/name, method, round, pot); **Inputs table** with copy buttons (circle address, round number, eligible members as seat list and mask, request slot, commit slot, entropy slot, entropy hash, attempts); **How it was computed** — numbered steps with the live numbers: `randomness = SHA-256("EQUBCHAIN:DRAW:V1" + entropy + circle + round + eligible)` → `k = first 8 bytes mod n = …` → `winner = k-th eligible seat = seat …`; **Checks** list from `verifyRound` (id, label, ✓/✗); **Links** to the request, settle and payout transactions (from `activity` if available, else "search by address"); **FairnessNote** expanded by default; **Copy receipt (JSON)** button (FR-VER-03).

### 5.7 Me (`/me`)

Tabs: **Inbox** (notifications grouped by day; unread dot; tap → circle; 🔊 on each), **Profile** (display name, avatar presets, language; requires sign-in with wallet — button "Sign in with wallet"), **Settings** (voice on/off, voice language EN/አማ, reduce motion override), **Demo tools** (only with demo wallets: switch wallet, **Get test tokens**, reset local demo wallets). Disconnected state shows a connect prompt.

### 5.8 Completed / Cancelled

Banner "This Equb is complete" with a summary table (round → winner → pot) and each member's totals; primary CTA **Claim my deposit {X} USDC** (members still holding a `Member` account; after claim shows "Deposit returned" with tx link). Cancelled: same CTA, explanatory text.

## 6. Primary-action state matrix (circle page) — implement as one pure function `primaryAction(circle, round, me, now)` with unit tests

| Circle | Round | Viewer | Primary CTA | Secondary |
|---|---|---|---|---|
| Forming | — | not member, seat free, invited or open | **Join and lock deposit** | Share |
| Forming | — | not member, InviteOnly, not invited | "Ask the organizer to invite you" | Copy my address |
| Forming | — | member | "Waiting for {k} more" | Share · Leave |
| Forming (full) | — | anyone | **Start the Equb** (`activate_circle`) | — |
| Active | Collecting | member, unpaid | **Pay {C} USDC** | — |
| Active | Collecting | member, paid | "Waiting for others ({paid}/{expected})" | — |
| Active | Collecting, `now > deadline + grace`, unresolved exist | anyone | **Cover missed payments** (`cover_missed`, lowest seat first) | — |
| Active | Collecting, ready | anyone | **Reveal winner** (`request_draw`) | Verify (previous rounds) |
| Active | DrawRequested, `slot ≤ commit` | anyone | "Revealing…" (auto-progress) | — |
| Active | DrawRequested, within window | anyone | **Reveal now** (B3) | — |
| Active | DrawRequested, expired | anyone | **Try again** (`request_draw`) | — |
| Active | Drawn | anyone | **Send payout** (`payout`) | Verify |
| Active | PaidOut, `now < deadline` | anyone | "Next round opens in {countdown}" | Verify |
| Active | PaidOut, `now ≥ deadline` | anyone | **Open round {n+1}** | — |
| Completed / Cancelled | — | has `Member` account | **Claim my deposit** | Verify |
| Completed / Cancelled | — | otherwise | none (read-only) | Verify |
| any | any | wrong cluster / mainnet disabled | disabled with reason | — |

Non-members see the same data read-only with the label "You're watching this Equb".

## 7. Interaction patterns

- **Transaction lifecycle** (`useTx`): idle → signing → sending → confirming (`confirmed`) → done/error. Show an explorer link as soon as a signature exists. After success: invalidate queries, call ingest, toast with the short message ("Payment sent").
- **Optimistic updates:** none for money; only the button state. UI reads truth from chain subscriptions.
- **Wallet prompts:** before a signature, show a one-line explanation of what the wallet will ask ("You'll send 10 USDC to the Equb vault"). On MWA, keep the page foregrounded and show "Waiting for your wallet…" with a cancel link.
- **Connection loss:** show a top "Reconnecting…" strip; retry with backoff (NFR-REL-01); stale data gets a "Updated 2 min ago" label.
- **Forms:** inline validation under fields, never only toasts; numbers use `inputmode="decimal"`; amounts in USDC with up to 2 decimals for display (token has 6).
- **Confirmation for destructive actions** (Leave, Cancel): bottom sheet with consequences and a single red button.
- **Time:** show local time with relative phrasing; hovering/long-press shows the absolute UTC time. Rounds are anchored by on-chain time, not the device clock; if the device clock differs by > 2 min from the chain clock, show a gentle notice.

## 8. Error and empty-state copy (`errors.*` keys from SRS §9)

Show the mapped message in a toast or inline; also show a "Details" disclosure with the raw code (`6014`) for support.

| Key | English |
|---|---|
| `invalidMemberCount` | Choose between 2 and 32 members. |
| `invalidContribution` | The contribution must be more than zero. |
| `invalidPeriod` | Pick weekly or monthly. |
| `invalidGrace` | The grace period can't be longer than a round. |
| `invalidBond` | The deposit can't be more than the full pot. |
| `mathOverflow` | That number is too large. |
| `notOrganizer` | Only the organizer can do this. |
| `circleNotForming` | This Equb has already started or closed. |
| `circleNotActive` | This Equb isn't running right now. |
| `circleFull` | All seats are taken. |
| `notInvited` | This Equb is invite-only. Ask the organizer to invite your wallet. |
| `invalidTokenAccount` | Your token account isn't ready. Get test tokens first. |
| `notReadyToActivate` | Waiting for more members before the Equb can start. |
| `notExpectedThisRound` | You aren't part of this round. |
| `alreadyResolved` | This payment is already settled. |
| `roundNotCollecting` | This round isn't collecting payments. |
| `graceNotOver` | The grace period isn't over yet. |
| `roundNotReady` | Some members haven't paid yet. |
| `drawNotRequested` | The draw hasn't started. |
| `drawTooEarly` | Almost there — waiting for the next block. |
| `drawWindowExpired` | The reveal window passed. Start the draw again. |
| `drawWindowStillOpen` | The draw is still in progress. |
| `slotHashUnavailable` | The block isn't available yet. Try again in a moment. |
| `roundNotDrawn` | There is no winner yet. |
| `noEligibleMembers` | No eligible members remain. |
| `roundNotPaidOut` | The winner hasn't been paid yet. |
| `tooEarlyForNextRound` | The next round opens when this one ends. |
| `notClaimable` | You can claim your deposit when the Equb is finished or cancelled. |
| `wrongRound` | That round isn't current. Refresh and try again. |
| `coverOutOfOrder` | Another member has to be handled first. Try again. |
| `walletRejected` | You cancelled the request. |
| `insufficientSol` | Not enough SOL for network fees. Use the faucet. |
| `insufficientTokens` | Not enough tokens. Use the faucet. |
| `network` | Network problem. Retrying… |
| `unknown` | Something went wrong. Please try again. |

Empty states: Home "No Equbs yet — create one or join with a link."; Activity "Nothing yet — be the first to pay."; Inbox "You're all caught up."

## 9. Internationalization (EN + Amharic) — FR-I18-01

- Dictionary files `app/src/i18n/en.json` (source of truth) and `am.json`; helper `t('namespace.key', vars)`; missing Amharic keys fall back to English. Namespaces: `app, nav, home, create, join, circle, draw, verify, me, status, errors, voice, common`.
- Locale: `localStorage('locale')`, default from `navigator.language` (`am` → Amharic), editable in the top bar and `/me`. Set `<html lang>`. Use `Intl.NumberFormat`/`DateTimeFormat` with the locale; the Ethiopian calendar is **not** used in MVP (P2).
- **All Amharic below is a draft translation; native-speaker review is required before showing it publicly (OI-4).** Show a small "Draft translation" tag in Settings when `am` is active.

| Key | English | አማርኛ (draft) |
|---|---|---|
| `app.testBanner` | Test tokens — no real value | የሙከራ ቶከኖች — እውነተኛ ዋጋ የላቸውም |
| `nav.home` / `nav.create` / `nav.me` | Home / Create / Me | መነሻ / ፍጠር / እኔ |
| `home.create` | Create an Equb | እቁብ ይፍጠሩ |
| `home.myEqubs` | My Equbs | የእኔ እቁቦች |
| `home.openEqubs` | Open Equbs | ክፍት እቁቦች |
| `home.demo` | Try the 60-second demo | የ60 ሰከንድ ማሳያውን ይሞክሩ |
| `common.members` | Members | አባላት |
| `common.contribution` | Contribution | መዋጮ |
| `common.round` | Round | ዙር |
| `common.pot` | Pot | ጠቅላላ ገንዘብ |
| `common.deposit` | Security deposit | ዋስትና |
| `common.weekly` / `common.monthly` | Weekly / Monthly | ሳምንታዊ / ወርሃዊ |
| `create.drawLottery` / `create.drawRotation` | Fair draw / Fixed order | ዕጣ / በተራ |
| `create.joinOpen` / `create.joinInvite` | Open link / Invite only | ክፍት ሊንክ / በግብዣ ብቻ |
| `join.cta` | Join and lock deposit | ተቀላቀሉ እና ዋስትና ያስቀምጡ |
| `join.consent` | I understand and accept these rules | ደንቦቹን ተረድቼ ተቀብያለሁ |
| `circle.pay` | Pay {amount} USDC | {amount} ዩኤስዲሲ ይክፈሉ |
| `circle.reveal` | Reveal winner | አሸናፊውን ይግለጹ |
| `circle.payout` | Send payout | ክፍያውን ይላኩ |
| `circle.claim` | Claim my deposit | ዋስትናዬን ልውሰድ |
| `status.paid` / `status.pending` | Paid / Pending | ከፍለዋል / በመጠባበቅ ላይ |
| `status.winner` | Winner | አሸናፊ |
| `draw.winnerWins` | {name} wins {amount} USDC | {name} {amount} ዩኤስዲሲ አሸነፉ |
| `draw.verify` | Verify this draw | ዕጣውን ያረጋግጡ |
| `verify.ok` | Draw verified | ዕጣው ተረጋግጧል |
| `verify.fail` | Mismatch — do not trust this result | አለመመሳሰል — ይህን ውጤት አይመኑ |
| `common.connectWallet` | Connect wallet | ቦርሳ ያገናኙ |
| `common.language` | Language | ቋንቋ |

**Voice templates (spoken text; same IDs as API_SPEC §5):**

| Template | አማርኛ (draft) |
|---|---|
| `round_open` | የ{circle} ዙር {round} ተከፍቷል። እባክዎ {amount} ዩኤስዲሲ ይክፈሉ። |
| `payment_due` | ማስታወሻ፦ ለ{circle} {amount} ዩኤስዲሲ በ{hours} ሰዓት ውስጥ መከፈል አለበት። |
| `draw_result` | {name} የ{circle} ዙር {round} አሸናፊ ሆነዋል። ዕጣውን በመተግበሪያው ማረጋገጥ ይችላሉ። |
| `payout_sent` | {amount} ዩኤስዲሲ ለ{name} ተልኳል። |
| `circle_complete` | {circle} ተጠናቋል። አሁን ዋስትናዎን መውሰድ ይችላሉ። |
| `bond_covered` | የ{name} ያልተከፈለ መዋጮ ከዋስትናው ተሸፍኗል፦ {amount} ዩኤስዲሲ። |

Voice UX: a 🔊 button on feed rows, notifications and the ceremony; one clip plays at a time; "voice off" setting hides the buttons; if generation fails, English falls back to `speechSynthesis`, Amharic hides the button (API_SPEC §2.5).

## 10. Accessibility (NFR-ACC-01)

WCAG 2.2 AA: contrast per §2; visible 2-px focus ring (`primary`, offset 2); all controls labelled (icons have `aria-label`); logical heading order; progress/meter roles as in §4; live regions for tx status (`role="status"`), errors (`role="alert"`); dialogs trap focus and restore it; no information by color alone; targets ≥ 44 px; supports 200 % text zoom without horizontal scroll; Amharic text lines never clipped (allow wrapping, `line-height ≥ 1.6` for Ethiopic).

## 11. PWA and Android specifics

- `manifest.webmanifest`: `name` "EqubChain", `short_name` "Equb", `start_url` "/", `display` "standalone", `theme_color` `#0E7A4F`, `background_color` `#FBF8F1`, icons 192/512 + maskable; shortcuts: *Create*, *My Equbs*.
- Service worker: cache the app shell and static assets only; **never cache RPC, API or Supabase responses**; offline screen "You're offline — Equb data can't be refreshed."
- **MWA:** on Android Chrome, the wallet list shows "Mobile wallet" (registered via `registerMwa`); signing opens the installed wallet (Phantom/Solflare/Seeker wallet); on return, the app resumes the pending `useTx`. If no wallet is installed, show "Install a Solana wallet" with store links.
- **Share:** `navigator.share` with the invite URL (`/j/{code}`) and text "Join my Equb on EqubChain"; fallback to copy.
- **APK (P2):** `solana-mobile webshell` wraps the production URL; no UI differences.

## 12. UX acceptance checklist (used with AC-17, AC-18, AC-22, AC-23)

- [ ] Every screen has loading, empty and error states (FR-UX-01).
- [ ] Every transaction shows pending → confirmed with an explorer link (FR-UX-02).
- [ ] Consent checkbox gates the Join button (AC-17).
- [ ] Safety Meter and exposure table appear in Create step 3, join page and circle page (FR-SAF-01).
- [ ] FairnessNote appears wherever a Lottery result is shown (FR-DRW-08).
- [ ] Test-token banner is visible on every page on devnet (NFR-COMP-01).
- [ ] No jargon strings (`PDA`, `lamports`, `ATA`, `bump`, `sysvar`) in `en.json`/`am.json`, and no `slot`/`blockhash` outside the `verify` namespace, which is the auditor view (lint test UT-09).
- [ ] Layout works at 360 × 640, 768, 1280; no horizontal scroll.
- [ ] Lighthouse a11y ≥ 90 and PWA installable on `/` and `/c/[pda]`.
