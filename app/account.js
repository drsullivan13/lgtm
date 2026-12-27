// Logging in, and saving progress to an account. It's optional: without it, everything stays in this browser.
// Talks to Supabase directly. The database rules in supabase/migrations decide who can see what.

// The key is meant to be public. While HOST is empty, the app doesn't mention accounts.
const LIVE = { HOST: 'https://hzrzhzaocuymclrrkvrh.supabase.co', KEY: 'sb_publishable_MZb3AtBuTLD-R3VIHOLQBQ_vS3pfko6',
  GOOGLE: '636306354546-e6bmlihlpajl97mdc6ansnct804hq2em.apps.googleusercontent.com' }; // LGTM's web client at Google.
const { HOST, KEY, GOOGLE } = globalThis.LGTM_ACCOUNTS ?? LIVE;
const SESSION = 'lgtm.account', TRIP = 'lgtm.login';
export const ready = HOST !== '';
export const PROVIDERS = [['google', 'Google'], ['github', 'GitHub'], ['apple', 'Apple']];

const get = key => { try { return JSON.parse(localStorage.getItem(key)); } catch { return null; } };
const put = (key, value) => { if (value === null) localStorage.removeItem(key); else localStorage.setItem(key, JSON.stringify(value)); };
const hex = bytes => Array.from(bytes, b => b.toString(16).padStart(2, '0')).join('');
const web64 = bytes => btoa(String.fromCharCode(...bytes)).replaceAll('+', '-').replaceAll('/', '_').replaceAll('=', '');

/** Who is logged in: { id, name, from }, or null. */
export const user = () => ready ? get(SESSION)?.user ?? null : null;

/** Thrown when the server says no. Anything else means there was no answer, such as no connection. */
class Refused extends Error { constructor(status) { super(`The server said ${status}`); this.status = status; } }
async function call(path, { token, headers, ...how } = {}) {
  const r = await fetch(HOST + path, { ...how, headers: { apikey: KEY, 'content-type': 'application/json', ...(token ? { authorization: `Bearer ${token}` } : {}), ...headers } });
  if (!r.ok) throw new Refused(r.status);
  const text = await r.text();
  return text ? JSON.parse(text) : null;
}

/** Which logins are switched on, in the order of PROVIDERS. */
export async function logins() {
  const { external } = await call('/auth/v1/settings');
  return PROVIDERS.filter(([id]) => external[id]);
}

/** Leaves for Google, GitHub or Apple. They send people back here with something that only this browser can use.
    Google comes straight back here instead of through the server, because its screen names the place it goes back to. */
export async function leave(provider) {
  const secret = web64(crypto.getRandomValues(new Uint8Array(32)));
  const hash = new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(secret))), here = location.origin + location.pathname;
  put(TRIP, secret);
  location.assign(provider === 'google' && GOOGLE
    ? `https://accounts.google.com/o/oauth2/v2/auth?${new URLSearchParams({ client_id: GOOGLE, redirect_uri: here, response_type: 'id_token', scope: 'openid email profile', nonce: hex(hash), prompt: 'select_account' })}`
    : `${HOST}/auth/v1/authorize?${new URLSearchParams({ provider, redirect_to: here, code_challenge: web64(hash), code_challenge_method: 's256' })}`);
}

/** Finishes a login if people are just back from one: 'in', 'failed', 'cancelled', or null if they aren't. */
export async function arrive() {
  if (!ready) return null;
  const q = new URLSearchParams(location.search), h = new URLSearchParams(location.hash.slice(1));
  const code = q.get('code'), google = h.get('id_token'), error = q.get('error') ?? h.get('error');
  if (!code && !google && !error) return null;
  history.replaceState(null, '', location.pathname);
  const secret = get(TRIP); put(TRIP, null);
  if (error) return error === 'access_denied' ? 'cancelled' : 'failed';
  if (!secret) return 'failed';
  const [kind, proof] = google ? ['id_token', { provider: 'google', id_token: google, nonce: secret }] : ['pkce', { auth_code: code, code_verifier: secret }];
  try { store(await call(`/auth/v1/token?grant_type=${kind}`, { method: 'POST', body: JSON.stringify(proof) })); return 'in'; }
  catch { return 'failed'; }
}

function store(t) {
  const { id, email, user_metadata: m = {}, app_metadata: a = {} } = t.user;
  put(SESSION, { token: t.access_token, again: t.refresh_token, until: Date.now() + t.expires_in * 1000,
    user: { id, name: m.user_name || m.full_name || m.name || email || '', from: PROVIDERS.find(p => p[0] === a.provider)?.[1] ?? '' } });
}

// Only one tab at a time gets a new token, because each one can be used once.
const alone = f => navigator.locks ? navigator.locks.request(SESSION, f) : f();
const token = () => alone(async () => {
  const s = get(SESSION);
  if (!s) throw new Refused(401);
  if (s.until - Date.now() > 6e4) return s.token;
  try { store(await call('/auth/v1/token?grant_type=refresh_token', { method: 'POST', body: JSON.stringify({ refresh_token: s.again }) })); }
  catch (e) { if (e.status >= 400 && e.status < 500 && e.status !== 429) put(SESSION, null); throw e; } // The login has ended.
  return get(SESSION).token;
});

const rows = async path => {
  const all = [];
  for (;;) {
    const page = await call(`/rest/v1/${path}&limit=1000&offset=${all.length}`, { token: await token() });
    all.push(...page);
    if (page.length < 1000) return all;
  }
};
const add = async (table, list, twice = 'ignore-duplicates') => {
  for (let i = 0; i < list.length; i += 200) await call(`/rest/v1/${table}`, { method: 'POST', token: await token(), headers: { prefer: `resolution=${twice},return=minimal` }, body: JSON.stringify(list.slice(i, i + 200)) });
};

/** Brings this browser and the account together. `S` is app.js's saved progress, and it changes in place.
    The account's result for a day wins, because it was there first. Returns whether `S` changed. */
export async function sync(S, save) {
  const me = user();
  if (!me) return false;
  const same = () => user()?.id === me.id; // They may log out while this is waiting.
  const seen = new Map(S.owner && S.owner !== me.id ? [] : S.log.map(e => [e.day, e.score]));
  const days = await rows('results?select=day,score&order=day');
  const news = days.filter(r => seen.get(r.day) !== r.score).map(r => r.day), got = [];
  for (let i = 0; i < news.length; i += 100) got.push(...await rows(`results?select=day,score,data&order=day&day=in.(${news.slice(i, i + 100)})`));
  const runs = await rows('runs?select=id,lesson,score&order=seq');
  const known = await rows('recalls?select=day,on:asked_on,right:streak,ever&order=day');
  if (!same()) return false;

  // From here to `save` nothing waits, so a puzzle finished in the meantime is safe.
  let changed = false;
  if (S.owner !== me.id) {
    if (S.owner) Object.assign(S, { log: [], daily: null, runs: [], recall: {}, asked: null }); // Someone else's progress, which is in their account.
    S.owner = me.id; changed = true;
  }
  if (got.length) {
    const theirs = new Map(got.map(r => [r.day, { ...r.data, day: r.day, score: r.score }]));
    S.log = [...S.log.filter(e => !theirs.has(e.day)), ...theirs.values()].sort((a, b) => a.day - b.day);
    if (S.daily && theirs.has(S.daily.day)) S.daily = null;
    changed = true;
  }
  S.runs.forEach(r => { r[2] ??= crypto.randomUUID(); });
  const kept = new Set(runs.map(r => r.id)), had = new Set(S.runs.map(r => r[2])), mine = S.runs.filter(r => !kept.has(r[2]));
  if (runs.some(r => !had.has(r.id))) { S.runs = [...runs.map(r => [r.lesson, r.score, r.id]), ...mine]; changed = true; }

  // Recall questions: the latest answer counts, and a puzzle once remembered stays remembered.
  const recall = { ...S.recall }, before = JSON.stringify(recall), fresh = new Map(known.map(({ day, ...r }) => [String(day), r]));
  for (const [day, r] of fresh) {
    const own = recall[day], best = !own || r.on > own.on || r.on === own.on && r.right > own.right ? r : own;
    recall[day] = { on: best.on, right: best.right, ever: r.ever || !!own?.ever };
  }
  if (JSON.stringify(recall) !== before) { S.recall = recall; changed = true; }
  const learned = Object.entries(recall).filter(([day, r]) => { const t = fresh.get(day); return !t || t.on !== r.on || t.right !== r.right || t.ever !== r.ever; });
  save();

  // A day in the future is from a clock that was wrong. The server would refuse it, and the rest with it.
  const there = new Set(days.map(r => r.day));
  await add('results', S.log.filter(e => !there.has(e.day) && e.day >= 20800 && e.day <= Date.now() / 864e5 + 1).map(({ day, score, ...data }) => ({ day, score, data })));
  await add('recalls', learned.map(([day, r]) => ({ day: Number(day), asked_on: r.on, streak: r.right, ever: r.ever })), 'merge-duplicates');
  await add('runs', mine.map(([lesson, score, id]) => ({ id, lesson, score })));
  return changed;
}

/** Ends the login in this browser. Other devices stay logged in. */
export async function logOut() {
  const s = get(SESSION); put(SESSION, null);
  if (s) await call('/auth/v1/logout?scope=local', { method: 'POST', token: s.token }).catch(() => { /* It runs out by itself. */ });
}
/** Deletes the account and everything saved in it. */
export async function remove() {
  await call('/rest/v1/rpc/delete_account', { method: 'POST', token: await token(), body: '{}' });
  put(SESSION, null);
}
