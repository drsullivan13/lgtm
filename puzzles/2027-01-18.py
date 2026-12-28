"""Group things by a key"""
P = dict(kind='case', topic='Hashing', title='Same photo, new name', hook='beach.jpg, beach(1).jpg, beach_final.jpg. Storage full.',
  takeaway=dict(say='Decide what “the same” means before you compare.', why='Is it the name, the date or the pixels? The key is your definition of equal, and everything after it depends on that choice. Get it wrong, and fast code will quietly delete the wrong photo.', where='Merging customer records, syncing files, counting visitors, and payments sent twice.'),
  idea=['To find photos that are the same, don’t compare them with each other. Work out a key for each one: a short text made from its pixels. The same picture always gives the same key.',
        'Then a table with one drawer for each key does the rest. Put every photo in the drawer with its key. You never ask “is this the same as that?”. The same ones just end up in the same drawer.'],
  cue='you compare everything with everything to find what belongs together',
  viz=[dict(c=['cat', 'sun', 'cat', 'dog', 'sun'], m='a....', p={0: 'k1'}, t='The first photo gets the key k1. That’s a new drawer.'),
       dict(c=['cat', 'sun', 'cat', 'dog', 'sun'], m='da...', p={0: 'k1', 1: 'k2'}, t='The next one is k2, so it’s another drawer.'),
       dict(c=['cat', 'sun', 'cat', 'dog', 'sun'], m='gda..', p={0: 'k1', 1: 'k2', 2: 'k1'}, t='k1 again. It goes in with the first, and nothing was compared.'),
       dict(c=['cat', 'sun', 'cat', 'dog', 'sun'], m='gagda', p={0: 'k1', 1: 'k2', 2: 'k1', 3: 'k3', 4: 'k2'}, t='Two drawers have more than one photo. Those are your copies.')],
  symptom=dict(say='“Clean up” finds photos that are saved more than once. It compares each photo with all the others. People close the app before it’s done.',
    bars=[['1,000 photos', '5 s', 5], ['2,000 photos', '20 s', 20], ['4,000 photos', '80 s', 80]], after=['1 s', '2 s', '4 s']),
  cost=dict(q='Someone has 12,000 photos. How long do they wait?', o=['2 minutes', '4 minutes', '8 minutes', '12 minutes'], a=3,
    why='It’s O(n²). Three times the photos means nine times the wait, and 9 × 80 is 720 seconds. Reading the bars as a straight line gets you to 4 minutes.'),
  hands=dict(q='Photos with the same key are the same photo. Tap every copy you can delete.',
    say='Keep the first photo of each key.', row='The key of each photo',
    c=['a7', 'f2', 'a7', '9c', 'f2', 'a7'], a=[2, 4, 5], on='Delete', off='Keep',
    hint=['Go from left to right. At each one, ask: have I seen this key before?', 'The first a7, the first f2 and the 9c stay.'],
    why='When a key comes up for the first time, it gets a drawer. When it comes up again, it’s a copy. You only had to ask “have I seen this key?”, six times in all, and not 15 comparisons.'),
  race=dict(n=[10, 100, 1000, 10000], of='photos', unit='photos compared or read', slow='Compare every pair', fast='One key for each'),
  steer=dict(idea=['Make a key from the pixels of each photo, and group the photos by key.', 'Sort the photos by size, and compare each one only with its neighbor.', 'Group the photos by name and date, and compare inside each group.'],
    budget=['O(n) time, with each photo read once, and one small key for each in memory.', 'O(n log n) time, with each photo read once, and all of the pixels in memory.', 'O(n²) time, but only for photos that were taken on the same day.'],
    proof=['Try copies with different names, and different photos of the same size.', 'Try a folder with no copies in it, and check that it finds nothing.', 'Try 4,000 photos, and check that it’s done in less than 5 seconds.'],
    why='Three photos can have the same size and different pixels, so a neighbor isn’t always the match. Names and dates are exactly what changes in a copy. And a fast run says nothing about finding the right ones.', tip='Before the code, ask: what makes two of these the same?'),
  recall=dict(q='You want to find everything that belongs together. How do you avoid comparing all the pairs?', o=['Give each one a key, and group by key', 'Compare each one with the last match', 'Stop comparing after the first match'],
    why='Equal things get equal keys, so they land in the same place on their own. That’s one look each.'),
  fix=dict(say='Done. It makes one key from the pixels of each photo, and shows the groups with more than one.',
    code=['def find_copies(photos):', '  groups = {}', '  for name, pixels in photos:', '    key = sha256(pixels).hexdigest()', '    if key not in groups:', '      groups[key] = []', '    groups[key].append(name)', '  drawers = groups.values()', '  return [d for d in drawers if len(d) > 1]'],
    ok=True, why='The key comes from the pixels, so the name doesn’t matter. Every photo is read once. Two different photos with the same SHA-256 key? Nobody has ever found a pair. Ship it.'))

import itertools
from hashlib import sha256
ENV = {'sha256': sha256}
def healthy(e):
    for n in range(6):
        for t in itertools.product((b'cat', b'sun', b'dog'), repeat=n):
            want = [[f'{i}.jpg' for i in range(n) if t[i] == x] for x in dict.fromkeys(t)]
            if e['find_copies']([(f'{i}.jpg', x) for i, x in enumerate(t)]) != [w for w in want if len(w) > 1]: return False
    return True
def hand(): c = P['hands']['c']; return [i for i, x in enumerate(c) if x in c[:i]]
def slow(n): return n * (n - 1) // 2
def fast(n): return n
