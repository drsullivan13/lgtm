import { UNITS, LESSONS } from './lessons.js';
import * as engine from './engine.js';

const NAME = 'LGTM', KEY = 'five-lines.v1', ANSWER = [0, 1, 2, 3, 4], TRIES = 5, MARK = ['×', '↕', '✓'], SHARE = ['🪤', '🟨', '🟩'];
const app = document.getElementById('app'), say = t => { document.getElementById('say').textContent = t; };
const esc = s => String(s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);
const num = n => n.toLocaleString('en-US');
const dayOf = d => Math.floor(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()) / 864e5);
const today = () => dayOf(new Date());

// Saved on this device: `log` has one entry per day played, and `daily` is today's puzzle in progress.
let S = { log: [], daily: null };
try { const saved = JSON.parse(localStorage.getItem(KEY)); if (Array.isArray(saved?.log)) S = saved; } catch { /* Play without saving. */ }
const save = () => { try { localStorage.setItem(KEY, JSON.stringify(S)); } catch { /* Play without saving. */ } };

// The puzzle on screen: either S.daily or a practice run, which isn't saved.
let cur = null;
let view = 'home', frame = 0, just = false, shownDay = today();
const playedToday = () => S.log.find(e => e.day === today());
const nextId = () => engine.pick(S.log.map(e => [e.id, e.score]), LESSONS.length);
const streak = () => engine.streak([...new Set(S.log.map(e => e.day))].sort((a, b) => a - b), today());
const best = id => Math.max(-1, ...S.log.filter(e => e.id === id).map(e => e.score));
const days = n => n === 1 ? '1 day' : `${n} days`;

function begin(id, practice) {
  const day = today(), c = practice ? cur : S.daily;
  if (c && c.id === id && c.practice === practice && c.day === day) { cur = c; return; }
  const seed = id * 101 + day;
  cur = { id, day, practice, stage: 0, slots: [null, null, null, null, null], next: 0, tries: [], cost: [], steer: [],
    bank: engine.shuffle(seed, 8), opts: engine.shuffle(seed + 7, 4) };
  if (!practice) { S.daily = cur; save(); }
}

// What each round came to: the try it was solved on, or 0.
const buildTry = c => c.tries.findIndex(t => t.every((x, i) => x === i)) + 1;
const pickTry = (picks, a) => picks.indexOf(a) + 1;
const over = (c, l) => [buildTry(c) > 0 || c.tries.length === TRIES,
  pickTry(c.cost, l.cost.a) > 0 || c.cost.length === 2, pickTry(c.steer, l.steer.a) > 0 || c.steer.length === 2];
const marks = c => c.tries.map(t => engine.mark(t, ANSWER));
const points = (c, l) => engine.score(buildTry(c), pickTry(c.cost, l.cost.a), pickTry(c.steer, l.steer.a));

const squares = (m, fresh) => `<span class="row" role="img" aria-label="${m.map(x => ['not used', 'other slot', 'right'][x]).join(', ')}">${m.map((x, k) => `<span class="sq m${x} ${fresh ? 'just' : ''}" style="--k:${k}">${MARK[x]}</span>`).join('')}</span>`;
const pickMarks = (picks, a) => picks.map(p => p === a ? 2 : 0);

// The sun: a disc cut into five lines. `lit` of them are filled.
const SUN = [[0, 30], [36, 26], [68, 22], [96, 17], [119, 11]];
const sun = lit => `<svg class="sun" viewBox="0 0 260 132" aria-hidden="true"><defs><clipPath id="disc"><circle cx="130" cy="130" r="130"/></clipPath></defs><g clip-path="url(#disc)">${SUN.map(([y, h], i) => `<rect x="0" y="${y}" width="260" height="${h}" fill="#ff5a36" opacity="${5 - i <= lit ? 1 : .28}"/>`).join('')}</g></svg>`;

const bar = (title, on) => `<div class="bar"><div class="wrap"><button class="shut" data-do="home" aria-label="Close"><svg width="20" height="20" viewBox="0 0 20 20" stroke="currentColor" stroke-width="3" stroke-linecap="round"><path d="M3 3l14 14M17 3L3 17"/></svg></button><b>${title}</b>${on ? `<span class="steps" aria-hidden="true">${[1, 2, 3].map(i => `<i class="${i <= on ? 'on' : ''}"></i>`).join('')}</span>` : ''}</div></div>`;
const dock = (label, act, off) => `<div class="dock"><div class="wrap"><button class="btn" data-do="${act}" ${off ? 'disabled' : ''}>${label}</button></div></div>`;

const views = {
  home() {
    const done = playedToday(), id = done ? done.id : nextId(), l = LESSONS[id], c = S.daily;
    const mid = !done && c && c.id === id && c.day === today() && (c.tries.length > 0 || c.slots.some(x => x !== null));
    const again = !done && best(id) >= 0, run = streak(), learned = LESSONS.filter((_, i) => best(i) >= 0).length;
    const tips = LESSONS.filter((_, i) => best(i) >= 0).map(x => x.steer.tip);
    const upNext = done && LESSONS[nextId()];
    const lit = done ? 5 : mid ? Math.min(4, c.stage + 1) : 0;
    return `<header class="hero"><div class="wrap top"><span>${NAME}</span><span>${run ? `${days(run)} in a row` : 'Day one'}</span></div>
      ${sun(lit)}<div class="talk"><div class="wrap"><span class="when">${done ? 'Done for today' : again ? 'Today’s review' : 'Today’s puzzle'}</span>
      <h1 tabindex="-1">${l.title}</h1>
      <p>${done ? `You scored ${done.score}. ${best(LESSONS.indexOf(upNext)) >= 0 ? 'Tomorrow you review' : 'Next up tomorrow:'} ${upNext.title.replace(/[^?]$/, '$&.')}` : l.hook}</p>
      <div class="go">${done ? '<button class="btn" data-do="result">See your result</button>'
        : mid ? '<button class="btn" data-do="daily">Continue the puzzle</button><button class="btn line" data-do="lesson">Read the lesson</button>'
        : '<button class="btn" data-do="lesson">Read the lesson first</button><button class="btn line" data-do="daily">Jump right in</button>'}</div></div></div></header>
    <section><div class="wrap"><h2>Your path</h2><p class="soft">${learned} of ${LESSONS.length} learned. Open any of them to practice. Practice doesn’t change your streak or score.</p>
      ${UNITS.map((u, i) => `<div class="unit"><h3>${u}</h3><ol>${LESSONS.map((x, j) => {
        if (x.unit !== i) return '';
        const b = best(j), on = b < 0 ? 0 : Math.max(1, Math.round(b / 20));
        return `<li><button data-do="practice" data-v="${j}"><span class="bars" aria-hidden="true">${[5, 4, 3, 2, 1].map(k => `<i class="${k <= on ? 'on' : ''}"></i>`).join('')}</span><span class="name ${b < 0 ? 'new' : ''}">${x.title}</span><span class="soft">${b >= 0 ? `Best ${b}` : x.system ? 'System design' : ''}</span></button></li>`;
      }).join('')}</ol></div>`).join('')}</div></section>
    <section><div class="wrap"><h2>Working with your agent</h2><p class="soft">${tips.length ? 'One habit from each lesson you finish.' : 'Each lesson you finish adds one habit here.'}</p>
      ${tips.length ? `<ul class="tips">${tips.map(t => `<li>${t}</li>`).join('')}</ul>` : ''}</div></section>
    <div class="wrap foot soft">Your progress is saved on this device only.</div>`;
  },

  lesson() {
    const l = LESSONS[cur.id], f = l.viz[frame], n = f.g || f.c.length;
    return `${bar(UNITS[l.unit])}<div class="wrap page"><h1 tabindex="-1">${l.title}</h1><p>${l.idea[0]}</p>
      <div class="pic"><div class="cells ${f.tree ? 'tree' : ''}" style="--n:${n};--w:${n > 4 ? 62 : f.g ? 58 : 96}px">${f.c.map((x, i) => `<div class="cell ${f.m[i] === '#' ? 'x' : f.m[i]}"><b>${esc(x)}</b>${f.p || l.viz.some(v => v.p) ? `<small>${esc(f.p?.[i] ?? '')}</small>` : ''}</div>`).join('')}</div>
      <p>${esc(f.t)}</p><div class="turn"><button data-do="frame" data-v="-1" ${frame ? '' : 'disabled'}>Back</button><span class="soft">${frame + 1} of ${l.viz.length}</span><button data-do="frame" data-v="1" ${frame < l.viz.length - 1 ? '' : 'disabled'}>Next</button></div></div>
      <p>${l.idea[1]}</p><p><b>Reach for it when</b> ${l.cue}.</p></div>${dock(cur.tries.length ? 'Back to the puzzle' : 'Start the puzzle', 'play')}`;
  },

  play() { return [build, cost, steer][cur.stage](cur, LESSONS[cur.id]); },

  result() {
    const c = cur, l = LESSONS[c.id], total = points(c, l), run = streak();
    return `${bar(c.practice ? 'Practice result' : 'Today’s result')}<div class="total"><div class="wrap"><h1 tabindex="-1">${l.title}</h1><div class="big">${total}</div><p>out of 100${c.practice ? '. Practice isn’t saved.' : run > 1 ? `, and ${days(run)} in a row` : ''}</p></div></div>
      <div class="wrap page"><div class="share"><p>${esc(shareText())}</p><button class="btn" data-do="copy">Copy and send to a friend</button></div>
      <div class="note tip"><h2>Take this to your agent</h2><p>${l.steer.tip}</p></div>
      <button class="btn line" data-do="home">Done</button></div>`;
  },
};

function build(c, l) {
  const done = over(c, l)[0], won = buildTry(c) > 0, ms = marks(c), left = TRIES - c.tries.length;
  const locked = ANSWER.map(i => c.tries.some(t => t[i] === i));
  const note = {};
  c.tries.forEach((t, r) => t.forEach((x, i) => {
    if (ms[r][i] === 0) note[x] = { out: true };
    if (ms[r][i] === 1) (note[x] ??= { not: new Set() }).not?.add(i + 1);
  }));
  const slot = (i, d) => {
    const x = done ? i : c.slots[i], hit = locked[i];
    if (done || hit) return `<div class="slot ${hit ? 'hit' : 'told'} ${just && c.tries.at(-1)[i] === i ? 'just' : ''}" style="--d:${d};--k:${i}"><i>${hit ? '✓' : i + 1}</i>${esc(l.tiles[i])}</div>`;
    return `<button style="--d:${d}" class="slot ${x === null ? '' : 'full'} ${i === c.next ? 'next' : ''}" data-do="slot" data-v="${i}" aria-label="Slot ${i + 1}, ${x === null ? 'empty' : esc(l.tiles[x])}"><i>${i + 1}</i>${x === null ? '' : esc(l.tiles[x])}</button>`;
  };
  const code = l.code.map(([d, x]) => typeof x === 'number' ? slot(x, d) : `<pre style="--d:${d}">${esc(x)}</pre>`).join('');
  const bank = c.bank.filter(x => !c.slots.includes(x) && !locked[x]);
  const free = c.slots.every((x, i) => x !== null || locked[i]);
  return `${bar('Build it', 1)}<div class="wrap page"><p tabindex="-1">${esc(l.task)}</p>
    <div class="code">${code}</div>
    ${c.tries.length ? `<div class="tries">${ms.map((m, r) => squares(m, just && r === ms.length - 1)).join('')}</div>` : '<p class="soft">Tap lines to fill the five slots. Three of the eight are traps.</p>'}
    ${done ? `<div class="note"><h2>${won ? (c.tries.length === 1 ? 'First try' : `Solved in ${c.tries.length} tries`) : 'Out of tries. Here’s how it goes'}</h2><p>Why the traps fail:</p><dl>${l.no.map((w, i) => `<div><dt>${esc(l.tiles[5 + i])}</dt><dd>${esc(w)}</dd></div>`).join('')}</dl></div>`
      : `<div class="bank">${bank.map(x => { const n = note[x]; return `<button class="tile ${n?.out ? 'out' : n ? 'moved' : ''}" data-do="tile" data-v="${x}">${esc(l.tiles[x])}${n?.out ? '<small>Trap</small>' : n ? `<small>Not slot ${[...n.not].sort().join(' or ')}</small>` : ''}</button>`; }).join('')}</div>`}
    </div>${done ? dock('Next: what does it cost?', 'stage') : dock(`Check it. ${left === 1 ? 'Last try' : `${left} tries left`}`, 'check', !free)}`;
}

function cost(c, l) {
  const q = l.cost, done = over(c, l)[1], last = c.cost.at(-1);
  return `${bar('Price it', 2)}<div class="wrap page"><div class="code small" role="group" aria-label="The code you built">${l.code.map(([d, x]) => `<pre style="--d:${d}">${esc(typeof x === 'number' ? l.tiles[x] : x)}</pre>`).join('')}</div>
    <h1 tabindex="-1">${esc(q.q)}</h1>
    <div class="opts scale">${q.o.map((o, i) => option('cost', i, esc(o), c.cost, q.a, done, i < q.a ? 'Costs more than this' : 'Costs less than this', l.system)).join('')}</div>
    ${done ? `<div class="note"><h2>${last === q.a ? 'That’s it' : `It’s ${esc(q.o[q.a])}`}</h2><p>${esc(q.why)}</p></div>${raceBox(c.id, l.race)}` : `<p class="soft">${c.cost.length ? 'One try left.' : 'Two tries.'}</p>`}
    </div>${done ? dock('Next: check your agent', 'stage') : ''}`;
}

const option = (kind, i, text, picks, a, done, hint, plain) => {
  const no = picks.includes(i) && i !== a, yes = done && i === a;
  return `<button class="opt ${yes ? 'yes' : no ? 'no' : ''}" data-do="${kind}" data-v="${i}" ${done || no ? 'disabled' : ''}><span>${text}</span>${yes ? '✓' : no ? (hint ? (plain ? hint.replace('Costs m', 'M').replace('Costs l', 'L') : hint) : '×') : ''}</button>`;
};

function raceBox(id, r) {
  return `<div class="note race"><h2>Run it both ways</h2><div id="lanes">${lanes(id, r, r.n.length - 1)}</div><label for="size">Drag to change the size</label><input id="size" type="range" min="0" max="${r.n.length - 1}" value="${r.n.length - 1}"></div>`;
}
function lanes(id, r, at) {
  const n = r.n[at], a = engine.race(id, n, false), b = engine.race(id, n, true), w = x => 100 * x / Math.max(a, b);
  return `<p>${num(n)} ${r.of}</p>${[['slow', r.slow, a], ['fast', r.fast, b]].map(([k, t, x]) => `<div class="lane ${k}"><p><span>${t}</span><span>${num(x)} ${r.unit}</span></p><div><i style="width:${w(x)}%"></i></div></div>`).join('')}`;
}

function steer(c, l) {
  const q = l.steer, done = over(c, l)[2], right = c.steer.includes(q.a);
  const list = q.code ? `<div class="lines">${q.code.map((o, i) => option('steer', i, `<code style="padding-left:${o.search(/\S/)}ch">${esc(o.trim())}</code>`, c.steer, q.a, done)).join('')}</div>`
    : `<div class="opts">${c.opts.map(i => option('steer', i, esc(q.o[i]), c.steer, q.a, done)).join('')}</div>`;
  return `${bar('Check your agent', 3)}<div class="wrap page"><div class="msg"><h3>Your agent says</h3><p>${esc(q.say)}</p></div>
    <h1 tabindex="-1" class="ask">${esc(q.q)}</h1>${list}
    ${done ? `<div class="note"><h2>${right ? 'Good catch' : 'Here’s the one'}</h2><p>${esc(q.why)}</p></div><div class="note tip"><h2>Habit to keep</h2><p>${esc(q.tip)}</p></div>` : `<p class="soft">${c.steer.length ? 'Not that one. One try left.' : 'Two tries.'}</p>`}
    </div>${done ? dock('See your score', 'stage') : ''}`;
}

// The text people paste to friends. It never shows a line of the answer.
const VERDICTS = [[100, 'Safe to ship on a Friday'], [80, 'Approved with one nit'], [60, 'Works on my machine'], [40, 'Passed after I re-ran CI'], [0, 'Rolled back before standup']];
function shareText() {
  const c = cur, l = LESSONS[c.id], total = points(c, l), run = streak(), r = l.race, n = r.n.at(-1);
  const priced = ['Sent the cloud bill to finance', 'Priced it first try', 'Priced it on the second guess'][pickTry(c.cost, l.cost.a)];
  const agent = ['Let the agent merge to main', 'Caught the agent red-handed', 'Caught the agent on a second look'][pickTry(c.steer, l.steer.a)];
  return [`${total >= 60 ? `👍 ${NAME}` : `👀 ${NAME}?`} ${l.title}`, `${total}/100 “${VERDICTS.find(v => total >= v[0])[1]}”`, '',
    ...marks(c).map(m => m.map(x => SHARE[x]).join('')), '', `💸 ${priced}`, `🤖 ${agent}`,
    `⚡ ${num(engine.race(c.id, n, false))} ${r.unit} down to ${num(engine.race(c.id, n, true))}`,
    ...(!c.practice && run > 1 ? [`🔥 ${days(run)} in a row`] : [])].join('\n');
}

const nextSlot = c => c.slots.findIndex((x, i) => x === null && !c.tries.some(t => t[i] === i));
function show(v, fresh = true) {
  view = v;
  app.innerHTML = views[v]();
  if (fresh) { scrollTo(0, 0); app.querySelector('[tabindex="-1"]')?.focus({ preventScroll: true }); }
}

const acts = {
  home() { show('home'); },
  lesson() { begin(nextId(), false); frame = 0; show('lesson'); },
  daily() { begin(nextId(), false); show('play'); },
  practice(v) { begin(v, true); if (over(cur, LESSONS[v]).every(Boolean)) { cur = null; begin(v, true); } frame = 0; show('lesson'); },
  play() { show('play'); },
  result() { const e = playedToday(); if (e) cur = { ...e.play, id: e.id, day: e.day, practice: false }; show('result'); },
  frame(v) { frame += v; show('lesson', false); app.querySelector(`[data-do=frame][data-v="${v}"]:enabled, [data-do=frame]:enabled`)?.focus({ preventScroll: true }); say(LESSONS[cur.id].viz[frame].t); },
  slot(v) { const c = cur; c.slots[v] = null; c.next = v; save(); show('play', false); app.querySelector(`[data-do=slot][data-v="${v}"]`)?.focus({ preventScroll: true }); },
  tile(v) {
    const c = cur; if (c.next < 0) return;
    c.slots[c.next] = v; c.next = nextSlot(c); save(); show('play', false);
    app.querySelector(c.next < 0 ? '[data-do=check]' : '[data-do=tile]')?.focus({ preventScroll: true });
  },
  check() {
    const c = cur, l = LESSONS[c.id], guess = c.slots.map((x, i) => x ?? i), m = engine.mark(guess, ANSWER), n = k => m.filter(x => x === k).length;
    c.tries.push(guess); c.slots = [null, null, null, null, null]; c.next = nextSlot(c); save();
    just = true; show('play', false); just = false;
    say(over(c, l)[0] ? (buildTry(c) ? 'Solved.' : 'Out of tries.') : `${n(2)} right, ${n(1)} in another slot, ${n(0)} not used.`);
    app.querySelector('.tries')?.scrollIntoView({ block: 'nearest' });
  },
  cost(v) { cur.cost.push(v); save(); show('play', false); say(v === LESSONS[cur.id].cost.a ? 'Right.' : 'Not that one.'); },
  steer(v) { cur.steer.push(v); save(); show('play', false); say(v === LESSONS[cur.id].steer.a ? 'Right.' : 'Not that one.'); },
  stage() {
    const c = cur;
    if (c.stage < 2) { c.stage++; save(); return show('play'); }
    if (!c.practice && !S.log.some(e => e.day === c.day)) {
      const { id, day, practice, ...play } = c;
      S.log.push({ id, day, score: points(c, LESSONS[id]), play }); save();
    }
    show('result');
  },
  async copy(_, b) {
    try { await navigator.clipboard.writeText(shareText()); b.textContent = 'Copied. Go paste it'; say('Copied.'); }
    catch { b.outerHTML = `<textarea class="note" rows="12" readonly aria-label="Result to copy" style="width:100%;font:16px/1.4 inherit;color:inherit;border:0">${esc(shareText())}</textarea>`; app.querySelector('textarea').select(); }
  },
};

app.addEventListener('click', e => { const b = e.target.closest('[data-do]'); if (b && !b.disabled) acts[b.dataset.do](Number(b.dataset.v), b); });
app.addEventListener('input', e => { if (e.target.id === 'size') document.getElementById('lanes').innerHTML = lanes(cur.id, LESSONS[cur.id].race, Number(e.target.value)); });
// A home screen app can stay open overnight, so look for a new day when it comes back.
document.addEventListener('visibilitychange', () => { if (!document.hidden && today() !== shownDay) { shownDay = today(); if (view === 'home' || view === 'result') show('home'); } });

show('home');
if ('serviceWorker' in navigator && location.protocol.startsWith('http')) navigator.serviceWorker.register('sw.js').catch(() => { /* Works online only. */ });
