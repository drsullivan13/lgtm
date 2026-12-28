"""Largest rectangle in a skyline"""
P = dict(kind='case', topic='Stacks and queues', title='Room for a billboard', hook='The client wants it big. The skyline has opinions.',
  takeaway=dict(say='A trick only works while its reason does.', why='Closing in from both ends worked when only two poles counted. Here, every building counts, so it fails. Remember why something worked, not only that it did. Then you’ll notice when it doesn’t apply.', where='Copied code, best practices from bigger companies, and settings from an old project.'),
  idea=['Buildings stand side by side, and you want the biggest rectangle that fits on their walls. Each building asks: how far can a poster as high as me stretch? Until something lower gets in the way.',
        'Go from left to right, and keep the heights that are still open on a stack. A lower building closes the higher ones. And here’s the trick: it can start where they started, because they’re all at least as high as it is.'],
  cue='each item stretches until something smaller stops it',
  viz=[dict(c=[2, 5, 6, 3], m='aaa.', t='2, 5 and 6: each is higher than the last, so all of them stay open.'),
       dict(c=[2, 5, 6, 3], m='.gga', t='3 closes the 6: 1 wide, 6. Then the 5: 2 wide, 10.'),
       dict(c=[2, 5, 6, 3], m='.aaa', t='The 3 now starts where the 5 did. It’s open, and already 3 wide.'),
       dict(c=[2, 5, 6, 3], m='.gg.', t='At the end, 3 × 3 is 9 and 4 × 2 is 8. The best is the 10.')],
  symptom=dict(say='An ad company looks for the biggest rectangle on a row of buildings. From each building, it walks left and right until one is lower.',
    bars=[['2,000, mixed', '1 ms', 1], ['2,000, all equal', '0.4 s', 400], ['4,000, all equal', '1.6 s', 1600]], after=['1 ms', '1 ms', '2 ms']),
  cost=dict(q='A long street has 20,000 buildings, all equally high. How long will that take?', o=['8 s', '40 s', '80 s', '160 s'], a=1,
    why='When all are equal, every walk goes from one end to the other: O(n²). 20,000 is five times 4,000, so it’s 25 times as long: 25 × 1.6 s. With mixed heights, the walks are short.'),
  hands=dict(q='The poster is 4 high. Tap the widest row of buildings it fits on.',
    say='The buildings have to be next to each other, and each one at least 4 high.', row='The height of each building',
    c=[3, 5, 4, 7, 4, 2, 6, 5], a=[1, 2, 3, 4], on='Wall', off='No',
    hint=['Which buildings are too low? They split the street into pieces.', 'The 3 and the 2 are too low. Which of the two pieces between them is wider?'],
    why='It starts at the 5, although it’s only 4 high. The higher buildings don’t stop it. The 2 does, so 6 and 5 are a stretch of their own. That’s 4 × 4, or 16.'),
  race=dict(n=[10, 100, 1000, 10000], of='buildings, all equally high', unit='looks', slow='Walk both ways', fast='Keep the open ones'),
  steer=dict(idea=['Keep open heights on a stack, with where they start. A lower building closes them.', 'Close in from both ends. Always move past the lower building, and keep the best.', 'Slide a window over the street. Shrink it when the lowest building gets too low.'],
    budget=['O(n) time: each building is opened once and closed once.', 'O(n) time: each building is looked at once from each side.', 'O(n log n) time: the lowest building has to be found again.'],
    proof=['Compare with the slow version on every short street, with heights that go down and up.', 'Compare with the slow version on streets where each building is higher than the last.', 'Compare with the slow version on the ten real streets where the client has walls.'],
    why='Closing in from both ends worked for the movie sheet, where only the two poles mattered. Here, every building in between counts. And if the street only goes up, nothing ever starts further left, so that part goes untested.', tip='When a trick worked before, ask what’s different this time.'),
  recall=dict(q='A lower building closes some higher ones on the stack. Where does its own rectangle start?', o=['Where the last one it closed started', 'Where the building itself is', 'Where the highest one started'],
    why='Everything it closed is at least as high, so its rectangle fits there too. It starts as far left as they did.'),
  fix=dict(say='Done, with a stack of open buildings. It’s right for streets that go up, and 20,000 equal buildings take 9 ms.',
    code=['def biggest(street):', '  best, walls = 0, []', '  for i, height in enumerate(street + [0]):', '    start = i', '    while walls and walls[-1][1] >= height:', '      start, tall = walls.pop()', '      best = max(best, tall * (i - start))', '    walls.append((i, height))', '  return best'],
    ok=False, why='A lower building should start where the last one it closed did, but it’s added with i. For 2, 1, 2 it says 2. The 1 fits along the whole street, so it’s 3. It has to be (start, height).'))

import itertools
GOOD = [x.replace('append((i, height))', 'append((start, height))') for x in P['fix']['code']]
def best(t): return max((min(t[i:j]) * (j - i) for i in range(len(t)) for j in range(i + 1, len(t) + 1)), default=0)
def healthy(e): return all(e['biggest'](list(t)) == best(t) for n in range(7) for t in itertools.product((1, 2, 5), repeat=n))
def claim(bad, good): return bad['biggest']([2, 1, 2]) == 2 and good['biggest']([2, 1, 2]) == 3 and all(bad['biggest'](sorted(t)) == best(sorted(t)) for t in itertools.combinations(range(1, 9), 4))
def hand():
    c = P['hands']['c']; spans = [list(range(i, j)) for i in range(8) for j in range(i + 1, 9) if min(c[i:j]) >= 4]
    top = [s for s in spans if len(s) == max(map(len, spans))]; assert len(top) == 1; return top[0]
def slow(n): return n * n
def fast(n): return 2 * n
