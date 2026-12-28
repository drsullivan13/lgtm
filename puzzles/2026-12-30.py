"""Longest streak with one miss forgiven"""
P = dict(kind='case', topic='Sliding window', title='One free pass', hook='Everyone deserves a day off. The server doesn’t agree.',
  takeaway=dict(say='Turn a fuzzy rule into a number you can track.', why='“Mostly fine” is hard to code. “At most one miss” is a counter and a limit. Once a rule is a number, code can check it at every step, and people can argue about the limit and not the code.', where='Error budgets, retry limits, free trials, spam filters and uptime goals.'),
  idea=['A window can put up with a little trouble, as long as you count it. Take in the next day. If the count goes over the limit, move the start until it’s back.',
        'That count is all you have to remember. You don’t need a copy of the days in the window, and you surely don’t need every window you’ve seen.'],
  cue='the best stretch may break the rule, but only a set number of times',
  viz=[dict(c=['✓', '✓', '×', '✓', '×', '✓'], m='aaaa..', t='One skip in the window. That’s allowed, so it’s 4 days.'),
       dict(c=['✓', '✓', '×', '✓', '×', '✓'], m='aaaaa.', t='A second skip. Now the count is over the limit.'),
       dict(c=['✓', '✓', '×', '✓', '×', '✓'], m='dddaaa', t='Move the start past the first skip. The count is back to one.')],
  symptom=dict(say='The habit app shows your longest streak, with one skipped day forgiven. It’s quick enough, but the server keeps running out of memory.',
    bars=[['1,000 days', '4 MB', 4], ['2,000 days', '16 MB', 16], ['4,000 days', '64 MB', 64]], after=['1 KB', '1 KB', '1 KB']),
  cost=dict(q='Twice the days, four times the memory. What is it holding on to?', o=['A few numbers', 'One number for each day', 'A few numbers for each day', 'One number for every start and end'], a=3,
    why='Four times the memory for twice the days is O(n²) space. A table with every start and every end grows just like that.'),
  hands=dict(q='One skipped day is forgiven. Tap every day of the longest streak you can get.',
    say='The days have to be next to each other. Tap the forgiven day too.', row='✓ is a day you did it, × is a day you skipped',
    c=['×', '✓', '✓', '×', '✓', '✓', '×', '✓'], a=[1, 2, 3, 4, 5], on='In', off='Out',
    hint=['Pick one × to forgive, and count the days around it. Then try another ×.', 'Forgive the × in the middle. The streak goes on until the next × on each side.'],
    why='Five days, with one skip in the middle. Going one more day on either side would bring in a second skip.'),
  race=dict(n=[100, 365, 1000, 4000], of='days', unit='numbers held', slow='Save every streak', fast='Keep a count'),
  steer=dict(idea=['Keep one window and count its skips. At two, move the start until one is left.', 'Keep one window and count its skips. At two, start a new window today.', 'Find the longest streak without a skip, then add one day.'],
    budget=['O(n) time, O(1) space. Two positions and a count are enough.', 'O(n) time, O(n) space. Save the best streak that ends on each day.', 'O(n log n) time, O(1) space. Sort the skipped days first.'],
    proof=['Compare it with the old version on 1,000 random calendars.', 'Compare it with the old version on my own calendar.', 'Check that 4,000 days use less than 1 MB.'],
    why='A new window today throws away good days before it. Memory is easy to check, but a small answer can still be wrong. The old version is slow but right, so it’s a perfect referee.', tip='Use the slow, right version to check the fast one on random input.'),
  recall=dict(q='Your agent made slow code fast. What’s the best check that it’s still right?', o=['The slow version, on random input', 'A timer, on the biggest input', 'A second look at the new code'],
    why='The old version is slow but right. Random input finds the odd cases that nobody thinks of.'),
  fix=dict(say='Done, with two positions and a count. It agrees with the old version on 1,000 random calendars.',
    code=['def longest_streak(days):', '  start = skips = best = 0', '  for end, done in enumerate(days):', '    if not done:', '      skips += 1', '    while skips > 1:', '      if not days[start]:', '        skips -= 1', '      start += 1', '    best = max(best, end - start + 1)', '  return best'],
    ok=True, why='The start moves until exactly one skip is left, and the count goes down only when a skipped day leaves. The referee agrees too. Ship it.'))

import itertools
def spans(t): return [(j - i, list(range(i, j))) for i in range(len(t)) for j in range(i + 1, len(t) + 1) if list(t[i:j]).count(False) <= 1]
def healthy(e): return all(e['longest_streak'](list(t)) == max((n for n, _ in spans(t)), default=0) for n in range(9) for t in itertools.product((True, False), repeat=n))
def hand():
    s = spans([x == '✓' for x in P['hands']['c']]); top = [r for n, r in s if n == max(s)[0]]; assert len(top) == 1; return top[0]
def slow(n): return n * (n + 1) // 2
def fast(n): return 3
