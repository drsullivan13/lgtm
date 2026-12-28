import { UNITS, LESSONS } from './lessons.js';
import * as engine from './engine.js';
import * as account from './account.js';

const NAME = 'LGTM', KEY = 'five-lines.v1', SHELF = 'lgtm.puzzles', LINK = 'https://drsullivan13.github.io/lgtm/';
const ANSWER = [0, 1, 2, 3, 4], MARK = ['×', '↕', '✓'], SHARE = ['🪤', '🟨', '🟩'], HEAT = ['⬛', '🟨', '🟩'];
const app = document.getElementById('app'), say = t => { document.getElementById('say').textContent = t; };
const esc = s => String(s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);
const num = n => n.toLocaleString('en-US');
const days = n => n === 1 ? '1 day' : `${n} days`;
const calm = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
const wait = ms => new Promise(r => setTimeout(r, ms));
const buzz = ms => { try { navigator.vibrate?.(ms); } catch { /* No haptics here. */ } };

// Days are whole numbers in the player's own time zone. Puzzle 1 was on December 26, 2026, in every app.
const dayOf = d => Math.floor(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()) / 864e5);
const today = () => dayOf(new Date());
const FIRST = Date.UTC(2026, 11, 26) / 864e5;
const no = day => day - FIRST + 1;
const iso = day => new Date(day * 864e5).toISOString().slice(0, 10);
const date = (day, how) => new Date(day * 864e5).toLocaleDateString('en-US', { timeZone: 'UTC', ...how });

// Saved on this device: `log` has one entry per day played, `daily` is today's puzzle in progress,
// and `runs` holds the lesson and score of each practice run. Once someone logs in, `owner` is their account,
// and each run also has an id.
let S = { log: [], daily: null, runs: [] };
try { const saved = JSON.parse(localStorage.getItem(KEY)); if (Array.isArray(saved?.log)) S = saved; } catch { /* Play without saving. */ }
if (S.recall && typeof S.recall !== 'object') delete S.recall;
if (!S.runs) S = { log: S.log, daily: null, runs: S.log.map(e => [e.id, e.score]) };
const keep = (key, value) => { try { localStorage.setItem(key, JSON.stringify(value)); } catch { /* Play without saving. */ } };
const save = () => keep(KEY, S);

// Puzzles that were downloaded, by day. A played puzzle stays, so the history can show it.
let shelf = {};
try { shelf = JSON.parse(localStorage.getItem(SHELF)) ?? {}; } catch { /* Download them again. */ }

const begun = day => shelf[day] && (entry(day) || S.daily?.day === day && started(S.daily));
/** Gets the puzzle for a day: 'ready', 'offline', or 'update' when the app is too old for it.
    Until someone starts a puzzle, this looks for a corrected one. */
async function load(day) {
  const had = shelf[day] ? 'ready' : 'offline';
  if (begun(day)) return had;
  let p;
  try {
    const r = await fetch(`daily/${iso(day)}.json`, { cache: 'no-cache' });
    if (r.ok) p = await r.json();
    else if (r.status !== 404) return had;
  } catch { return had; }
  if (begun(day) || cur && !cur.practice && cur.day === day && view !== 'home') return had; // They started while it was loading.
  // If a day was missed, everyone gets the same lesson from the library.
  if (!p) { const i = no(day) % LESSONS.length, l = LESSONS[(i + LESSONS.length) % LESSONS.length]; p = { ...l, v: 1, kind: 'build', topic: UNITS[l.unit], race: tabled(LESSONS.indexOf(l)), spare: true }; }
  if (p.v !== 1 || !KINDS[p.kind]) return 'update';
  if (p.spare && day !== today() && !entry(day)) return 'offline';
  shelf[day] = p; keep(SHELF, shelf);
  return 'ready';
}
const tabled = id => { const r = LESSONS[id].race; return { ...r, a: r.n.map(n => engine.race(id, n, false)), b: r.n.map(n => engine.race(id, n, true)) }; };
/** Downloads the next few mornings, so they also work without a connection. */
const stock = async () => {
  for (let d = 1; d <= 3; d++) if (await load(today() + d) !== 'ready') break;
  // Puzzles played before cards, recall questions and takeaways existed get them now. The puzzle itself stays as it was played.
  for (const [day, p] of Object.entries(shelf)) {
    if (p.takeaway || p.spare || !entry(Number(day))) continue;
    try {
      const r = await fetch(`daily/${iso(Number(day))}.json`, { cache: 'no-cache' }); if (!r.ok) continue;
      const { card, more, recall, takeaway } = await r.json(); Object.assign(p, { card, more, recall, takeaway }); keep(SHELF, shelf);
    } catch { return; }
  }
};

let cur = null;   // The puzzle on screen: either S.daily or a practice run, which isn't saved.
let card = null, cardFrom = 'library';  // The pattern card on screen, and the screen it was opened from.
let view = 'home', frame = 0, shownDay = today(), got = 'loading', month = null, busy = false, held = null;
let again = false; // The lesson was opened from the result, so it leads back there.

const entry = day => S.log.find(e => e.day === day);
const content = c => c.practice || c.id !== undefined ? { ...LESSONS[c.id], kind: 'build', topic: UNITS[LESSONS[c.id].unit], race: tabled(c.id) } : shelf[c.day];
const allDays = () => [...new Set(S.log.map(e => e.day))].sort((a, b) => a - b);
const streak = () => engine.streak(allDays(), today());
const best = id => Math.max(-1, ...S.runs.filter(r => r[0] === id).map(r => r[1]));
const nextId = () => engine.pick(S.runs.slice(-100).map(r => r.slice(0, 2)), LESSONS.length);

/** One card for each pattern people have played, newest first, with the puzzle it came from. */
function deck() {
  const won = new Map(), all = Object.values(shelf);
  for (const e of [...S.log].reverse()) { const p = e.id === undefined && shelf[e.day], from = p && all.find(x => x.card && x.topic === p.topic); if (from && !won.has(p.topic)) won.set(p.topic, { ...p, card: from.card, more: from.card.more }); }
  return won;
}
/** Lines filled on a pattern's sun, out of five: one for each day at 90 or more, and one for each puzzle recalled later. */
const filled = topic => Math.min(5, S.log.filter(e => e.id === undefined && shelf[e.day]?.kind === 'case' && shelf[e.day].topic === topic).reduce((n, e) => n + (e.score >= 90) + (S.recall?.[e.day]?.ever ? 1 : 0), 0));
/** The day of the earlier puzzle to ask about today, or undefined. Each right answer makes the next wait longer. */
function due() {
  if (S.asked?.on === today()) return S.asked.day;
  const late = S.log.filter(e => e.id === undefined && shelf[e.day]?.recall && e.day < today()).map(e => { const r = S.recall?.[e.day]; return [today() - (r?.on ?? e.day) - engine.gap(r?.right ?? 0), e.day]; }).filter(x => x[0] >= 0);
  return late.sort((a, b) => b[0] - a[0] || a[1] - b[1])[0]?.[1];
}
function recallBox() {
  const day = due(); if (day === undefined || !shelf[day]?.recall) return '';
  const q = shelf[day].recall, done = S.asked?.on === today(), pick = done ? S.asked.pick : null, ago = today() - day;
  return `<div class="note recall"><p class="soft">Still got it? From ${ago === 1 ? 'yesterday' : `${ago} days ago`}</p><h2>${esc(q.q)}</h2>
    <div class="opts">${q.o.map((o, i) => option('recall', i, esc(o), done ? [pick] : [], q.a, done)).join('')}</div>
    ${done ? `<p><b>${pick === q.a ? 'Still got it.' : 'It slipped.'}</b> ${esc(q.why)} ${pick === q.a ? `You’ll see it again in ${days(engine.gap(S.recall[day].right))}.` : 'You’ll see it again in 2 days.'}</p>` : '<p class="soft">One try. It doesn’t change today’s score.</p>'}</div>`;
}
const mini = topic => `<span class="fill" role="img" aria-label="${filled(topic)} of 5 lines filled">${sun(filled(topic))}</span>`;
/** What to remember from a puzzle: the principle, why it holds, and where it comes up at work. */
const takeaway = p => `<div class="take"><h2>What to take away</h2>${p.takeaway
  ? `<p class="say">${esc(p.takeaway.say)}</p><p>${esc(p.takeaway.why)}</p><p><b>Where you’ll meet it:</b> ${esc(p.takeaway.where)}</p>`
  : `<p>${esc(p.idea[0])}</p><p><b>${p.kind === 'review' ? 'Look for it when' : 'Reach for it when'}</b> ${esc(p.cue)}.</p>`}
      ${deeper(p)}<button class="more" data-do="review">See the lesson again</button></div>`;
const deeper = p => p.more ? `<p>Go deeper: <a href="${esc(p.more[1])}" target="_blank" rel="noopener">${esc(p.more[0])}</a></p>` : '';
const draw = p => p.kind === 'case' ? { hands: [], held: [], sends: [], pick: [null, null, null], verdict: null, hunt: [] } : { find: [], sends: [], pick: [null, null, null], verdict: null, hunt: [] };
function begin(id) {
  const day = today(), practice = id !== undefined;
  if (!practice && S.daily?.day === day) { cur = S.daily; return; }
  const seed = practice ? id * 101 + day : no(day) * 101;
  cur = { day, practice, stage: 0, cost: [] };
  if (practice) cur.id = id;
  if (content(cur).kind !== 'build') Object.assign(cur, draw(content(cur)));
  else Object.assign(cur, { slots: [null, null, null, null, null], next: 0, tries: [], steer: [], bank: engine.shuffle(seed, 8), opts: engine.shuffle(seed + 7, 4) });
  if (!practice) { S.daily = cur; save(); }
}
const started = c => c && (c.stage > 0 || c.cost.length > 0 || c.tries?.length > 0 || c.find?.length > 0 || c.held?.length > 0 || c.slots?.some(x => x !== null));

// What each round came to: the try it was solved on, or 0.
const at = (picks, a) => picks.indexOf(a) + 1;
const same = (a, b) => a.every((x, i) => x === b[i]);
const right = p => p.steer.parts.map(x => x.a);
const buildTry = c => c.tries.findIndex(t => same(t, ANSWER)) + 1;
const marks = c => c.tries.map(t => engine.mark(t, ANSWER));

// The last round: 1 is right, 2 is a bug that was blocked but not found, and 0 is wrong or not finished.
// Once they decide, people get two tries to tap the line with the bug.
const hunting = (c, p) => c.verdict !== null && !p.fix.ok && p.fix.a !== undefined && !!c.hunt && !c.hunt.includes(p.fix.a) && c.hunt.length < 2;
const judged = (c, p) => c.verdict !== p.fix.ok || hunting(c, p) ? 0 : p.fix.ok || !c.hunt?.length || c.hunt.includes(p.fix.a) ? 1 : 2;
const shippedBug = (c, p) => p.kind !== 'build' && c.verdict === true && !p.fix.ok;

// Each kind of puzzle: its rounds, and how it scores.
const KINDS = {
  build: {
    rounds: [build, cost, steer], names: ['Build it', 'Price it', 'Check your agent'],
    solved: (c, p) => [buildTry(c), at(c.cost, p.cost.a), at(c.steer, p.steer.a)],
    tries: [5, 2, 2], used: c => [c.tries.length, c.cost.length, c.steer.length],
    score: s => engine.score(...s),
  },
  review: {
    rounds: [find, cost, comment, verdict], names: ['Find it', 'Price it', 'Tell your agent', 'Merge it?'],
    solved: (c, p) => [at(c.find, p.pr.a), at(c.cost, p.cost.a), c.sends.findIndex(s => same(s, right(p))) + 1, judged(c, p)],
    tries: [4, 2, 3, 1], used: (c, p) => [c.find.length, c.cost.length, c.sends.length, c.verdict === null || hunting(c, p) ? 0 : 1],
    score: s => engine.reviewScore(...s),
  },
  case: {
    rounds: [cost, hands, comment, verdict], names: ['Read the signs', 'Work it out', 'Brief your agent', 'Merge it?'],
    solved: (c, p) => [at(c.cost, p.cost.a), c.hands.findIndex(h => h.length === p.hands.a.length && same(h, p.hands.a)) + 1, c.sends.findIndex(s => same(s, right(p))) + 1, judged(c, p)],
    tries: [2, 3, 3, 1], used: (c, p) => [c.cost.length, c.hands.length, c.sends.length, c.verdict === null || hunting(c, p) ? 0 : 1],
    score: ([cost, hands, ask, verdict]) => engine.reviewScore(hands, cost, ask, verdict),
  },
};
const solved = (c, p) => KINDS[p.kind].solved(c, p);
const over = (c, p, i = c.stage) => solved(c, p)[i] > 0 || KINDS[p.kind].used(c, p)[i] >= KINDS[p.kind].tries[i];
const points = (c, p) => KINDS[p.kind].score(solved(c, p));
/** The score to show. A finished day keeps the score it was saved with, even if its puzzle was corrected later. */
const final = (c, p) => (c.practice ? null : entry(c.day)?.score) ?? points(c, p);

// The sun: a disc cut into five lines. `lit` of them are filled.
const SUN = [[0, 30], [36, 26], [68, 22], [96, 17], [119, 11]];
const sun = (lit, extra = '') => `<svg class="sun ${extra}" viewBox="0 0 260 132" aria-hidden="true"><defs><clipPath id="disc"><circle cx="130" cy="130" r="130"/></clipPath></defs><g clip-path="url(#disc)">${SUN.map(([y, h], i) => `<rect style="--k:${4 - i}" class="${5 - i <= lit ? 'lit' : ''}" x="0" y="${y}" width="260" height="${h}"/>`).join('')}</g></svg>`;
const litFor = score => Math.max(1, Math.round(score / 20));

const bar = (title, c, p) => `<div class="bar"><div class="wrap"><button class="shut" data-do="home" aria-label="Close"><svg width="20" height="20" viewBox="0 0 20 20" stroke="currentColor" stroke-width="3" stroke-linecap="round"><path d="M3 3l14 14M17 3L3 17"/></svg></button><b>${title}</b>${c ? `<span class="steps" aria-hidden="true">${KINDS[p.kind].rounds.map((_, i) => `<i class="${i <= c.stage ? 'on' : ''}"></i>`).join('')}</span>` : ''}</div></div>`;
const dock = (label, act, off) => `<div class="dock"><div class="wrap"><button class="btn" data-do="${act}" ${off ? 'disabled' : ''}>${label}</button></div></div>`;
const squares = (m, signs = MARK) => `<span class="row" role="img" aria-label="${m.map(x => ['no', 'close', 'right'][x]).join(', ')}">${m.map((x, k) => `<span class="sq m${x}" style="--k:${k}">${signs[x]}</span>`).join('')}</span>`;
const bars = b => `<span class="bars" aria-hidden="true">${[5, 4, 3, 2, 1].map(k => `<i class="${b >= 0 && k <= litFor(b) ? 'on' : ''}"></i>`).join('')}</span>`;
const until = () => { const n = new Date(), m = Math.ceil((new Date(n.getFullYear(), n.getMonth(), n.getDate() + 1) - n) / 6e4); return `${Math.floor(m / 60)} h ${m % 60} min`; };

const views = {
  home() {
    const day = today(), done = entry(day), c = S.daily, p = shelf[day], mid = !done && c?.day === day && started(c), run = streak();
    const lit = done ? litFor(done.score) : mid ? Math.min(4, c.stage + 1) : 0;
    const talk = done ? `<h1 tabindex="-1">${done.score} out of 100</h1><p>${verdictFor(done.score, bugIn(done))}. Puzzle ${no(day) + 1} arrives in <span id="until">${until()}</span>.</p>
        <div class="go"><button class="btn" data-do="result" data-v="${day}">See and share your result</button></div>`
      : got !== 'ready' ? `<h1 tabindex="-1">${{ loading: 'One moment', offline: 'No puzzle yet', update: 'Time to update' }[got]}</h1><p>${{ loading: 'Getting today’s puzzle.', offline: 'Today’s puzzle didn’t load. Check your connection and try again. The library works offline.', update: `Today’s puzzle needs a newer ${NAME}. Update it, then come back.` }[got]}</p>${got === 'offline' ? '<div class="go"><button class="btn" data-do="again">Try again</button></div>' : ''}`
      : `<h1 tabindex="-1">${esc(p.title)}</h1><p>${esc(p.hook)}</p><div class="go">${mid
        ? '<button class="btn" data-do="daily">Continue</button><button class="btn line" data-do="lesson">Read the lesson</button>'
        : `<button class="btn" data-do="daily">${{ case: 'Look into it', review: 'Start the review', build: 'Start building' }[p.kind]}</button><button class="btn line" data-do="lesson">Read the lesson first</button>`}</div>${newHere() ? '<p class="pattern">New here? It takes about five minutes, and you get one go a day.</p>' : p.kind === 'case' ? `<p class="pattern">This week’s pattern: ${esc(p.topic)}</p>` : ''}`;
const played = S.log.filter(e => e.day >= FIRST).length, cards = deck().size;
    return `<div class="home"><header class="hero"><div class="wrap top"><span>${NAME} #${no(day)}</span><span>${run ? `${days(run)} in a row` : date(day, { weekday: 'long', month: 'long', day: 'numeric' })}</span></div>
      ${sun(lit, view === 'home' ? '' : 'rise')}<div class="talk"><div class="wrap">${talk}</div></div></header>
      <nav class="wrap doors"><button data-do="library"><b>Library</b><span>${cards ? `${cards === 1 ? '1 card' : `${cards} cards`} and ${LESSONS.length}` : LESSONS.length} lessons</span></button><button data-do="history"><b>History</b><span>${played ? played === 1 ? '1 puzzle played' : `${played} puzzles played` : 'Starts today'}</span></button></nav></div>`;
  },

  library() {
    const cards = deck(), learned = LESSONS.filter((_, i) => best(i) >= 0).length, up = nextId();
    const tips = [...S.log.map(e => e.id === undefined ? shelf[e.day]?.steer.tip : LESSONS[e.id].steer.tip).reverse(), ...LESSONS.filter((_, i) => best(i) >= 0).map(x => x.steer.tip)];
    const habits = [...new Set(tips.filter(Boolean))];
    return `${bar('Library')}<div class="lib">${cards.size ? `<section><div class="wrap"><h2>Pattern cards</h2><p class="soft">Fill the five lines of each sun: one for every day at 90 or more, and one for every puzzle you still remember later.</p><div class="deck">${[...cards].map(([topic, x]) => `<button data-do="card" data-t="${esc(topic)}">${mini(topic)}<b>${esc(topic)}</b><span>${esc(x.card.say)}</span></button>`).join('')}</div></div></section>` : ''}
    <section><div class="wrap"><h2>Lessons</h2><p class="soft">${learned} of ${LESSONS.length} lessons done. Play these as often as you like. They don’t change your daily score.</p>
      ${UNITS.map((u, i) => `<div class="unit"><h3>${u}</h3><ol>${LESSONS.map((x, j) => {
        if (x.unit !== i) return '';
        const b = best(j);
        return `<li><button data-do="practice" data-v="${j}">${bars(b)}<span class="name ${b < 0 ? 'new' : ''}">${x.title}</span><span class="soft">${j === up ? (b >= 0 ? `Try again, best ${b}` : 'Next for you') : b >= 0 ? `Best ${b}` : x.system ? 'System design' : ''}</span></button></li>`;
      }).join('')}</ol></div>`).join('')}</div></section>
    <section><div class="wrap"><h2>Working with your agent</h2><p class="soft">${habits.length ? 'One habit from each puzzle you finish.' : 'Each puzzle you finish adds one habit here.'}</p>
      ${habits.length ? `<ul class="tips">${habits.slice(0, 6).map(t => `<li>${esc(t)}</li>`).join('')}</ul>` : ''}</div></section>
    ${keepIt()}${whereSaved()}</div>`;
  },

  history() {
    const all = S.log.filter(e => e.day >= FIRST), mean = all.length ? Math.round(all.reduce((t, e) => t + e.score, 0) / all.length) : 0;
    const now = new Date(today() * 864e5); month ??= now.getUTCFullYear() * 12 + now.getUTCMonth();
    const y = Math.floor(month / 12), m = month % 12, from = Date.UTC(y, m, 1) / 864e5, len = new Date(Date.UTC(y, m + 1, 0)).getUTCDate(), pad = new Date(from * 864e5).getUTCDay();
    const steps = [[100, 100, '100'], [80, 99, '80s and 90s'], [60, 79, '60s and 70s'], [40, 59, '40s and 50s'], [0, 39, 'Under 40']].map(([lo, hi, name]) => [name, all.filter(e => e.score >= lo && e.score <= hi).length]);
    const most = Math.max(1, ...steps.map(s => s[1])), learned = all.filter(e => shelf[e.day]?.takeaway).slice(-5).reverse();
    return `${bar('History')}<div class="wrap page"><h1 tabindex="-1" class="ask">${all.length ? `${all.length === 1 ? 'One puzzle' : `${all.length} puzzles`} played` : 'Nothing here yet'}</h1>
      <dl class="stats"><div><dd>${mean}</dd><dt>Average</dt></div><div><dd>${streak()}</dd><dt>Streak</dt></div><div><dd>${S.log.length ? engine.bestStreak(allDays()) : 0}</dd><dt>Best streak</dt></div></dl>
      <div class="cal"><div class="turn"><button data-do="month" data-v="-1" ${from <= FIRST ? 'disabled' : ''}>Earlier</button><b>${date(from, { month: 'long', year: 'numeric' })}</b><button data-do="month" data-v="1" ${from + len > today() ? 'disabled' : ''}>Later</button></div>
        <div class="grid">${['S', 'M', 'T', 'W', 'T', 'F', 'S'].map(d => `<span class="soft" aria-hidden="true">${d}</span>`).join('')}${'<span></span>'.repeat(pad)}${Array.from({ length: len }, (_, i) => cell(from + i, i + 1)).join('')}</div></div>
      ${learned.length ? `<div><h2>What you’ve learned</h2><ul class="learned">${learned.map(e => `<li><button data-do="result" data-v="${e.day}"><b>${esc(shelf[e.day].takeaway.say)}</b><span class="soft">${esc(shelf[e.day].title)}, ${date(e.day, { month: 'short', day: 'numeric' })}</span></button></li>`).join('')}</ul></div>` : ''}
      <h2>Your scores</h2><div class="spread">${steps.map(([name, n]) => `<div><span>${name}</span><i style="--w:${n / most}"></i><b>${n}</b></div>`).join('')}</div>
      <p class="soft">Tap a day to see its lesson, your result and the answers. Each puzzle can be played once, on its own day.</p></div>${keepIt()}${whereSaved()}`;
  },

  lesson() {
    const p = content(cur), f = p.viz[frame], n = f.g || f.c.length;
    return `${bar(esc(p.topic))}<div class="wrap page"><h1 tabindex="-1">${esc(p.title)}</h1><p>${esc(p.idea[0])}</p>
      <div class="pic"><div class="cells ${f.tree ? 'tree' : ''}" style="--n:${n};--w:${n > 4 ? 62 : f.g ? 58 : 96}px">${f.c.map((x, i) => `<div class="cell ${f.m[i] === '#' ? 'x' : f.m[i]}"><b>${esc(x)}</b>${p.viz.some(v => v.p) ? `<small>${esc(f.p?.[i] ?? '')}</small>` : ''}</div>`).join('')}</div>
      <p>${esc(f.t)}</p><div class="turn"><button data-do="frame" data-v="-1" ${frame ? '' : 'disabled'}>Back</button><span class="soft">${frame + 1} of ${p.viz.length}</span><button data-do="frame" data-v="1" ${frame < p.viz.length - 1 ? '' : 'disabled'}>Next</button></div></div>
      <p>${esc(p.idea[1])}</p><p><b>${p.kind === 'review' ? 'Look for it when' : 'Reach for it when'}</b> ${esc(p.cue)}.</p>${deeper(p)}</div>${again ? dock('Back to your result', 'back') : dock(started(cur) ? 'Back to the puzzle' : 'Start the puzzle', 'play')}`;
  },

  card() {
    const p = deck().get(card), x = p.card;
    return `${bar('Pattern card')}<div class="wrap page"><div class="card">${sun(filled(p.topic), 'rise')}<h1 tabindex="-1">${esc(p.topic)}</h1><p>${esc(x.say)}</p><p><b>${filled(p.topic) === 5 ? 'Full sun. You own this one.' : `${filled(p.topic)} of 5 lines filled.`}</b></p></div>
      <div><h2>Reach for it when</h2><ul class="cues">${x.when.map(t => `<li>${esc(t)}</li>`).join('')}</ul></div>
      <div><h2>Its shape</h2>${plain(x.code)}</div>
      <dl class="cost"><div><dt>Time</dt><dd>${esc(x.time)}</dd></div><div><dt>Space</dt><dd>${esc(x.space)}</dd></div><div><dt>Watch out for</dt><dd>${esc(x.trap)}</dd></div></dl>
      ${toAgent(p)}${deeper(p)}</div>`;
  },

  account() {
    const me = account.user(), n = S.log.length;
    const note = trouble ? `<div class="note" role="alert"><p>${trouble}</p></div>` : '';
    if (me) return `${bar('Your account')}<div class="wrap page"><h1 tabindex="-1">You’re logged in</h1>
      <p>${[me.from && `With ${esc(me.from)}`, me.name && `as <b>${esc(me.name)}</b>`].filter(Boolean).join(' ')}</p>${note}
      <p>${saving === 'busy' ? 'Saving your progress.' : saving === 'failed' ? 'Your latest progress isn’t in your account yet. It will be when you’re back online.' : `${n ? `${n === 1 ? 'Your puzzle is' : `All ${n} of your puzzles are`} saved` : 'Your puzzles will be saved here'}. Log in on any phone or computer to pick up where you left off.`}</p>
      <button class="btn" data-do="home">${entry(today()) ? 'Done' : 'Play today’s puzzle'}</button>
      <button class="btn line" data-do="logout">Log out</button>
      <details><summary>Delete your account</summary><p>This deletes your account and everything saved in it, for good. What’s in this browser stays here.</p><button class="btn line" data-do="remove">Delete my account</button></details>
      <p class="soft"><a href="privacy.html">Privacy</a></p></div>`;
    return `${bar('Log in')}<div class="wrap page"><h1 tabindex="-1">Keep your progress</h1>
      <p>Log in to see your history, streak and pattern cards on any phone or computer. ${n ? 'What you’ve done in this browser comes with you.' : ''}</p>${note}
      ${doors === 'loading' ? '<p class="soft">One moment.</p>' : doors ? `<div class="logins">${doors.map(([id, name]) => `<button class="btn door ${id}" data-do="login" data-p="${id}">${LOGOS[id]}Continue with ${name}</button>`).join('')}</div>` : '<p>Logging in needs a connection.</p><button class="btn" data-do="account">Try again</button>'}
      <p class="soft">You never need an account to play. <a href="privacy.html">Privacy</a></p></div>`;
  },

  play() { const p = content(cur); return KINDS[p.kind].rounds[cur.stage](cur, p).replace('<div class="wrap page">', page => page + hint(cur, p)); },

  result() {
    const c = cur, p = content(c), total = final(c, p), run = streak(), now = c.day === today(), bug = shippedBug(c, p);
    const title = c.practice ? 'Practice result' : c.day < FIRST ? 'Before puzzle 1' : `${NAME} #${no(c.day)}`;
    return `${bar(title)}<div class="total ${bug ? 'bug' : ''}"><div class="wrap">${sun(litFor(total), 'rise')}<div class="big" data-count="${total}">${total}</div><h1 tabindex="-1">${verdictFor(total, bug)}</h1>
      <p>${esc(p.title)}${c.practice ? '. Practice doesn’t change your streak.' : now && run > 1 ? `, and ${days(run)} in a row` : ''}</p></div></div>
      <div class="wrap page">${takeaway(p)}<div class="share"><p>${esc(shareText())}</p><div class="go">${navigator.share ? '<button class="btn" data-do="send">Share</button>' : ''}<button class="btn ${navigator.share ? 'line' : ''}" data-do="copy">Copy</button></div></div>
      <div class="note"><h2>How it went</h2><ul class="rounds">${went(c, p).map(([name, ok, words]) => `<li class="${ok ? 'ok' : 'bad'}"><i aria-hidden="true">${ok ? '✓' : '×'}</i><b>${name}</b><span>${words}</span></li>`).join('')}</ul></div>
      ${!c.practice && now ? recallBox() : ''}
      ${toAgent(p)}
      ${!c.practice && deck().has(p.topic) ? `<div class="deck"><button data-do="card" data-t="${esc(p.topic)}">${mini(p.topic)}<b>${esc(p.topic)}</b><span>${filled(p.topic) === 5 ? 'Full sun. You own this one.' : `${filled(p.topic)} of 5 lines filled. ${total >= 90 ? 'Today added one.' : 'Score 90 or more to fill the next.'}`}</span></button></div>` : ''}
      <details class="note"><summary>See the answers</summary>${answers(p)}</details>
      ${!c.practice && now ? `<p class="soft">Puzzle ${no(c.day) + 1} arrives in ${until()}${shelf[c.day + 1] ? `: <b>${esc(shelf[c.day + 1].title)}</b>. ${esc(shelf[c.day + 1].hook)}` : '.'}</p>` : ''}
      <button class="btn line" data-do="${held ?? 'home'}">Done</button></div>`;
  },
};

// Accounts are optional, so the main page never mentions them. This sits under the library and the history.
let doors = null;   // The logins people can choose from: a list, 'loading', or null when they didn't load.
let trouble = '';   // What went wrong with an account, in words.
let saving = '';    // 'busy', 'failed', or '' when everything is in the account.
let synced = 0, stale = false; // When it last saved, and whether something changed since.
const keepIt = () => !account.ready || account.user() || S.owner ? '' : `<section><div class="wrap"><h2>Keep your progress</h2><p class="soft">Your history and pattern cards are saved in this browser. Log in to see them on your other devices too.</p><button class="btn line login" data-do="account">Log in</button></div></section>`;
const whereSaved = () => {
  const me = account.user();
  return `<div class="wrap foot soft">${me ? `Saved to your account. <button class="more" data-do="account">${esc(me.name) || 'Account'}</button>` : S.owner && account.ready ? 'You’ve been logged out. <button class="more" data-do="account">Log in again</button>' : 'Your scores are saved in this browser only.'}</div>`;
};
const LOGOS = {
  google: '<svg viewBox="0 0 48 48" aria-hidden="true"><path fill="#EA4335" d="M24 9.5c3.54 0 6.71 1.22 9.21 3.6l6.85-6.85C35.9 2.38 30.47 0 24 0 14.62 0 6.51 5.38 2.56 13.22l7.98 6.19C12.43 13.72 17.74 9.5 24 9.5z"/><path fill="#4285F4" d="M46.98 24.55c0-1.57-.15-3.09-.38-4.55H24v9.02h12.94c-.58 2.96-2.26 5.48-4.78 7.18l7.73 6c4.51-4.18 7.09-10.36 7.09-17.65z"/><path fill="#FBBC05" d="M10.53 28.59c-.48-1.45-.76-2.99-.76-4.59s.27-3.14.76-4.59l-7.98-6.19C.92 16.46 0 20.12 0 24c0 3.88.92 7.54 2.56 10.78l7.97-6.19z"/><path fill="#34A853" d="M24 48c6.48 0 11.93-2.13 15.89-5.81l-7.73-6c-2.15 1.45-4.92 2.3-8.16 2.3-6.26 0-11.57-4.22-13.47-9.91l-7.98 6.19C6.51 42.62 14.62 48 24 48z"/></svg>',
  github: '<svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8z"/></svg>',
  apple: '<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12.152 6.896c-.948 0-2.415-1.078-3.96-1.04-2.04.027-3.91 1.183-4.961 3.014-2.117 3.675-.546 9.103 1.519 12.09 1.013 1.454 2.208 3.09 3.792 3.039 1.52-.065 2.09-.987 3.935-.987 1.831 0 2.35.987 3.96.948 1.637-.026 2.676-1.48 3.676-2.948 1.156-1.688 1.636-3.325 1.662-3.415-.039-.013-3.182-1.221-3.22-4.857-.026-3.04 2.48-4.494 2.597-4.559-1.429-2.09-3.623-2.324-4.39-2.376-2-.156-3.675 1.09-4.61 1.09zM15.53 3.83c.843-1.012 1.4-2.427 1.245-3.83-1.207.052-2.662.805-3.532 1.818-.78.896-1.454 2.338-1.273 3.714 1.338.104 2.715-.688 3.559-1.701"/></svg>',
};
const refresh = () => { if (['home', 'library', 'history', 'account'].includes(view)) show(view, 0); };

/** Saves to the account and gets what other devices have saved. Does nothing without a login. */
async function sync() {
  if (!account.user()) return;
  if (saving === 'busy') { stale = true; return; }
  saving = 'busy'; synced = Date.now(); stale = false;
  try {
    const changed = await account.sync(S, save);
    saving = '';
    if (changed || view === 'account') refresh();
  } catch { saving = 'failed'; if (view === 'account' || !account.user()) refresh(); }
  // The results came from the account, but the history also needs the puzzles they belong to.
  const missing = S.log.filter(e => e.id === undefined && !shelf[e.day]);
  for (const e of missing) await load(e.day);
  if (missing.length) refresh();
  if (stale) sync();
}

// One short hint per round, only on the first daily puzzle someone ever plays.
const newHere = () => !S.log.length;
const HINTS = {
  case: [p => `Compare the numbers from row to row. ${p.cost.o.some(o => o.startsWith('O(')) ? 'O(\u00a0) is short for how the work grows with the data: with O(n), twice the data means twice the work.' : 'How they grow tells you what the code is doing.'}`,
    () => 'Do this step yourself, the way the better code would. Tap to choose, and tap again to undo.',
    () => 'This is the message your agent gets. Right choices stay, so you only fix the ones that were wrong.',
    () => `Read it like a teammate’s code. ${NAME} means “looks good to me”: ship it. “Not yet” means you think there’s a bug.`],
  build: [() => `Put the lines in order. After you check, ${MARK[2]} is the right line in the right place, ${MARK[1]} belongs in another slot, and ${MARK[0]} is a trap.`,
    p => p.cost.o.some(o => o.startsWith('O(')) ? 'O(\u00a0) is short for how time or memory grows with the data: O(1) stays the same, and O(n) doubles when the data doubles.' : 'Think about how it grows when the data doubles.',
    () => 'Agents write code that looks right. Your job is to know when it isn’t.'],
  review: [() => 'Read the code the way you’d read a teammate’s, and tap the line that worries you.',
    () => 'Think about what happens to that line when there’s a lot more data.',
    () => 'This is the message your agent gets. Right choices stay, so you only fix the ones that were wrong.',
    () => `${NAME} means “looks good to me”: ship it. “Not yet” means you think there’s a bug.`],
};
const hint = (c, p) => c.practice || !newHere() || over(c, p) || c.verdict != null ? '' : `<p class="hint"><b>First time?</b> ${HINTS[p.kind][c.stage](p)}</p>`;

const toAgent = p => `<div class="note tip"><h2>Take this to your agent</h2><p>${esc(p.steer.tip)}</p>
        <details><summary>Get a prompt for your own code</summary><p class="prompt">${esc(promptFor(p))}</p></details>
        <div class="go"><button class="btn" data-do="${navigator.share ? 'hand' : 'prompt'}">${navigator.share ? 'Send to your agent' : 'Copy the prompt'}</button>${navigator.share ? '<button class="btn line" data-do="prompt">Copy</button>' : ''}</div>
        <p class="links">Or open it in ${AGENTS.map(([name, url]) => `<a href="${url}${encodeURIComponent(promptFor(p))}" target="_blank" rel="noopener">${name}</a>`).join(' or ')}</p></div>`;

/** How each round went, in words: its name, whether it was solved, and how. */
function went(c, p) {
  const s = solved(c, p), { names, tries } = KINDS[p.kind], last = s.length - 1;
  return s.map((x, i) => {
    if (p.kind !== 'build' && i === last) return [names[i], x > 0, x === 1 ? (p.fix.ok ? 'Shipped good code' : 'Caught the bug') : x === 2 ? 'Blocked it, didn’t find the bug' : p.fix.ok ? 'Blocked good code' : 'Shipped a bug'];
    return [names[i], x > 0, x ? x === 1 ? 'First try' : `Try ${x} of ${tries[i]}` : 'Missed'];
  });
}

/** Something to paste into any coding agent, so the lesson lands in people's own code. */
const AGENTS = [['Claude', 'https://claude.ai/new?q='], ['ChatGPT', 'https://chatgpt.com/?q=']];
const promptFor = p => `I just practiced this pattern: ${p.topic}. ${(p.card ?? deck().get(p.topic)?.card)?.say ?? p.idea[0]} I reach for it when ${p.cue}.

Help me use it in my own code:
1. Look for up to three places where it would help. If you can’t see my code, ask me to paste some.
2. For each one, show me the lines, how time and memory grow today, and how they would grow after the change.
3. Tell me which one matters most with realistic data. If none do, say so.
4. Before you change anything, ask me one question to check that I understand why it works.
5. Then make the change, and prove it: compare it with the old version on small random inputs, and time it at two sizes.

A habit I’m building: ${p.steer.tip}`;

function cell(day, label) {
  const e = entry(day), d = date(day, { month: 'long', day: 'numeric' }), cls = day === today() ? 'now' : '';
  if (!e) return `<span class="day ${cls} ${day > today() ? 'later' : ''}" aria-label="${d}, ${day > today() ? 'not here yet' : 'not played'}"><small>${label}</small></span>`;
  const known = e.id !== undefined || shelf[day];
  return `<button class="day s${Math.min(4, Math.floor(e.score / 20))} ${cls}" data-do="result" data-v="${day}" ${known ? '' : 'disabled'} aria-label="${d}, scored ${e.score}"><small>${label}</small><b>${e.score}</b></button>`;
}

const plain = (lines, hot = -1, cls = '') => `<div class="code small">${lines.map((x, i) => `<pre class="${i === hot ? cls : ''}">${esc(x) || ' '}</pre>`).join('')}</div>`;
const built = p => p.code.map(([d, x]) => '  '.repeat(d) + (typeof x === 'number' ? p.tiles[x] : x));

function answers(p) {
  const review = p.kind !== 'build';
  return `${p.hands ? `<p>${esc(p.hands.why)}</p>` : review ? `${plain(p.pr.code, p.pr.a, 'hot')}<p>${esc(p.pr.why)}</p>` : plain(built(p))}
    <h3>${esc(p.cost.q)}</h3><p><b>${esc(p.cost.o[p.cost.a])}.</b> ${esc(p.cost.why)}</p>
    ${review ? `<h3>What to tell your agent</h3><p>${p.steer.parts.map(x => esc(x.o[x.a])).join(' ')}</p><h3>${p.kind === 'case' ? 'What your agent wrote' : 'The second version'}</h3>${plain(p.fix.code)}<p><b>${p.fix.ok ? 'Merge it.' : 'Don’t merge it yet.'}</b> ${esc(p.fix.why)}</p>`
      : `<h3>${esc(p.steer.q)}</h3><p>${p.steer.code ? `<code>${esc(p.steer.code[p.steer.a].trim())}</code>` : esc(p.steer.o[p.steer.a])}</p><p>${esc(p.steer.why)}</p>`}`;
}

// Review, round 1: tap the line that will hurt.
function find(c, p) {
  const { pr } = p, done = over(c, p), won = c.find.includes(pr.a), left = 4 - c.find.length;
  return `${bar('Find it', c, p)}<div class="wrap page"><div class="msg"><h3>Your agent opened a pull request</h3><h2>${esc(pr.name)}</h2><p>${esc(pr.say)}</p></div>
    <h1 tabindex="-1" class="ask">${esc(pr.q)}</h1>
    <div class="diff" role="group" aria-label="The code">${pr.code.map((x, i) => {
      const heat = c.find.includes(i) ? engine.near(i, pr.a) : done && i === pr.a ? 3 : -1;
      return x ? `<button data-do="line" data-v="${i}" class="${heat >= 0 ? `h${heat}` : ''}" ${done || heat >= 0 ? 'disabled' : ''}><i>${i + 1}</i><code style="--in:${x.search(/\S/)}">${esc(x.trim())}</code>${heat === 1 ? '<small>Close</small>' : heat === 0 ? '<small>Cold</small>' : ''}</button>` : '<div class="gap"></div>';
    }).join('')}</div>
    ${done ? `<div class="note"><h2>${won ? ['Spotted it at first glance', 'Got it on the second look', 'Third time’s the charm', 'Found it just in time'][c.find.length - 1] : 'It slipped past you'}</h2><p>${esc(pr.why)}</p></div>`
      : `<p class="soft">${c.find.length ? `${left === 1 ? 'Last try' : `${left} tries left`}. “Close” means within two lines.` : 'Tap a line. You have four tries.'}</p>`}
    </div>${done ? dock('Next: what does it cost?', 'stage') : ''}`;
}

// Case, round 1 starts from what people see, not from the code.
const signs = x => `<div class="msg"><h3>Your app, this morning</h3><p>${esc(x.say)}</p></div><div class="signs">${x.bars.map(([n, t, v]) => `<div><span>${n}</span><i style="--w:${v / x.bars.at(-1)[2]}"></i><b>${t}</b></div>`).join('')}</div>`;

/** The payoff: the same chart as in round 1, after the fix. */
const recovery = p => `<div class="note"><h2>${p.fix.ok ? 'Your app, an hour later' : 'Your app, with that fixed'}</h2><div class="signs well">${p.symptom.bars.map(([n, t, v], i) => `<div><span>${n}</span><i style="--w:${v / p.symptom.bars.at(-1)[2]}"></i><b>${p.symptom.after[i]}</b><s>${t}</s></div>`).join('')}</div></div>`;

// Case, round 2: do one step of the algorithm by hand.
function hands(c, p) {
  const h = p.hands, done = over(c, p), won = solved(c, p)[1] > 0, last = c.hands.at(-1), left = 3 - c.hands.length;
  return `${bar('Work it out', c, p)}<div class="wrap page"><h1 tabindex="-1" class="ask">${esc(h.q)}</h1><p>${esc(h.say)}</p>
    <div class="try">${h.row ? `<p class="soft">${esc(h.row)}</p>` : ''}<div class="line-up ${h.c.length > 6 ? 'many' : ''}" style="--n:${h.c.some(x => String(x).length > 6) ? 3 : h.c.length}">${h.c.map((x, i) => {
      if (i === h.open) return `<div class="song new"><b>${esc(x)}</b><small>${esc(h.names?.[i] ?? 'Next')}</small></div>`;
      const mine = h.a.includes(i), on = c.held.includes(i), look = done ? (mine === !h.drop ? 'stay' : 'gone') : on ? 'on' : '';
      return `<button class="song ${look} ${h.drop ? 'cut' : ''}" data-do="hold" data-v="${i}" aria-label="${esc(x)}, ${h.names?.[i] ? esc(h.names[i]) : `number ${i + 1}`}${done ? `, ${mine ? h.on : h.off}` : on ? `, ${h.on}` : ''}" aria-pressed="${on}" ${done ? 'disabled' : ''}><b>${esc(x)}</b><small>${done ? (mine ? h.on : h.off) : on ? h.on : h.row ? esc(h.names?.[i] ?? '') || '&nbsp;' : i + 1}</small></button>`;
    }).join('')}</div></div>
    ${done ? `<div class="note"><h2>${won ? ['That’s the whole trick', 'Now you see it', 'Got there'][c.hands.length - 1] : 'Here’s how it goes'}</h2><p>${esc(h.why)}</p></div>${raceBox(p.race, false)}`
      : last ? `<p class="soft">${last.every(x => h.a.includes(x)) ? 'Right so far, but there’s more.' : h.a.every(x => last.includes(x)) ? 'You have them all, and some you don’t need.' : 'Not quite.'} ${left === 1 ? 'Last try.' : 'Two tries left.'}</p>${h.hint ? `<div class="note"><h2>Hint</h2><p>${esc(h.hint[c.hands.length - 1])}</p></div>` : ''}` : '<p class="soft">You have three tries, with a hint after each miss.</p>'}
    ${done ? '' : '<button class="more" data-do="review">Not sure? See the lesson</button>'}
    </div>${done ? dock('Next: brief your agent', 'stage') : dock('Check it', 'try', !c.held.length || !!last && same(last, c.held) && last.length === c.held.length)}`;
}

// Review, round 3: put together the comment that gets it fixed.
const PARTS = { review: ['Say what’s wrong', 'Say what to change', 'Ask for proof'], case: ['Give it the idea', 'Set the budget', 'Ask for proof'] };
function comment(c, p) {
  const { parts, why } = p.steer, done = over(c, p), last = c.sends.at(-1), left = 3 - c.sends.length;
  if (done) return `${bar(KINDS[p.kind].names[2], c, p)}<div class="wrap page"><h1 tabindex="-1" class="ask">${[p.kind === 'case' ? 'A brief it can’t misread' : 'A perfect review comment', 'Second draft, much clearer', 'Third draft, but it lands'][c.sends.length - 1]}</h1>
    <div class="msg mine"><h3>You</h3>${parts.map(x => `<p>${esc(x.o[x.a])}</p>`).join('')}</div>
    <div class="tries">${c.sends.map(s => squares(s.map((x, i) => x === parts[i].a ? 2 : 0))).join('')}</div>
    <div class="note"><h2>Why it works</h2><p>${esc(why)}</p></div></div>${dock('Next: read the reply', 'stage')}`;
  return `${bar(KINDS[p.kind].names[2], c, p)}<div class="wrap page"><h1 tabindex="-1" class="ask">${p.kind === 'case' ? 'Brief your agent' : 'Write the comment that gets it fixed'}</h1>
    <p class="soft">${last ? `${last.filter((x, i) => x === parts[i].a).length} of 3 right. ${left === 1 ? 'Last try.' : 'Two tries left.'}` : 'Pick one from each. You have three tries.'}</p>
    ${parts.map((x, i) => { const hit = c.sends.some(s => s[i] === x.a); return `<fieldset class="part"><legend>${PARTS[p.kind][i]}</legend>${x.o.map((o, j) => {
      const out = !hit && c.sends.some(s => s[i] === j) || hit && j !== x.a;
      return `<button class="opt ${hit && j === x.a ? 'yes' : out ? 'no' : c.pick[i] === j ? 'on' : ''}" data-do="pick" data-v="${i * 3 + j}" aria-pressed="${c.pick[i] === j}" ${hit || out ? 'disabled' : ''}><span>${esc(o)}</span>${hit && j === x.a ? '✓' : out && !hit ? '×' : ''}</button>`;
    }).join('')}</fieldset>`; }).join('')}</div>${dock('Send to your agent', 'post', c.pick.some(x => x === null))}`;
}

// The last round: one tap decides. If there was a bug, the next job is to find it.
const stampFor = (c, p) => p.fix.ok ? c.verdict ? NAME : 'Too careful' : c.verdict ? 'Bug shipped' : 'Bug caught';
function verdict(c, p) {
  const { fix } = p, done = over(c, p), asked = c.verdict !== null, won = c.verdict === fix.ok, found = c.hunt?.includes(fix.a);
  const head = won ? (fix.ok ? 'Good call. Ship it' : found || !c.hunt?.length ? 'You caught it' : 'You blocked it, but the bug hid from you')
    : fix.ok ? 'This one was ready to ship' : found ? 'You found it, but it had already shipped' : 'You shipped a bug';
  const code = asked && !done ? `<div class="diff" role="group" aria-label="The code">${fix.code.map((x, i) => { const cold = c.hunt.includes(i); return `<button data-do="hunt" data-v="${i}" class="${cold ? 'h0' : ''}" ${cold ? 'disabled' : ''}><i>${i + 1}</i><code style="--in:${x.search(/\S/)}">${esc(x.trim())}</code>${cold ? '<small>Fine</small>' : ''}</button>`; }).join('')}</div>`
    : `<div class="stamped ${done ? 'done' : ''}">${done && fix.now ? patched(fix) : plain(fix.code)}${done ? `<b class="stamp ${won ? 'ok' : 'nope'}">${stampFor(c, p)}</b>` : ''}</div>`;
  const alarm = `<div class="alarm ${won ? 'ok' : ''}" aria-live="polite"><b>${won ? 'Good call' : 'Not so fast'}</b><h2 tabindex="-1">There’s one sneaky bug in here</h2><p>${won ? 'You were right to block it.' : 'It just went to production.'} ${c.hunt?.length ? 'That line is fine. One try left.' : 'Tap the line it’s on. You have two tries.'}</p></div>`;
  return `${bar('Merge it?', c, p)}<div class="wrap page">${asked && !done ? alarm : `<div class="msg"><h3>Your agent replied</h3><p>${esc(fix.say)}</p></div>`}
    ${code}
    ${done ? `<div class="note outcome ${won ? 'ok' : 'bad'}" aria-live="polite"><h2 tabindex="-1">${won ? '✓' : '×'} ${head}</h2><p>${esc(fix.why)}</p></div>${p.symptom ? recovery(p) : ''}`
      : asked ? '' : '<h1 tabindex="-1" class="ask">Is it ready to merge?</h1><p class="soft">You get one shot. Agents can fix one thing and break another.</p>'}
    </div>${done ? dock('See your score', 'stage') : asked ? '' : `<div class="dock"><div class="wrap two"><button class="btn line" data-do="judge" data-v="0">Not yet</button><button class="btn go-green" data-do="judge" data-v="1">👍 ${NAME}</button></div></div>`}`;
}
/** The agent's code with the bug crossed out and the corrected line under it. */
const patched = fix => `<div class="code small">${fix.code.map((x, i) => `<pre class="${i === fix.a ? 'minus' : ''}">${esc(x)}</pre>${i === fix.a ? `<pre class="plus">${esc(fix.now)}</pre>` : ''}`).join('')}</div>`;

function build(c, l) {
  const done = over(c, l), won = buildTry(c) > 0, ms = marks(c), left = 5 - c.tries.length;
  const locked = ANSWER.map(i => c.tries.some(t => t[i] === i));
  const note = {};
  c.tries.forEach((t, r) => t.forEach((x, i) => {
    if (ms[r][i] === 0) note[x] = { out: true };
    if (ms[r][i] === 1) (note[x] ??= { not: new Set() }).not?.add(i + 1);
  }));
  const slot = (i, d) => {
    const x = done ? i : c.slots[i], hit = locked[i];
    if (done || hit) return `<div class="slot ${hit ? 'hit' : 'told'}" data-slot="${i}" style="--d:${d}"><i>${hit ? '✓' : i + 1}</i>${esc(l.tiles[i])}</div>`;
    return `<button style="--d:${d}" class="slot ${x === null ? '' : 'full'} ${i === c.next ? 'next' : ''}" data-slot="${i}" ${x === null ? '' : `data-tile="${x}"`} data-do="slot" data-v="${i}" aria-label="Slot ${i + 1}, ${x === null ? 'empty' : esc(l.tiles[x])}"><i>${i + 1}</i>${x === null ? '' : esc(l.tiles[x])}</button>`;
  };
  const code = l.code.map(([d, x]) => typeof x === 'number' ? slot(x, d) : `<pre style="--d:${d}">${esc(x)}</pre>`).join('');
  const bank = c.bank.filter(x => !c.slots.includes(x) && !locked[x]);
  const free = c.slots.every((x, i) => x !== null || locked[i]);
  return `${bar('Build it', c, l)}<div class="wrap page"><p tabindex="-1">${esc(l.task)}</p>
    <div class="code">${code}</div>
    ${c.tries.length ? `<div class="tries">${ms.map(m => squares(m)).join('')}</div>` : '<p class="soft">Tap lines to fill the five slots. Three of the eight are traps.</p>'}
    ${done ? `<div class="note"><h2>${won ? (c.tries.length === 1 ? 'First try' : `Solved in ${c.tries.length} tries`) : 'Out of tries. Here’s how it goes'}</h2><p>Why the traps fail:</p><dl>${l.no.map((w, i) => `<div><dt>${esc(l.tiles[5 + i])}</dt><dd>${esc(w)}</dd></div>`).join('')}</dl></div>`
      : `<div class="bank">${bank.map(x => { const n = note[x]; return `<button class="tile ${n?.out ? 'out' : n ? 'moved' : ''}" data-do="tile" data-v="${x}" data-tile="${x}">${esc(l.tiles[x])}${n?.out ? '<small>Trap</small>' : n ? `<small>Not slot ${[...n.not].sort().join(' or ')}</small>` : ''}</button>`; }).join('')}</div>`}
    </div>${done ? dock('Next: what does it cost?', 'stage') : dock(`Check it. ${left === 1 ? 'Last try' : `${left} tries left`}`, 'check', !free)}`;
}

function cost(c, p) {
  const q = p.cost, done = over(c, p), last = c.cost.at(-1), review = p.kind === 'review';
  return `${bar(p.kind === 'case' ? 'Read the signs' : 'Price it', c, p)}<div class="wrap page">${p.kind === 'case' ? signs(p.symptom) : review ? plain(p.pr.code, p.pr.a, 'hot') : plain(built(p))}
    <h1 tabindex="-1" class="ask">${esc(q.q)}</h1>
    <div class="opts scale">${q.o.map((o, i) => option('cost', i, esc(o), c.cost, q.a, done, q.pick ? '×' : i < q.a ? 'More than this' : 'Less than this')).join('')}</div>
    ${done ? `<div class="note"><h2>${last === q.a ? 'That’s it' : `It’s ${esc(q.o[q.a])}`}</h2><p>${esc(q.why)}</p></div>${p.kind === 'case' ? '' : raceBox(p.race, review)}` : `<p class="soft">${c.cost.length ? 'One try left.' : 'Two tries.'}</p>`}
    </div>${done ? dock(p.kind === 'case' ? 'Next: work out a better way' : review ? 'Next: tell your agent' : 'Next: check your agent', 'stage') : ''}`;
}

const option = (kind, i, text, picks, a, done, hint) => {
  const wrong = picks.includes(i) && i !== a, yes = done && i === a;
  return `<button class="opt ${yes ? 'yes' : wrong ? 'no' : ''}" data-do="${kind}" data-v="${i}" ${done || wrong ? 'disabled' : ''}><span>${text}</span>${yes ? '✓' : wrong ? hint ?? '×' : ''}</button>`;
};

function raceBox(r, review) {
  return `<div class="note race"><h2>${review ? 'Watch them race' : 'Run it both ways'}</h2><div id="lanes">${lanes(r, r.n.length - 1)}</div><label for="size">Drag to change the size</label><input id="size" type="range" min="0" max="${r.n.length - 1}" value="${r.n.length - 1}"><button class="more" data-do="race">Race again</button></div>`;
}
function lanes(r, i, part = 1) {
  const a = r.a[i], b = r.b[i], top = Math.max(a, b, 1), now = Math.round(top * part);
  return `<p>${num(r.n[i])} ${esc(r.of)}</p>${[['slow', r.slow, a], ['fast', r.fast, b]].map(([k, t, x]) => { const y = Math.min(x, now); return `<div class="lane ${k}"><p><span>${esc(t)}${y === x && part < 1 ? ' ✓' : ''}</span><span>${num(y)} ${esc(r.unit)}</span></p><div><i style="width:${100 * y / top}%"></i></div></div>`; }).join('')}`;
}
/** Both sides work at the same speed, so the one with less to do stops first. */
function runRace() {
  const box = document.getElementById('lanes'), r = content(cur).race, i = Number(document.getElementById('size')?.value ?? 0), t0 = performance.now();
  if (!box || calm()) return;
  const step = t => {
    if (!box.isConnected || Number(document.getElementById('size').value) !== i) return;
    const part = Math.min(1, (t - t0) / 2400);
    box.innerHTML = lanes(r, i, Math.max(0, part));
    if (part < 1) requestAnimationFrame(step); else buzz(12);
  };
  requestAnimationFrame(step);
}

/** Starts the race when it scrolls into view. */
const watchRace = () => { if (!calm()) seen('#lanes', runRace); };
/** Does something once, when an element scrolls into view. */
function seen(sel, then) {
  const el = app.querySelector(sel); if (!el) return;
  const eye = new IntersectionObserver(([e]) => { if (e.isIntersecting) { eye.disconnect(); then(el); } }, { threshold: .7, rootMargin: '0px 0px -80px' });
  eye.observe(el);
}

function steer(c, l) {
  const q = l.steer, done = over(c, l), won = c.steer.includes(q.a);
  const list = q.code ? `<div class="lines">${q.code.map((o, i) => option('steer', i, `<code style="padding-left:${o.search(/\S/)}ch">${esc(o.trim())}</code>`, c.steer, q.a, done)).join('')}</div>`
    : `<div class="opts">${c.opts.map(i => option('steer', i, esc(q.o[i]), c.steer, q.a, done)).join('')}</div>`;
  return `${bar('Check your agent', c, l)}<div class="wrap page"><div class="msg"><h3>Your agent says</h3><p>${esc(q.say)}</p></div>
    <h1 tabindex="-1" class="ask">${esc(q.q)}</h1>${list}
    ${done ? `<div class="note"><h2>${won ? 'Good catch' : 'Here’s the one'}</h2><p>${esc(q.why)}</p></div><div class="note tip"><h2>Habit to keep</h2><p>${esc(q.tip)}</p></div>` : `<p class="soft">${c.steer.length ? 'Not that one. One try left.' : 'Two tries.'}</p>`}
    </div>${done ? dock('See your score', 'stage') : ''}`;
}

// The text people paste to friends. It never gives away an answer.
const VERDICTS = [[100, 'Safe to ship on a Friday'], [80, 'Approved with one nit'], [60, 'Works on my machine'], [40, 'Passed after I re-ran CI'], [0, 'Rolled back before standup']];
const verdictFor = (score, bug) => bug ? 'Shipped it, bug included' : VERDICTS.find(v => score >= v[0])[1];
const bugIn = e => e.id === undefined && e.play && shelf[e.day] ? shippedBug(e.play, shelf[e.day]) : false;
function shareText() {
  const c = cur, p = content(c), s = solved(c, p), total = final(c, p), run = streak(), r = p.race;
  const priced = ['Sent the cloud bill to finance', 'Priced it first try', 'Priced it on the second guess'][s[1]];
  const rows = p.kind !== 'build' ? [
    ...(p.kind === 'case' ? [`🧠 ${c.hands.map(h => solved({ ...c, hands: [h] }, p)[1] ? '🟩' : h.some(x => p.hands.a.includes(x)) ? '🟨' : '⬛').join('')}`] : [`🔍 ${c.find.map(x => HEAT[engine.near(x, p.pr.a)]).join('')}`]),
    `${p.kind === 'case' ? '📈' : '💸'} ${c.cost.map(x => x === p.cost.a ? '🟩' : '⬛').join('')}`,
    `💬 ${c.sends.map(x => x.map((y, i) => y === p.steer.parts[i].a ? '🟩' : '⬛').join('')).join(' ')}`,
    p.fix.ok ? (s[3] ? '🚢 Shipped it' : '🛑 Blocked perfectly good code') : s[3] === 1 ? '🛡️ Caught a sneaky bug' : s[3] ? '🛡️ Blocked a bug I couldn’t find' : c.hunt?.includes(p.fix.a) ? '🐛 Shipped a sneaky bug, then found it' : '🐛 Shipped a sneaky bug', '',
  ] : [...marks(c).map(m => m.map(x => SHARE[x]).join('')), '', `💸 ${priced}`,
    `🤖 ${['Let the agent merge to main', 'Caught the agent red-handed', 'Caught the agent on a second look'][s[2]]}`];
  const name = c.practice || c.day < FIRST ? NAME : `${NAME} #${no(c.day)}`;
  return [`${shippedBug(c, p) ? '🐛' : total >= 60 ? '👍' : '👀'} ${name} ${p.title}`, `${total}/100 “${verdictFor(total, shippedBug(c, p))}”`, '', ...rows,
    p.symptom ? `📉 ${p.symptom.bars.at(-1)[1]} down to ${p.symptom.after.at(-1)}` : `⚡ ${num(r.a.at(-1))} ${r.unit} down to ${num(r.b.at(-1))}`,
    ...(!c.practice && c.day === today() && run > 1 ? [`🔥 ${days(run)} in a row`] : []), ...(LINK ? [LINK] : [])].join('\n');
}

const nextSlot = c => c.slots.findIndex((x, i) => x === null && !c.tries.some(t => t[i] === i));

/** Draws a screen. `turn` is how it arrives: 1 forward, -1 back, 0 stays put. */
function show(v, turn = 1) {
  const rects = {};
  if (!turn && !calm()) app.querySelectorAll('[data-tile]').forEach(e => { rects[e.dataset.tile] = e.getBoundingClientRect(); });
  const html = views[v]();
  view = v; app.innerHTML = html;
  if (turn) {
    scrollTo(0, 0); app.querySelector('[tabindex="-1"]')?.focus({ preventScroll: true });
    if (!calm()) app.querySelectorAll('.page, .dock .btn').forEach(e => e.animate([{ transform: `translateX(${turn * 28}px)`, opacity: 0 }, { transform: 'none', opacity: 1 }], { duration: 260, easing: 'cubic-bezier(.2,.8,.3,1)' }));
    return;
  }
  // Lines glide from where they were to where they are now.
  app.querySelectorAll('[data-tile]').forEach(e => {
    const from = rects[e.dataset.tile]; if (!from) return;
    const to = e.getBoundingClientRect(), x = from.left - to.left, y = from.top - to.top;
    if (x || y) e.animate([{ transform: `translate(${x}px, ${y}px)`, zIndex: 1 }, { transform: 'none', zIndex: 1 }], { duration: 240, easing: 'cubic-bezier(.2,.9,.3,1.15)' });
  });
}
const pop = (sel, how = 'pop') => { if (!calm()) app.querySelectorAll(sel).forEach(e => { e.classList.remove(how); void e.offsetWidth; e.classList.add(how); }); };
/** Redraws a round after an answer, then brings the explanation into view. */
function answered(won, sel) {
  save(); show('play', 0); buzz(won ? [10, 40, 18] : 30); pop(sel, won ? 'pop' : 'shake');
  if (over(cur, content(cur))) { pop('.note', 'arrive'); app.querySelector('.note')?.scrollIntoView({ block: 'nearest', behavior: calm() ? 'auto' : 'smooth' }); }
}

async function countUp() {
  const el = app.querySelector('.big'), to = Number(el?.dataset.count);
  if (!el || calm()) return;
  const t0 = performance.now(), step = t => {
    if (!el.isConnected) return;
    const part = Math.max(0, Math.min(1, (t - t0) / 900));
    el.textContent = Math.round(to * (1 - (1 - part) ** 3));
    if (part < 1) requestAnimationFrame(step); else if (to >= 80 && !el.closest('.bug')) { el.closest('.total').classList.add('glow'); buzz([15, 50, 15, 50, 30]); }
  };
  el.textContent = 0; requestAnimationFrame(step);
}

/** The last round is over: stamp the code, say what happened, and show the app recovering. */
function settled() {
  const won = judged(cur, content(cur)) > 0; answered(won, '.none'); pop('.stamp', 'slam'); if (!won) pop('.stamped', 'shake');
  app.querySelector('.note h2')?.focus({ preventScroll: true }); seen('.well', el => { el.classList.add('better'); buzz([10, 40, 18]); });
}

const acts = {
  /** Close goes back to where people came from: the library for a card or a lesson from it, or else the main page. */
  home() {
    if (view === 'lesson' && again) return acts.back();
    const from = view === 'card' ? cardFrom : cur?.practice && ['lesson', 'play', 'result'].includes(view) ? 'library' : 'home';
    held = null; show(from, -1);
  },
  library() { show('library'); },
  card(_, b) { card = b.dataset.t; cardFrom = view; show('card'); },
  async account() {
    trouble = ''; doors = 'loading'; show('account');
    if (account.user()) return sync();
    try { doors = await account.logins(); } catch { doors = null; }
    if (view === 'account') show('account', 0);
  },
  async login(_, b) { b.disabled = true; try { await account.leave(b.dataset.p); } catch { trouble = 'This browser can’t log in. Private browsing can cause that.'; show('account', 0); } },
  async logout(_, b) {
    b.disabled = true;
    try { await account.sync(S, save); } catch {
      if (!account.user()) await acts.account();
      trouble = account.user() ? 'Your latest progress isn’t saved yet, so you’re still logged in. Check your connection and try again.' : 'Your login had already ended, so your latest progress is only in this browser. Log in again to save it.';
      return show('account', 0);
    }
    await account.logOut(); S = { log: [], daily: null, runs: [] }; save(); say('Logged out.'); show('home', -1);
  },
  async remove(_, b) {
    if (!b.dataset.sure) { b.dataset.sure = 1; b.textContent = 'Tap again to delete it for good'; return; }
    b.disabled = true;
    const apple = account.user()?.from === 'Apple';
    try { await account.remove(); } catch { trouble = 'Your account wasn’t deleted. Check your connection and try again.'; return show('account', 0); }
    delete S.owner; save(); say('Your account is deleted.');
    if (!apple) return show('home', -1);
    // Only the iPhone app can tell Apple by itself.
    await acts.account(); trouble = 'Your account is deleted. One step is left: in your Apple Account settings, open Sign in with Apple and remove LGTM.'; show('account', 0);
  },
  history() { if (view === 'home') month = null; held = null; show('history', view === 'result' ? -1 : 1); },
  month(v) { month += v; show('history', 0); app.querySelector(`[data-do=month][data-v="${v}"]:enabled, [data-do=month]:enabled`)?.focus({ preventScroll: true }); },
  again() { got = 'loading'; show('home', 0); open(); },
  lesson() { begin(); frame = 0; again = false; show('lesson'); },
  review() { frame = 0; again = view === 'result'; show('lesson'); },
  back() { again = false; show('result', -1); },
  daily() { begin(); show('play'); },
  practice(v) { again = false; if (cur?.practice && cur.id === v && !cur.done) { frame = 0; return show('lesson'); } begin(v); frame = 0; show('lesson'); },
  play() { show('play'); },
  result(day) { const e = entry(day); if (!e || !e.play && e.id === undefined) return; held = view === 'history' ? 'history' : null; cur = { ...e.play, day, practice: false, ...(e.id === undefined ? {} : { id: e.id }) }; show('result'); countUp(); },
  frame(v) { frame += v; show('lesson', 0); app.querySelector(`[data-do=frame][data-v="${v}"]:enabled, [data-do=frame]:enabled`)?.focus({ preventScroll: true }); say(content(cur).viz[frame].t); pop('.cell', 'pop'); },
  slot(v) { const c = cur; c.slots[v] = null; c.next = v; save(); show('play', 0); app.querySelector(`[data-do=slot][data-v="${v}"]`)?.focus({ preventScroll: true }); },
  tile(v) {
    const c = cur; if (c.next < 0) return;
    c.slots[c.next] = v; c.next = nextSlot(c); save(); buzz(6); show('play', 0);
    app.querySelector(c.next < 0 ? '[data-do=check]' : '[data-do=tile]')?.focus({ preventScroll: true });
  },
  async check() {
    const c = cur, l = content(c), guess = c.slots.map((x, i) => x ?? i), m = engine.mark(guess, ANSWER), n = k => m.filter(x => x === k).length, fresh = c.slots.map(x => x !== null);
    c.tries.push(guess); c.slots = [null, null, null, null, null]; c.next = nextSlot(c); save();
    if (!calm()) { // Turn the lines over one at a time.
      busy = true;
      for (const i of ANSWER) {
        if (!fresh[i]) continue;
        const e = app.querySelector(`[data-slot="${i}"]`);
        e?.animate([{ transform: 'rotateX(0)' }, { transform: 'rotateX(90deg)' }], { duration: 110 });
        await wait(110);
        e?.classList.add(`r${m[i]}`); if (e) e.querySelector('i').textContent = MARK[m[i]];
        e?.animate([{ transform: 'rotateX(-90deg)' }, { transform: 'rotateX(0)' }], { duration: 150, easing: 'ease-out' });
        buzz(m[i] === 2 ? 12 : 4);
        await wait(130);
      }
      await wait(420); busy = false;
      if (cur !== c || view !== 'play') return;
    }
    show('play', 0);
    say(over(c, l) ? (buildTry(c) ? 'Solved.' : 'Out of tries.') : `${n(2)} right, ${n(1)} in another slot, ${n(0)} not used.`);
    if (over(c, l)) { pop('.slot', 'pop'); pop('.note', 'arrive'); }
    app.querySelector('.tries')?.scrollIntoView({ block: 'nearest', behavior: calm() ? 'auto' : 'smooth' });
  },
  line(v) {
    const p = content(cur), heat = engine.near(v, p.pr.a); cur.find.push(v);
    answered(heat === 2, `[data-do=line][data-v="${v}"]`); say(['Cold.', 'Close.', 'Found it.'][heat]);
  },
  cost(v) {
    const p = content(cur), won = v === p.cost.a; cur.cost.push(v);
    answered(won, `[data-do=cost][data-v="${v}"]`); say(won ? 'Right.' : 'Not that one.');
    if (over(cur, p) && p.kind !== 'case') watchRace();
  },
  hold(v) { const h = cur.held; cur.held = h.includes(v) ? h.filter(x => x !== v) : [...h, v].sort((a, b) => a - b); buzz(6); show('play', 0); app.querySelector(`[data-do=hold][data-v="${v}"]`)?.focus({ preventScroll: true }); },
  try() {
    const p = content(cur); cur.hands.push([...cur.held]); // The tiles stay picked, so that only the wrong ones need a change.
    const won = solved(cur, p)[1] > 0; answered(won, won ? '.song' : '.line-up'); say(won ? 'Right.' : 'Not quite.');
    if (over(cur, p)) watchRace();
  },
  race() { runRace(); },
  steer(v) { const won = v === content(cur).steer.a; cur.steer.push(v); answered(won, `[data-do=steer][data-v="${v}"]`); say(won ? 'Right.' : 'Not that one.'); },
  pick(v) { cur.pick[Math.floor(v / 3)] = v % 3; save(); buzz(6); show('play', 0); app.querySelector(`[data-do=pick][data-v="${v}"]`)?.focus({ preventScroll: true }); },
  post() {
    const c = cur, p = content(c), a = right(p), sent = [...c.pick];
    // Three choices and three tries, and a wrong choice is crossed out, so the third try always lands.
    c.sends.push(sent); c.pick = sent.map((x, i) => x === a[i] ? x : null);
    if (over(c, p)) { save(); buzz([10, 40, 18]); show('play'); say('Sent. That works.'); return; }
    answered(false, '.opt.no'); pop('.opt.yes'); scrollTo({ top: 0, behavior: calm() ? 'auto' : 'smooth' }); say(`${sent.filter((x, i) => x === a[i]).length} of 3 right.`);
  },
  async judge(v) {
    const c = cur, p = content(c); c.verdict = v === 1; save();
    if (hunting(c, p) && c.verdict && !calm()) { // It looks fine for a moment. Then it doesn't.
      busy = true; app.querySelector('.stamped').insertAdjacentHTML('beforeend', `<b class="stamp ok slam">${NAME}</b>`); buzz([10, 40, 18]);
      await wait(1000); busy = false;
      if (cur !== c || view !== 'play') return;
    }
    if (hunting(c, p)) {
      show('play', 0); scrollTo({ top: 0 }); pop('.alarm', c.verdict ? 'slam' : 'pop'); if (c.verdict) pop('.diff', 'shake');
      buzz(c.verdict ? [60, 60, 60] : 20); app.querySelector('.alarm h2').focus({ preventScroll: true }); return;
    }
    settled();
  },
  hunt(v) {
    const c = cur, p = content(c); c.hunt.push(v); save();
    if (hunting(c, p)) { show('play', 0); pop(`[data-do=hunt][data-v="${v}"]`, 'shake'); buzz(30); say('That line is fine. One try left.'); return; }
    settled();
  },
  stage() {
    const c = cur, p = content(c);
    if (c.stage < KINDS[p.kind].rounds.length - 1) { c.stage++; save(); return show('play'); }
    if (c.practice) { if (!c.done) { c.done = true; S.runs.push([c.id, points(c, p)]); save(); sync(); } }
    else if (entry(c.day)) return acts.result(c.day); // Another device finished it first.
    else { const { day, practice, pick, held: _, slots, bank, opts, next, ...play } = c; S.log.push({ day, title: p.title, score: points(c, p), play }); if (S.daily === c) S.daily = null; save(); sync(); }
    held = null; show('result'); countUp();
  },
  recall(v) {
    const day = due(), q = shelf[day].recall, won = v === q.a, was = S.recall?.[day];
    S.asked = { on: today(), day, pick: v };
    S.recall = { ...S.recall, [day]: { on: today(), right: won ? (was?.right ?? 0) + 1 : 0, ever: won || !!was?.ever } }; save(); sync();
    const y = scrollY; show('result', 0); scrollTo(0, y); buzz(won ? [10, 40, 18] : 30); pop(`[data-do=recall][data-v="${v}"]`, won ? 'pop' : 'shake'); say(won ? 'Right.' : 'Not that one.');
  },
  async send() { try { await navigator.share({ text: shareText() }); } catch { /* They changed their mind. */ } },
  async hand() { try { await navigator.share({ text: promptFor(view === 'card' ? deck().get(card) : content(cur)) }); } catch { /* They changed their mind. */ } },
  async prompt(_, b) {
    try { await navigator.clipboard.writeText(promptFor(view === 'card' ? deck().get(card) : content(cur))); b.textContent = 'Copied'; say('Copied.'); }
    catch { const d = app.querySelector('.tip details'); d.open = true; getSelection().selectAllChildren(d.querySelector('.prompt')); }
  },
  async copy(_, b) {
    try { await navigator.clipboard.writeText(shareText()); b.textContent = 'Copied. Go paste it'; say('Copied.'); }
    catch { app.querySelector('.share p').outerHTML = `<textarea rows="12" readonly aria-label="Result to copy">${esc(shareText())}</textarea>`; app.querySelector('textarea').select(); }
  },
};

app.addEventListener('click', e => { const b = e.target.closest('[data-do]'); if (b && !b.disabled && !busy) acts[b.dataset.do](Number(b.dataset.v), b); });
app.addEventListener('input', e => { if (e.target.id === 'size') document.getElementById('lanes').innerHTML = lanes(content(cur).race, Number(e.target.value)); });

/** Gets today's puzzle and shows it, unless someone is already doing something else. */
async function open() {
  const day = shownDay = today();
  got = shelf[day] ? 'ready' : 'loading';
  if (view === 'home') show('home', 0);
  const before = JSON.stringify(shelf[day]), now = await load(day);
  if (now !== got || JSON.stringify(shelf[day]) !== before) { got = now; if (S.daily && !begun(day)) S.daily = null; if (view === 'home') show('home', 0); }
  if (got === 'ready') stock();
}
// A home screen app can stay open overnight, so look for a new day when it comes back.
document.addEventListener('visibilitychange', () => { if (!document.hidden && Date.now() - synced > 6e4) sync(); if (!document.hidden && (today() !== shownDay || got === 'offline')) open(); });
addEventListener('online', () => { sync(); if (got === 'offline') open(); });
setInterval(() => { if (document.hidden) return; if (today() !== shownDay) return open(); const u = document.getElementById('until'); if (u) u.textContent = until(); }, 2e4);

view = 'start'; got = shelf[today()] ? 'ready' : 'loading';
show('home', 0); open();
account.arrive().then(how => {
  if (!how) return sync();
  if (how === 'in') { saving = ''; show('account'); return sync(); }
  acts.account(); if (how === 'failed') { trouble = 'That login didn’t work. Please try again.'; show('account', 0); }
});
if ('serviceWorker' in navigator && location.protocol.startsWith('http')) navigator.serviceWorker.register('sw.js').catch(() => { /* Works online only. */ });
