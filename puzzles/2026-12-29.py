"""Shortest stretch that reaches a total"""
P = dict(kind='case', topic='Sliding window', title='Fill the truck', hook='Dispatch waits, and so do the drivers.',
  takeaway=dict(say='Count the total work, not the loops.', why='One step can be expensive if it can’t happen often. When each item comes in once and goes out once, the whole run is cheap, even if a single step isn’t. That’s called amortized cost.', where='Lists that grow by themselves, garbage collection, and batches that are written now and then.'),
  idea=['Yesterday the window had a fixed length. Today it breathes. It grows until it has enough, then shrinks from the left for as long as it still has enough.',
        'It looks like a loop inside a loop, but count the steps differently: each item comes in once and goes out once. That’s two steps per item, at most.'],
  cue='you need the shortest stretch that reaches a goal, and nothing in the list is negative',
  viz=[dict(c=[3, 1, 2, 5, 1], m='aaa..', t='The goal is 6. Grow: 3 + 1 + 2 is enough, in three stops.'),
       dict(c=[3, 1, 2, 5, 1], m='daaa.', t='Drop the 3 and take in the 5. That’s 8, more than enough.'),
       dict(c=[3, 1, 2, 5, 1], m='ddgg.', t='Keep shrinking while it’s enough: 2 + 5 is 7, in two stops.')],
  symptom=dict(say='“Quick fill” finds the fewest stops in a row with enough packages to fill a truck. It’s fine for one town.',
    bars=[['1,000 stops', '0.2 s', 0.2], ['2,000 stops', '0.8 s', 0.8], ['4,000 stops', '3.2 s', 3.2]], after=['1 ms', '2 ms', '4 ms']),
  cost=dict(q='The big city has 16,000 stops. How long will that take?', o=['12.8 s', '25.6 s', '51.2 s', '102.4 s'], a=2,
    why='That’s two more doublings, and each one makes it four times slower: 3.2 × 4 × 4. The pattern is O(n²): it tries every start with every end.'),
  hands=dict(q='The truck needs at least 7 packages. Tap the fewest stops in a row that fill it.',
    say='The stops have to be next to each other. More than 7 packages is fine.', row='Packages at each stop',
    c=[2, 3, 1, 2, 4, 3], a=[4, 5], on='Take', off='Skip',
    hint=['Add up neighbors until you reach 7. Then see if fewer stops can do it too.', 'Two stops are enough. Look for two big numbers next to each other.'],
    why='4 + 3 is 7, in two stops. You could have stopped at 3 + 1 + 2 + 4, which is plenty, but shrinking it and moving on finds something shorter.'),
  race=dict(n=[100, 1000, 4000, 8000], of='stops', unit='steps', slow='Every start and end', fast='Grow and shrink'),
  steer=dict(idea=['Grow until the truck is full, then shrink from the left while it still is.', 'Grow until the truck is full, then start again at the next stop.', 'Cut the route in half until a half can’t fill the truck.'],
    budget=['O(n) time. Each stop goes in once and comes out once.', 'O(n²) time. The shrinking loop sits inside the growing loop.', 'O(n log n) time. Each stop can shrink the window log n times.'],
    proof=['Count how often each stop is touched. It should never be more than twice.', 'Time 4,000 stops. It should be under a second.', 'Compare it with the old version on my usual route.'],
    why='Starting again throws away a window that’s still useful. A loop in a loop isn’t always O(n²): what counts is how often each stop is touched. And one fast run doesn’t show how it grows.', tip='Don’t count the loops. Count how often each item gets touched.'),
  recall=dict(q='One loop sits inside another. When is it still O(n)?', o=['When each item goes in once and out once', 'When the inside loop is usually short', 'When both loops stop at the same item'],
    why='Count the touches, not the loops. Two touches for each item is O(n), however the loops look.'),
  fix=dict(say='Done. It grows and shrinks one window, and no stop is touched more than twice.',
    code=['def quick_fill(packages, need):', '  best, total, start = INF, 0, 0', '  for end, count in enumerate(packages):', '    total += count', '    if total >= need:', '      best = min(best, end - start + 1)', '      total -= packages[start]', '      start += 1', '  return best'],
    ok=False, why='It shrinks only once for each new stop. With 1, 1, 1, 7 it answers 4 stops, when the last one fills the truck alone. That if has to be a while.'))

import itertools
GOOD = [x.replace('if total', 'while total') for x in P['fix']['code']]

def best(t, need): return min((j - i for i in range(len(t)) for j in range(i + 1, len(t) + 1) if sum(t[i:j]) >= need), default=float('inf'))
def healthy(e): return all(e['quick_fill'](list(t), 7) == best(t, 7) for n in range(6) for t in itertools.product((1, 3, 7), repeat=n))
def hand():
    t = P['hands']['c']; spans = [list(range(i, j)) for i in range(6) for j in range(i + 1, 7) if sum(t[i:j]) >= 7]
    short = [s for s in spans if len(s) == best(t, 7)]; assert len(short) == 1; return short[0]
def slow(n): return n * (n + 1) // 2
def fast(n): return 2 * n
