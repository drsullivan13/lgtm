// Takes LGTM off the list of apps that someone logs in to with Apple. Apple asks for this when an account is deleted.
// The iPhone app calls it with a code that Apple has just given it, so no Apple tokens are ever stored.
//
// It needs three secrets, from the key for Sign in with Apple in the Apple developer account:
// APPLE_TEAM_ID, APPLE_KEY_ID and APPLE_KEY, which is the text of the .p8 file.

const APP = 'com.drsullivan13.lgtm';
const APPLE = 'https://appleid.apple.com';
const env = (name: string) => Deno.env.get(name) ?? '';
const web64 = (bytes: Uint8Array) => btoa(String.fromCharCode(...bytes)).replaceAll('+', '-').replaceAll('/', '_').replaceAll('=', '');
const part = (o: unknown) => web64(new TextEncoder().encode(JSON.stringify(o)));

/** Proves to Apple that this is the maker of the app. It's good for five minutes. */
async function secret() {
  const raw = Uint8Array.from(atob(env('APPLE_KEY').replace(/-----[^-]+-----|\\n|\s/g, '')), (c) => c.charCodeAt(0));
  const key = await crypto.subtle.importKey('pkcs8', raw, { name: 'ECDSA', namedCurve: 'P-256' }, false, ['sign']);
  const now = Math.floor(Date.now() / 1000);
  const words = `${part({ alg: 'ES256', kid: env('APPLE_KEY_ID') })}.${part({ iss: env('APPLE_TEAM_ID'), iat: now, exp: now + 300, aud: APPLE, sub: APP })}`;
  const signed = await crypto.subtle.sign({ name: 'ECDSA', hash: 'SHA-256' }, key, new TextEncoder().encode(words));
  return `${words}.${web64(new Uint8Array(signed))}`;
}

const answer = (status: number, o: unknown = {}) => new Response(JSON.stringify(o), { status, headers: { 'content-type': 'application/json' } });

Deno.serve(async (request: Request) => {
  if (request.method !== 'POST') return answer(405);
  // Only for people who are logged in.
  const who = await fetch(`${env('SUPABASE_URL')}/auth/v1/user`, { headers: { apikey: request.headers.get('apikey') ?? '', authorization: request.headers.get('authorization') ?? '' } });
  await who.body?.cancel();
  if (!who.ok) return answer(401);
  const code = await request.json().then((b) => b?.code, () => null);
  if (typeof code !== 'string' || !code || code.length > 2000) return answer(400);
  try {
    const client = { client_id: APP, client_secret: await secret() };
    const ask = (path: string, form: Record<string, string>) => fetch(APPLE + path, { method: 'POST', body: new URLSearchParams({ ...client, ...form }) });
    const got = await ask('/auth/token', { code, grant_type: 'authorization_code' });
    if (!got.ok) throw new Error(`Apple didn't take the code: ${got.status}`);
    const { refresh_token } = await got.json();
    const gone = await ask('/auth/revoke', { token: refresh_token, token_type_hint: 'refresh_token' });
    if (!gone.ok) throw new Error(`Apple didn't revoke: ${gone.status}`);
    return answer(200);
  } catch (e) {
    console.error(e instanceof Error ? e.message : 'failed'); // Never the code or a token.
    return answer(502);
  }
});
