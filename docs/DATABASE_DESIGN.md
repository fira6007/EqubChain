# EqubChain — Database Design (Supabase / Postgres)

| | |
|---|---|
| **Version** | 1.0 (2026-11-28) |
| **Precedence** | Below `SRS.md` and `ARCHITECTURE.md`. Names of enums, masks, rounds and events come from the SRS. |
| **Scope** | Off-chain data only. Money, membership and winners are authoritative **on chain**; this database is a *verified mirror* plus presentation data (ADR-001). |
| **Canonical migration** | `supabase/migrations/0001_init.sql` — copy the SQL in §4 verbatim, then add new migrations; never edit an applied migration. |

## 1. Principles

| # | Principle |
|---|---|
| DB-1 | **Chain wins.** Mirror rows are overwritten from chain state; if they disagree, the chain is right and the row is stale. |
| DB-2 | **Server-only writes to mirror tables.** `anon` and `authenticated` roles have `SELECT` only (RLS, no write policies). Writes use the service role inside `/api/ingest` and `/api/keeper/*` after verifying the transaction (NFR-SEC-03). |
| DB-3 | **Idempotent upserts guarded by `synced_slot`.** An update applies only if the incoming `synced_slot ≥` the stored one. Activity rows are unique on `(signature, event_index)`. |
| DB-4 | **Public data is public.** Wallet addresses, circle parameters, rounds, members and activity are readable by everyone. Private tables (`notifications`) are owner-only. |
| DB-5 | **Minimal personal data** (NFR-COMP-04): wallet, optional display name/avatar, locale. |
| DB-6 | **Enums are `text` + `CHECK`** with the exact SRS names (`Forming`, `Collecting`, …). Masks are `bigint` (N ≤ 32 ⇒ < 2³²). Token amounts are `numeric(20,0)` base units. Public keys are base58 `text`. |
| DB-7 | **App must work without Supabase** for the core flow (AR-1); no table is required to create, join, pay, draw or claim. |

## 2. Entity overview

```mermaid
erDiagram
  CIRCLES ||--o{ MEMBERS : has
  CIRCLES ||--o{ ROUNDS : has
  CIRCLES ||--o{ ACTIVITY : logs
  CIRCLES ||--o{ INVITE_LINKS : shares
  CIRCLES ||--o{ NOTIFICATIONS : triggers
  PROFILES ||--o{ NOTIFICATIONS : receives_by_wallet
  CIRCLES {
    text pda PK
    text organizer
    text status
    smallint current_round
  }
  MEMBERS {
    text circle_pda FK
    text wallet
    smallint seat
    text status
  }
  ROUNDS {
    text circle_pda FK
    smallint number
    text status
    smallint winner_index
  }
  ACTIVITY {
    bigint id PK
    text signature
    smallint event_index
    text kind
  }
```

| Table | Purpose | Written by | Read by |
|---|---|---|---|
| `circles` | Mirror of `Circle` + off-chain name/description | ingest, keeper | everyone |
| `members` | Mirror of `Member` (incl. closed ones via `left_at`) | ingest, keeper | everyone |
| `rounds` | Mirror of `Round` (draw receipts) | ingest, keeper | everyone |
| `activity` | Feed built from verified events | ingest | everyone |
| `profiles` | Wallet ↔ Supabase user binding, display name, locale | `/api/profile` | everyone (select) |
| `invite_links` | Short code → circle | `/api/invites` | everyone |
| `notifications` | Reminders and results per wallet | keeper | owner only |
| `voice_clips` | Cache index of generated audio | `/api/voice` | everyone |
| `sync_state` | Keeper cursors | keeper | nobody (service role) |
| `rate_limits` | Fixed-window counters | server routes | nobody (service role) |

## 3. Type mapping

| Rust (chain) | TypeScript | SQL | Notes |
|---|---|---|---|
| `Pubkey` | `PublicKey` / `string` | `text` | base58 |
| `u8`, `u32` | `number` | `smallint`, `integer` | |
| `u64` amounts | `bigint` | `numeric(20,0)` | read with `BigInt(String(x))` |
| `u64` masks | `bigint` | `bigint` | read with `BigInt(x)` |
| `u64` slots | `bigint` | `bigint` | |
| `i64` unix seconds | `number` | `timestamptz` | convert with `to_timestamp()` / `new Date(s*1000)` |
| `[u8;32]` | `Uint8Array` | `text` (lower-case hex, 64 chars) | |
| enums (`u8`) | string union | `text` + `CHECK` | names per SRS §1.1 |

## 4. Canonical migration (`supabase/migrations/0001_init.sql`)

```sql
-- EqubChain 0001_init: mirror tables, private tables, helpers, RLS, realtime, storage.
create extension if not exists pgcrypto;

-- ---------- helpers ----------
create table public.profiles (
  user_id      uuid primary key references auth.users(id) on delete cascade,
  wallet       text not null unique check (char_length(wallet) between 32 and 44),
  display_name text check (char_length(display_name) between 1 and 24),
  avatar       text,
  locale       text not null default 'en' check (locale in ('en','am')),
  created_at   timestamptz not null default now()
);

-- Maps the signed-in Supabase user to their wallet. JWT claim path is unverified (OI-2),
-- so the binding lives in profiles and is written by /api/profile after verifying the session.
create or replace function public.current_wallet() returns text
language sql stable security definer set search_path = public as $$
  select wallet from public.profiles where user_id = auth.uid()
$$;

-- ---------- mirror tables ----------
create table public.circles (
  pda            text primary key,
  organizer      text not null,
  circle_id      numeric(20,0) not null,
  mint           text not null,
  vault          text not null,
  name           text not null check (char_length(name) between 1 and 40),
  description    text not null default '' check (char_length(description) <= 280),
  metadata_hash  text not null check (metadata_hash ~ '^[0-9a-f]{64}$'),
  max_members    smallint not null check (max_members between 2 and 32),
  contribution   numeric(20,0) not null check (contribution > 0),
  bond           numeric(20,0) not null check (bond >= 0),
  period_secs    integer not null check (period_secs > 0),
  grace_secs     integer not null check (grace_secs >= 0),
  draw_mode      text not null check (draw_mode in ('Lottery','Rotation')),
  join_mode      text not null check (join_mode in ('Open','InviteOnly')),
  status         text not null check (status in ('Forming','Active','Completed','Cancelled')),
  current_round  smallint not null default 0,
  joined_mask    bigint not null default 0,
  won_mask       bigint not null default 0,
  defaulted_mask bigint not null default 0,
  bonds_held     numeric(20,0) not null default 0,
  pot_held       numeric(20,0) not null default 0,
  created_at     timestamptz not null,
  activated_at   timestamptz,
  synced_slot    bigint not null default 0,
  updated_at     timestamptz not null default now(),
  unique (organizer, circle_id)
);
create index circles_status_idx on public.circles (status);
create index circles_organizer_idx on public.circles (organizer);

create table public.members (
  circle_pda          text not null references public.circles(pda) on delete cascade,
  wallet              text not null,
  seat                smallint not null check (seat between 0 and 31),
  status              text not null check (status in ('Active','Defaulted')),
  bond_remaining      numeric(20,0) not null default 0,
  contributions_paid  smallint not null default 0,
  covered_count       smallint not null default 0,
  late_count          smallint not null default 0,
  won_round           smallint not null default 0,
  joined_at           timestamptz not null,
  left_at             timestamptz,            -- set when the Member account was closed
  synced_slot         bigint not null default 0,
  primary key (circle_pda, wallet)
);
create unique index members_active_seat_uq on public.members (circle_pda, seat) where left_at is null;
create index members_wallet_idx on public.members (wallet);

create table public.rounds (
  circle_pda     text not null references public.circles(pda) on delete cascade,
  number         smallint not null check (number between 1 and 32),
  pda            text not null,
  status         text not null check (status in ('Collecting','DrawRequested','Drawn','PaidOut')),
  opens_at       timestamptz not null,
  deadline       timestamptz not null,
  expected_mask  bigint not null,
  paid_mask      bigint not null default 0,
  covered_mask   bigint not null default 0,
  collected      numeric(20,0) not null default 0,
  eligible_mask  bigint not null default 0,
  draw_method    text check (draw_method in ('Lottery','Rotation','Sole','Fallback')),
  draw_attempts  smallint not null default 0,
  request_slot   bigint,
  commit_slot    bigint,
  entropy_slot   bigint,
  entropy        text check (entropy ~ '^[0-9a-f]{64}$'),
  winner_index   smallint check (winner_index between 0 and 31),   -- null until drawn
  winner         text,                                              -- wallet, resolved from members at payout
  pot            numeric(20,0),
  settled_at     timestamptz,
  paid_at        timestamptz,
  synced_slot    bigint not null default 0,
  primary key (circle_pda, number)
);

create table public.activity (
  id           bigint generated always as identity primary key,
  circle_pda   text not null references public.circles(pda) on delete cascade,
  kind         text not null check (kind in (
    'CircleCreated','InviteCreated','MemberJoined','MemberLeft','CircleCancelled','CircleActivated',
    'RoundOpened','ContributionMade','MissedCovered','MemberDefaulted','DrawRequested','DrawSettled',
    'PayoutSent','CircleCompleted','BondClaimed')),
  signature    text not null,
  event_index  smallint not null,
  slot         bigint not null,
  block_time   timestamptz not null,
  actor        text,
  round_number smallint,
  amount       numeric(20,0),
  payload      jsonb not null default '{}'::jsonb,
  unique (signature, event_index)
);
create index activity_feed_idx on public.activity (circle_pda, block_time desc, id desc);

-- ---------- off-chain product tables ----------
create table public.invite_links (
  code        text primary key check (code ~ '^[A-Za-z0-9]{8}$'),
  circle_pda  text not null references public.circles(pda) on delete cascade,
  created_by  text not null,
  expires_at  timestamptz,
  created_at  timestamptz not null default now()
);
create index invite_links_circle_idx on public.invite_links (circle_pda);

create table public.notifications (
  id          bigint generated always as identity primary key,
  wallet      text not null,
  circle_pda  text references public.circles(pda) on delete cascade,
  kind        text not null check (kind in (
    'round_opened','due_soon','late','draw_ready','you_won','payout_sent','circle_completed','bond_covered')),
  round_number smallint,
  payload     jsonb not null default '{}'::jsonb,
  dedupe_key  text not null,
  read_at     timestamptz,
  created_at  timestamptz not null default now(),
  unique (wallet, dedupe_key)
);
create index notifications_inbox_idx on public.notifications (wallet, read_at, created_at desc);

create table public.voice_clips (
  hash          text primary key check (hash ~ '^[0-9a-f]{64}$'),  -- sha256(locale|voice_id|model|text)
  locale        text not null check (locale in ('en','am')),
  template      text not null,
  text          text not null check (char_length(text) <= 400),
  voice_id      text not null,
  model_id      text not null,
  storage_path  text not null,
  bytes         integer not null,
  created_at    timestamptz not null default now()
);

create table public.sync_state (
  key        text primary key,
  value      jsonb not null,
  updated_at timestamptz not null default now()
);

create table public.rate_limits (
  key          text not null,
  window_start timestamptz not null,
  hits         integer not null default 0,
  primary key (key, window_start)
);

create or replace function public.rate_limit_hit(p_key text, p_limit integer, p_window_secs integer)
returns boolean language plpgsql security definer set search_path = public as $$
declare
  w timestamptz := to_timestamp(floor(extract(epoch from now()) / p_window_secs) * p_window_secs);
  h integer;
begin
  insert into public.rate_limits (key, window_start, hits) values (p_key, w, 1)
  on conflict (key, window_start) do update set hits = public.rate_limits.hits + 1
  returning hits into h;
  return h <= p_limit;
end $$;
revoke all on function public.rate_limit_hit(text, integer, integer) from public, anon, authenticated;
grant execute on function public.rate_limit_hit(text, integer, integer) to service_role;

-- ---------- row level security ----------
alter table public.profiles      enable row level security;
alter table public.circles       enable row level security;
alter table public.members       enable row level security;
alter table public.rounds        enable row level security;
alter table public.activity      enable row level security;
alter table public.invite_links  enable row level security;
alter table public.notifications enable row level security;
alter table public.voice_clips   enable row level security;
alter table public.sync_state    enable row level security;   -- no policies: service role only
alter table public.rate_limits   enable row level security;   -- no policies: service role only

create policy "public read" on public.profiles     for select using (true);
create policy "public read" on public.circles      for select using (true);
create policy "public read" on public.members      for select using (true);
create policy "public read" on public.rounds       for select using (true);
create policy "public read" on public.activity     for select using (true);
create policy "public read" on public.invite_links for select using (true);
create policy "public read" on public.voice_clips  for select using (true);

create policy "owner read"   on public.notifications for select using (wallet = public.current_wallet());
create policy "owner update" on public.notifications for update
  using (wallet = public.current_wallet()) with check (wallet = public.current_wallet());
revoke update on public.notifications from anon, authenticated;
grant  update (read_at) on public.notifications to authenticated;
-- No INSERT/UPDATE/DELETE policies exist on mirror tables: clients cannot write them.

-- ---------- realtime ----------
alter publication supabase_realtime add table
  public.circles, public.members, public.rounds, public.activity, public.notifications;

-- ---------- storage ----------
insert into storage.buckets (id, name, public) values ('voice-clips', 'voice-clips', true)
on conflict (id) do nothing;
-- Writes use the service role (bypasses RLS). No storage policies are added for clients.
```

## 5. Auth binding (Supabase Web3 sign-in)

1. Client calls `supabase.auth.signInWithWeb3({ chain: 'solana', statement: 'Sign in to EqubChain' , ... })` (see API_SPEC §4).
2. Client then calls `POST /api/profile` with the Supabase access token. The server verifies the session, extracts the **verified wallet address** from the user's Web3 identity, and upserts `profiles(user_id, wallet, display_name, avatar, locale)`.
3. RLS uses `public.current_wallet()` (looks up `profiles` by `auth.uid()`).
4. **Task T-041** confirms where the wallet address appears in the user/identity object (OI-2). Until confirmed, `/api/profile` must also require the client to sign a fresh nonce message with the wallet and verify the Ed25519 signature server-side (`tweetnacl`/`@noble/curves`) — this makes the binding safe regardless of the claim path.

## 6. Chain → mirror mapping (ingest and keeper)

**Rule:** after verifying a transaction (API_SPEC §2.1), (a) insert one `activity` row per decoded event, then (b) **re-read the affected accounts from chain** and upsert full state. Events are for history; account reads are for state.

| Event / trigger | Activity `kind` / `actor` / `amount` | State upsert |
|---|---|---|
| `CircleCreated` | kind, actor = organizer | `circles` (+ name/description after hash check, FR-CIR-04) |
| `MemberJoined` / `MemberLeft` | actor = wallet, amount = bond / refunded | `circles` masks and `bonds_held`; `members` row (set `left_at` on leave) |
| `CircleActivated`, `RoundOpened` | — | `circles`, `rounds` |
| `ContributionMade`, `MissedCovered`, `MemberDefaulted` | actor = wallet, amount | `members`, `rounds`, `circles` |
| `DrawRequested`, `DrawSettled` | payload = full receipt | `rounds`, `circles.won_mask` |
| `PayoutSent` | actor = winner, amount = pot | `rounds.winner`, `rounds.pot`, `members.won_round`, `circles.status` if completed |
| `CircleCompleted`, `CircleCancelled`, `BondClaimed` | actor/amount | `circles.status`, `members.left_at`, `bonds_held` |

Account decoding uses the generated IDL types; enums map from `u8` to the exact SRS names; hex fields are lower-case.

## 7. Query patterns (indexes already cover them)

| Use | Query |
|---|---|
| Home: my circles | `members` where `wallet = :me and left_at is null` → join `circles` |
| Home: discover/open circles | `circles` where `status = 'Forming' and join_mode = 'Open'` order by `created_at desc` limit 20 |
| Circle page: members, rounds | `members` and `rounds` by `circle_pda` |
| Activity feed | `activity` by `circle_pda` order by `block_time desc, id desc` limit 30, Realtime subscription filtered by `circle_pda` |
| Inbox | `notifications` where `wallet = :me` order by `created_at desc`; unread = `read_at is null` |
| Invite resolve | `invite_links` where `code = :code` |
| Voice cache | `voice_clips` where `hash = :hash` |

## 8. Notifications and dedupe

`dedupe_key` = `"{kind}:{circle_pda}:{round_number}"` (plus `:{wallet}` when a kind targets one member), so the keeper can run every minute without duplicates. `due_soon` is generated when `now ≥ deadline − min(24 h, 25 % of period)` for members whose bit is not in `paid_mask ∪ covered_mask` (FR-ACT-02). Retention: delete notifications older than 90 days (cron).

## 9. Local development, seed, generated types

- `supabase start` → `supabase db reset` applies migrations and `seed.sql`.
- `seed.sql` may insert demo `circles` only if they match chain state; otherwise leave empty. Demo data is created through the app (Quick demo, FR-DEMO-03).
- Types: `supabase gen types typescript --local > app/src/lib/supabase/types.ts` (commit the result; never hand-edit).
- Production: `supabase link` → `supabase db push`.

## 10. Verification checklist (used in TESTING_SPEC §3.3)

RLS: `anon` insert/update/delete on every mirror table → **denied**; `anon` select → allowed; user A cannot select user B's `notifications`; `update notifications set kind = …` → denied (only `read_at` updatable); `sync_state` and `rate_limits` unreadable by `anon`; `rate_limit_hit` callable only by `service_role`; unique `(signature, event_index)` rejects replays; partial unique index allows seat reuse after `left_at` is set.
