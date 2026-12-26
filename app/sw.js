// Keeps the whole app on the phone, so the morning puzzle works offline.
// Answers from the saved copy and refreshes it in the background for next time.
const CACHE = 'lgtm-8';
const FILES = ['./', 'index.html', 'style.css', 'app.js', 'lessons.js', 'engine.js', 'engine-wasm.js', 'account.js', 'privacy.html', 'manifest.webmanifest',
  'fonts/gabarito.woff2', 'fonts/jetbrains-mono.woff2', 'icons/icon-180.png', 'icons/icon-192.png', 'icons/icon-512.png'];
self.addEventListener('install', e => e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES)).then(() => self.skipWaiting())));
self.addEventListener('activate', e => e.waitUntil(caches.keys()
  .then(ks => Promise.all(ks.filter(k => /^(five-lines|lgtm)-/.test(k) && k !== CACHE).map(k => caches.delete(k))))
  .then(() => self.clients.claim())));
self.addEventListener('fetch', e => {
  if (e.request.method !== 'GET' || !e.request.url.startsWith(self.registration.scope)) return;
  if (e.request.url.includes('/daily/')) return; // The app keeps the puzzles it downloads.
  e.respondWith(caches.open(CACHE).then(async c => {
    const saved = await c.match(e.request, { ignoreSearch: true });
    const fresh = fetch(e.request).then(r => { if (r.ok && !new URL(r.url).search) c.put(e.request, r.clone()); return r; });
    if (!saved) return fresh;
    e.waitUntil(fresh.catch(() => {}));
    return saved;
  }));
});
