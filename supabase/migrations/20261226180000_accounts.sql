-- What people keep in their account: one result per daily puzzle, and the score of each practice run.
-- Everyone can only see and add their own.

create table public.results (
  user_id uuid not null default auth.uid() references auth.users on delete cascade,
  day integer not null check (day between 20800 and 60000), -- Days since 1970, in the player's time zone. Puzzle 1 is 20813.
  score smallint not null check (score between 0 and 100),
  data jsonb not null check (octet_length(data::text) <= 8000), -- The title and the answers, as app.js saves them.
  saved_at timestamptz not null default now(),
  primary key (user_id, day)
);
create index results_day on public.results (day, score); -- For everyone's scores on a day.

create table public.runs (
  user_id uuid not null default auth.uid() references auth.users on delete cascade,
  id uuid not null,
  lesson smallint not null check (lesson between 0 and 255),
  score smallint not null check (score between 0 and 100),
  seq bigint generated always as identity,
  primary key (user_id, id)
);
create index runs_seq on public.runs (user_id, seq);

alter table public.results enable row level security;
alter table public.runs enable row level security;
revoke all on public.results, public.runs from anon, authenticated;

-- No updates: a daily puzzle is played once, so the first result saved is the one that counts.
grant select on public.results, public.runs to authenticated;
grant insert (day, score, data) on public.results to authenticated;
grant insert (id, lesson, score) on public.runs to authenticated;

create policy "read your results" on public.results for select to authenticated using (user_id = (select auth.uid()));
-- Tomorrow is allowed because it starts in New Zealand before it does in UTC.
create policy "add your results" on public.results for insert to authenticated
  with check (user_id = (select auth.uid()) and day <= (now() at time zone 'utc')::date - date '1970-01-01' + 1);
create policy "read your runs" on public.runs for select to authenticated using (user_id = (select auth.uid()));
create policy "add your runs" on public.runs for insert to authenticated with check (user_id = (select auth.uid()));

-- Deletes the account and, through the references above, everything in it.
create function public.delete_account() returns void language sql security definer set search_path = '' as
$$ delete from auth.users where id = (select auth.uid()) $$;
revoke execute on function public.delete_account() from public, anon;
grant execute on function public.delete_account() to authenticated;
