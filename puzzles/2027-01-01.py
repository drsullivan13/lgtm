"""Shortest stretch that has everything"""
P = dict(kind='case', topic='Sliding window', title='New year, one walk', hook='Bakery, pharmacy, post office. Then back to the couch.',
  takeaway=dict(say='Track what’s missing, not what you have.', why='Checking the full list again after each step is slow. A count of what’s still missing answers “are we done?” with one look at zero. Choose the state that makes your question cheap.', where='Checkout steps, build systems that wait for parts, forms, and downloads made of many pieces.'),
  idea=['Sometimes the rule is a shopping list: the window has to hold at least one of each. Count what it has, and keep one more number: how many things are still missing.',
        'When nothing is missing, shrink. Spare items can fall off the left without any harm. Stop when you’d lose something you need.'],
  cue='the shortest stretch has to contain a whole set of things',
  viz=[dict(c=['A', 'B', 'B', 'A', 'C', 'B'], m='aaaaa.', t='You need A, B and C. The window has them all, with spares.'),
       dict(c=['A', 'B', 'B', 'A', 'C', 'B'], m='daaaa.', t='Drop the first A. There’s another one, so nothing is missing.'),
       dict(c=['A', 'B', 'B', 'A', 'C', 'B'], m='dd.gg.', t='Drop one more B, and the third one is your last. B, A, C: three steps.')],
  symptom=dict(say='“One walk” finds the shortest walk past every errand on your list. On some streets it’s instant. On others it takes forever, at the same length.',
    bars=[['Shops mixed', '10 ms', 10], ['Post office halfway', '1.2 s', 1200], ['Post office last', '2.4 s', 2400]], after=['5 ms', '5 ms', '5 ms']),
  cost=dict(pick=True, q='It starts at every shop and walks until it has everything. Which long street is the worst case?', o=['One errand is only at the far end', 'Every block has all the errands', 'Every second block has all the errands', 'You need one thing, and every shop has it'], a=0,
    why='From every start it has to walk all the way to the end: O(n²). Worst cases come from how the data is laid out, not only from how much there is.'),
  hands=dict(q='You need bread, pills and stamps. Tap the fewest shops in a row that have all three.',
    say='The shops have to be next to each other. 💊 has pills, 🥖 has bread and 📮 has stamps.', row='The shops along the street',
    c=['💊', '🥖', '🥖', '📮', '🥖', '💊'], a=[3, 4, 5], on='Walk', off='Skip',
    hint=['There’s only one post office, so your walk has to include it. Look at both sides of it.', 'Three shops are enough. Start at the post office and go right.'],
    why='Stamps, bread, pills: three shops, and you can’t do better with three errands. The first walk with everything has four, so stopping there would be too soon.'),
  race=dict(n=[100, 1000, 10000, 40000], of='shops, stamps at the far end', unit='shops visited', slow='Start over', fast='Grow and shrink'),
  steer=dict(idea=['Grow until nothing is missing, then shrink from the left while that’s still true.', 'Grow until nothing is missing, then start again at the next shop.', 'Grow until nothing is missing, then drop the first shop and stop.'],
    budget=['O(n) time on every street. Space only for the errands.', 'O(n) time on a normal street. The far end is rare.', 'O(n²) time on the worst street. Every start has to be tried.'],
    proof=['Compare it with the old version on streets with lots of repeats.', 'Compare it with the old version on a street with one of each shop.', 'Time the street with the post office last. It should be 5 ms.'],
    why='With one of each shop nothing is ever spare, so shrinking is hardly tested. Repeats are where it gets tricky. And timing shows that it’s fast, not that it’s right.', tip='Ask your agent for the worst case, then ask it to test that one.'),
  recall=dict(q='You want the shortest stretch that has everything. When do you shrink it?', o=['As long as nothing is missing', 'Once, when nothing is missing', 'When something goes missing'],
    why='Keep shrinking until you’d lose something you need. The last good size is the one to remember.'),
  fix=dict(say='Done. Every street takes 5 ms, and it agrees with the old version on the 20 streets I tried.',
    code=['def one_walk(street, errands):', '  need, missing = Counter(errands), len(errands)', '  start, best = 0, INF', '  for end, shop in enumerate(street):', '    if need[shop] > 0: missing -= 1', '    need[shop] -= 1', '    while missing == 0:', '      best = min(best, end - start + 1)', '      need[street[start]] += 1', '      missing += 1', '      start += 1', '  return best'],
    ok=False, why='Dropping a spare bakery counts as losing the bread, so it stops shrinking too soon. missing should go up only if need is now above zero. Twenty streets missed it.'))

import itertools
from collections import Counter
ENV = {'Counter': Counter}
GOOD = [x if x.strip() != 'missing += 1' else '      if need[street[start]] > 0: missing += 1' for x in P['fix']['code']]

def spans(t, want): return [list(range(i, j)) for i in range(len(t)) for j in range(i + 1, len(t) + 1) if want <= set(t[i:j])]
def healthy(e): return all(e['one_walk'](list(t), list('ABC')) == min(map(len, spans(t, set('ABC'))), default=float('inf')) for n in range(8) for t in itertools.product('ABC', repeat=n))
def hand():
    s = spans(P['hands']['c'], set('💊🥖📮')); top = [r for r in s if len(r) == min(map(len, s))]; assert len(top) == 1; return top[0]
def slow(n): return n * (n + 1) // 2
def fast(n): return 2 * n
