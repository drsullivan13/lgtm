"""Smallest speed that finishes in time"""
P = dict(kind='case', topic='Binary search', title='Done by sunrise', hook='The backups start at midnight. So does the worrying.', system=True,
  takeaway=dict(say='If checking is easy, you can search for the answer.', why='There’s no neat formula for the lowest speed, but testing one speed is simple. Separate “is this enough?” from “which one is best?”, and you can write, test and trust each part on its own.', where='Choosing server sizes, load tests, image quality settings, and prices or limits.'),
  idea=['There’s no list here, but you can still halve. You want the lowest speed that finishes the backups in time. Pick a speed and check it: too slow, or fast enough?',
        'If a speed is enough, every higher one is too. If it’s too slow, so is every lower one. That gives you no, no, no, yes, yes, yes, and you want the first yes.'],
  cue='you want the smallest number that’s enough, and checking one is easy',
  viz=[dict(c=[1, 2, 3, 4, 5, 6, 7], m='...a...', t='Backups of 3, 6 and 7 GB, in 6 hours. At 4 GB an hour they take 1 + 2 + 2. Enough.'),
       dict(c=[1, 2, 3, 4, 5, 6, 7], m='.a..ddd', t='Slower, then. 2 an hour takes 2 + 3 + 4. That’s 9 hours, so it’s too slow.'),
       dict(c=[1, 2, 3, 4, 5, 6, 7], m='dda.ddd', t='3 an hour takes 1 + 2 + 3, which is 6. Just in time.'),
       dict(c=[1, 2, 3, 4, 5, 6, 7], m='ddgdddd', t='3 is the first yes. Three checks for seven speeds.')],
  symptom=dict(say='A planner finds the lowest speed that gets all the backups done by morning. A new backup always starts on the hour. It tries every speed, from 1 up.',
    bars=[['Answer: 1,000', '0.2 s', 0.2], ['Answer: 10,000', '2 s', 2], ['Answer: 100,000', '20 s', 20]], after=['1 ms', '1 ms', '1 ms']),
  cost=dict(q='It’s the same 50 backups in all three bars. What does the time depend on?', o=['Only on the number of backups', 'The backups times the answer', 'The backups times the hours', 'The answer times itself'], a=1, pick=True,
    why='Ten times the answer, ten times the wait. Each speed it tries has to check all 50 backups. With halving, the 100,000 speeds become 17 checks.'),
  hands=dict(q='Backups of 4, 9 and 11 GB have to be done in 8 hours. Which speeds are fast enough?',
    say='They run one after another, and each one takes whole hours. At 5 GB an hour, 4 GB takes 1 hour and 9 GB takes 2.', row='Speeds in GB an hour',
    c=[2, 3, 4, 5, 6, 7], a=[2, 3, 4, 5], on='Enough', off='No',
    hint=['Pick a speed in the middle. How many hours does each backup take? Then add them up.', 'At 3 it takes 9 hours, which is too long. At 4 it takes 7.'],
    why='At 3 it’s 2 + 3 + 4, which is 9 hours. At 4 it’s 1 + 3 + 3, so 7. Once it’s enough, it stays enough. So you never have to try them all, just find where no turns into yes.'),
  race=dict(n=[1000, 10000, 100000, 1000000], of='GB an hour is the answer', unit='speeds tried', slow='Try every speed', fast='Halve the speeds'),
  steer=dict(idea=['Halve the range of speeds, and check if all the backups fit at the middle one.', 'Add up all the backups, and divide by the number of hours you have.', 'Start at the lowest speed, and double it until all the backups fit.'],
    budget=['O(b log s) time, for b backups and speeds up to s.', 'O(b) time, for b backups, whatever the speeds are.', 'O(b × s) time, but it can stop at the first speed that fits.'],
    proof=['Check that its answer is enough, and that one less is too slow.', 'Check that its answer is enough on the 50 backups from last night.', 'Check that the answer goes up when there’s more to back up.'],
    why='The average forgets that a short backup still takes the whole hour. Doubling finds a speed that’s enough, not the lowest one. The best proof tests both sides of the answer: this one works, and one less doesn’t.', tip='To prove “the smallest”, test the answer and the one below it.'),
  recall=dict(q='When can you halve a range of numbers without having a list?', o=['When every number after a yes is also a yes', 'When the numbers are all quite close together', 'When you know about where the answer is'],
    why='Then the answers go no, no, yes, yes, and one check rules out a whole side.'),
  fix=dict(say='Done. It halves the speeds and checks if the backups fit. For last night’s 50 backups, it takes 17 checks.',
    code=['def lowest_speed(backups, hours):', '  low, high = 1, max(backups)', '  while low < high:', '    speed = (low + high) // 2', '    needed = ceil(sum(backups) / speed)', '    if needed <= hours:', '      high = speed', '    else:', '      low = speed + 1', '  return low'],
    ok=False, why='It rounds up once, for the total, but each backup starts on the hour. For 1, 1 and 4 GB in 3 hours it says 2 GB an hour, and that takes 1 + 1 + 2. Round up each backup first, then add them.'))

import itertools
from math import ceil
ENV = {'ceil': ceil}
GOOD = [x.replace('ceil(sum(backups) / speed)', 'sum(ceil(b / speed) for b in backups)') for x in P['fix']['code']]
def takes(b, s): return sum(-(-x // s) for x in b)
def healthy(e): return all(e['lowest_speed'](list(b), h) == next(s for s in range(1, 99) if takes(b, s) <= h) for n in range(1, 4) for b in itertools.product((1, 4, 6, 11), repeat=n) for h in range(n, 14))
def claim(bad, good): return bad['lowest_speed']([1, 1, 4], 3) == 2 and good['lowest_speed']([1, 1, 4], 3) == 4
def hand(): return [i for i, s in enumerate(P['hands']['c']) if takes((4, 9, 11), s) <= 8]
def slow(n): return n
def fast(n): return n.bit_length()
