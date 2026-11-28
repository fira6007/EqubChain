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
