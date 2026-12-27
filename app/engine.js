// Talks to the Blood engine. Slices go across as a pointer and a length.
import wasm from './engine-wasm.js';

const bytes = Uint8Array.from(atob(wasm), c => c.charCodeAt(0));
const { instance } = await WebAssembly.instantiate(bytes);
const x = instance.exports;
x.__wasm_call_ctors?.();

/** Copies each array into the engine's memory, runs `f` with their pointers, then frees them. */
function lend(arrays, f) {
  const held = arrays.map(a => {
    const size = Math.max(a.byteLength, 1), p = x.blood_alloc(size, 16) >>> 0;
    if (!p) throw new Error('The puzzle engine ran out of memory');
    new Uint8Array(x.memory.buffer, p, a.byteLength).set(new Uint8Array(a.buffer, a.byteOffset, a.byteLength));
    return [p, size];
  });
  try { return f(...held.map(h => h[0])); }
  finally { held.forEach(([p, size]) => x.blood_free(p, size)); }
}
const read = (p, n) => [...new Uint8Array(x.memory.buffer, p, n)];

export const mark = (guess, answer) => lend([Uint8Array.from(guess), Uint8Array.from(answer), new Uint8Array(guess.length)],
  (g, a, o) => { x.fl_mark(g, guess.length, a, answer.length, o, guess.length); return read(o, guess.length); });
export const score = (build, cost, steer) => x.fl_score(build, cost, steer);
export const reviewScore = (find, cost, ask, verdict) => x.fl_review_score(find, cost, ask, verdict);
export const near = (line, answer) => x.fl_near(line, answer);
export const gap = right => x.fl_gap(right);
export const streak = (days, today) => lend([Uint32Array.from(days)], p => x.fl_streak(p, days.length, today));
export const bestStreak = days => lend([Uint32Array.from(days)], p => x.fl_best_streak(p, days.length));
export const pick = (history, count) => lend([Uint8Array.from(history.flat())], p => x.fl_pick(p, history.length * 2, count));
export const shuffle = (seed, n) => lend([new Uint8Array(n)], p => { x.fl_shuffle(seed, p, n); return read(p, n); });
export const race = (lesson, n, smart) => Number(x.fl_race(lesson, n, smart ? 1 : 0));
