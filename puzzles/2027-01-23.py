"""Longest run of consecutive numbers in an unsorted list"""
P = dict(kind='case', topic='Hashing', title='Got, got, need', hook='A box of 40,000 stickers, and a very loud argument.',
  takeaway=dict(say='It’s the shape of the data that hurts, not only its size.', why='Two boxes with 2,000 stickers took 1 ms and 0.2 s. Averages hide that. Find the shape that’s worst for your code, and ask if a real customer could look like that. One usually does.', where='Accounts with one huge folder, celebrities on social apps, and text with no spaces.'),
  idea=['You want the longest run of numbers without a gap, like 6, 7, 8, 9. The stickers are in no order at all. Put the numbers in a set, and “do I have 7?” is one look.',
        'From each number, you could walk up until one is missing. But then the same run gets walked again and again. So only walk from where a run starts. How do you know it’s a start? The number before it isn’t there.'],
  cue='you look for things that follow each other, in a list with no order',
  viz=[dict(c=[8, 3, 6, 9, 7], m='a....', t='8? You have the 7, so a run doesn’t start here. Skip it.'),
       dict(c=[8, 3, 6, 9, 7], m='da...', t='3? There’s no 2, so it’s a start. But there’s no 4 either. A run of one.'),
       dict(c=[8, 3, 6, 9, 7], m='gdggg', t='6? There’s no 5. Walk: 7, 8, 9, and no 10. A run of four.'),
       dict(c=[8, 3, 6, 9, 7], m='ddgdd', t='9 and 7 aren’t starts, so nobody walks that run a second time.')],
  symptom=dict(say='A sticker app shows your longest run of numbers without a gap. It has a set, and walks up from each sticker you own. Beginners love it. Big collectors don’t.',
    bars=[['2,000 with gaps', '1 ms', 1], ['2,000 in a row', '0.2 s', 200], ['4,000 in a row', '0.8 s', 800]], after=['1 ms', '1 ms', '2 ms']),
  cost=dict(q='What makes it slow?', o=['The number of stickers in the box', 'Making the set out of the stickers', 'Checking the set for each number', 'The length of a run, squared'], a=3, pick=True,
    why='2,000 stickers are fast or slow, depending on the runs. Twice the run is four times the wait. In one long run, the first sticker walks all of it, the second walks all but one, and so on.'),
  hands=dict(q='You’re looking for numbers in a row, like 4, 5, 6. Which stickers are the first of their row?',
    say='A sticker is first if you don’t have the number right before it. One on its own counts too.', row='The stickers you own',
    c=[12, 5, 11, 20, 6, 4, 13], a=[2, 3, 5], on='Start', off='Skip',
    hint=['For each sticker, look for the number that’s one lower.', '12 isn’t first, because you have 11. 5 isn’t first, because you have 4.'],
    why='11 has no 10, 20 has no 19 and 4 has no 3. The runs are 11 to 13, just 20, and 4 to 6. Each sticker is walked over once, by the start of its own run.'),
  race=dict(n=[10, 100, 1000, 10000], of='stickers in one long run', unit='looks in the set', slow='Walk from every one', fast='Walk from the starts'),
  steer=dict(idea=['Put them in a set. Walk up only from numbers whose lower neighbor is missing.', 'Slide a window over the box, and make it longer while the next number fits.', 'Put them in a set. Walk up from every number, but stop at the best run so far.'],
    budget=['O(n) time, even with a loop in a loop: each sticker is walked over once.', 'O(n²) time in the worst case, because there’s a loop inside another loop.', 'O(n log n) time, because you can’t find a run without sorting the numbers.'],
    proof=['Try one run of 40,000, in random order, and count the looks in the set.', 'Try 40,000 stickers with a gap after each one, and count the looks in the set.', 'Try a box with lots of doubles, and check that each number counts only once.'],
    why='A window needs neighbors that are next to each other, and in this box they aren’t. Stopping at the best run gives the wrong answer. With gaps everywhere, even the slow version is fast, so test one long run.', tip='The slowest input isn’t always the biggest. Ask what shape it has.'),
  recall=dict(q='The items of a run are scattered in a set. How do you walk each run only once?', o=['Start only where the one before is missing', 'Mark the longest run, and skip the others', 'Sort the set before you start to walk'],
    why='Every run has exactly one item with nothing before it. That’s one start for each run, and one look to spot it.'),
  fix=dict(say='Done, with a set and a walk from the start of each run. 40,000 in a row take 9 ms. Doubles don’t matter.',
    code=['def longest_run(stickers):', '  have, best = set(stickers), 0', '  for number in have:', '    if number - 1 in have:', '      continue', '    end = number', '    while end + 1 in have:', '      end += 1', '    best = max(best, end - number + 1)', '  return best'],
    ok=True, why='It skips every number that isn’t a start, so the inner loop runs once over each run. It goes through the set and not the box, so doubles can’t start a second walk. An empty box gives 0. Ship it.'))

import itertools
def healthy(e):
    for n in range(6):
        for t in itertools.product((1, 2, 3, 5, 6), repeat=n):
            s = set(t); want = max((k for a in s for k in range(1, 7) if all(a + i in s for i in range(k))), default=0)
            if e['longest_run'](list(t)) != want: return False
    return True
def hand(): c = P['hands']['c']; return [i for i, x in enumerate(c) if x - 1 not in c]
def slow(n): return n * (n + 1) // 2
def fast(n): return 2 * n
