"""The k-th smallest gap: halve the answer, count with a window"""
P = dict(kind='case', topic='Binary search', title='A fair match', hook='You lost 11 to 0. Again. The app calls it “close”.',
  takeaway=dict(say='Turn the question around when the answers don’t fit in memory.', why='“What’s the 1,000th gap?” needs every pair. “How many gaps are below 6?” needs one walk. The same facts can be cheap to count and impossible to list. Try the question backward before you buy memory.', where='Percentiles in monitoring, rankings, reports on huge tables, and fair matchmaking.'),
  idea=['A game wants to know: if you pair everyone with everyone, how big is the 1,000th smallest gap in rating? Listing all the pairs is out of the question. But you can turn it around.',
        'Pick a gap and count how many pairs are at most that far apart. Too few? The answer is bigger. Enough? It’s this or smaller. And in a sorted list, one walk with a window counts them all.'],
  cue='finding the answer is hard, but checking a guess is easy',
  viz=[dict(c=[10, 13, 14, 20, 22], m='.....', t='Find the 3rd smallest gap. It’s from 0 to 12, so guess 6.'),
       dict(c=[10, 13, 14, 20, 22], m='..aaa', t='Count with a window: 10 to 14 has 3 pairs, 14 to 20 adds one. Enough already, so go lower.'),
       dict(c=[10, 13, 14, 20, 22], m='.aa..', t='Guess 3. 10–13, 13–14 and 20–22 fit. That’s 3 pairs, still enough. Guess 1: one pair, so too few.'),
       dict(c=[10, 13, 14, 20, 22], m='gg...', t='Guess 2: just two pairs. So the answer is 3, and nobody ever listed the pairs.')],
  symptom=dict(say='A game looks for the k-th smallest gap between any two players, to decide what counts as a fair match. It lists the gaps of all pairs and sorts them.',
    bars=[['1,000 players', '4 MB', 4], ['2,000 players', '16 MB', 16], ['4,000 players', '64 MB', 64]], after=['8 KB', '16 KB', '32 KB']),
  cost=dict(q='The game has 32,000 players, and the server has 8 GB of memory. What happens?', o=['It needs 0.5 GB, so it’s fine', 'It needs 1 GB, so it’s fine', 'It needs 4 GB, and it just fits', 'It needs 16 GB, and it crashes'], a=2, pick=True,
    why='It’s O(n²) memory: 32,000 is three doublings from 4,000, so 64 MB × 4 × 4 × 4 is about 4 GB. One more doubling, and it’s 16 GB.'),
  hands=dict(q='You want the 4th smallest gap. You’ve counted: five gaps are 6 or smaller. Which of these can it still be?',
    say='You don’t have to know the gaps. That one count is enough to rule some out.', row='Possible answers',
    c=[3, 5, 6, 8, 11], a=[0, 1, 2], on='Maybe', off='No',
    hint=['Put the gaps in order. The first five are all 6 or smaller. Where is the 4th?', 'The 4th can’t be bigger than 6. You don’t know more than that yet.'],
    why='Five pairs within 6 is more than the four you need, so the 4th is 6 or less. One count, and everything above 6 is out. Next you’d guess 3, and find only two pairs.'),
  race=dict(n=[100, 1000, 4000, 8000], of='players', unit='gaps looked at', slow='List every pair', fast='Guess and count'),
  steer=dict(idea=['Halve the gap. For each guess, count the close pairs with a window over sorted ratings.', 'Keep only the k smallest gaps while you go through the pairs, and drop the others.', 'Compare each player with the next one in the sorted ratings, and sort those gaps.'],
    budget=['O(n) time for each guess, and no list of gaps anywhere.', 'O(n²) time, and memory for the k smallest gaps only.', 'O(n log n) time in total, and memory for n − 1 gaps.'],
    proof=['Compare with the list of all pairs, for every k, with some equal ratings.', 'Check that a bigger k never gives a smaller gap, on the real players.', 'Check with 32,000 players that the memory stays under 100 MB all the time.'],
    why='Keeping the k smallest saves memory, but it still goes through every pair. Neighbors aren’t enough: in 1, 2, 3, 50 the third smallest gap is 2, between 1 and 3. And equal ratings give gaps of 0, which are easy to miscount.', tip='If the answer is hard to find, ask your agent if a guess is easy to check.'),
  recall=dict(q='You need the k-th smallest of far too many values to list. What can you do?', o=['Guess a value, and count how many are below', 'Sort only the first k values you see', 'Look at a random part, and take its k-th'],
    why='The count tells you if the guess is too low or high enough, so you can halve the guesses.'),
  fix=dict(say='Done. It halves the gap and counts pairs with a window, so there’s no list of gaps. It matches the old version for every k.',
    code=['def kth_gap(ratings, k):', '  low, high = 0, ratings[-1] - ratings[0]', '  while low < high:', '    gap, start, pairs = (low + high) // 2, 0, 0', '    for end, rating in enumerate(ratings):', '      while rating - ratings[start] > gap:', '        start += 1', '      pairs += end - start', '    if pairs >= k:', '      high = gap', '    else:', '      low = gap + 1', '  return low'],
    ok=True, why='For each player, end − start is how many lower ones are close enough. The start never goes back, so a guess costs O(n). And low ends at the first gap with k pairs, so it’s a gap that really exists. Ship it.'))

import itertools
def gaps(t): return sorted(b - a for a, b in itertools.combinations(sorted(t), 2))
def healthy(e): return all(e['kth_gap'](sorted(t), k + 1) == g for n in range(2, 6) for t in itertools.product((1, 2, 5, 9), repeat=n) for k, g in enumerate(gaps(t)))
def hand():
    g = gaps((10, 14, 15, 21, 23)); assert sum(x <= 6 for x in g) == 5 and sum(x <= 3 for x in g) == 2 and g[3] in P['hands']['c']
    return [i for i, x in enumerate(P['hands']['c']) if x <= 6]
def slow(n): return n * (n - 1) // 2
def fast(n): return 2 * n * 12
