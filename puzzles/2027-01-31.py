"""A fair shuffle"""
P = dict(
  topic='Randomness', title='Shuffle, but fairly', hook='Why is it always the same song first?',
  takeaway=dict(say='Looking right isn’t the same as being right.', why='A bad shuffle looks just as random as a good one. Some bugs can’t be seen in one result, only in many. For those, decide what you’d expect over thousands of runs, and check that.', where='A/B tests, sampling, random IDs, load balancing, and answers from AI models.'), more=['Mike Bostock: Fisher–Yates shuffle', 'https://bost.ocks.org/mike/shuffle/'],
  idea=['A fair shuffle is like drawing from a hat. Pick any card that’s left, put it at the end, and don’t touch it again. Then pick from the rest, until one is left.',
        'The part to get right is “any card that’s left”. That includes the last one, which may stay where it is. And it leaves out the ones that are already placed. Get either wrong, and it looks random, but it isn’t.'],
  cue='you need a random order in which every result is equally likely',
  viz=[dict(c=['A', 'B', 'C', 'D'], m='aaaa', t='Four cards are left. Pick any of the four. Say it’s B.'),
       dict(c=['A', 'D', 'C', 'B'], m='aaag', t='Swap B with the last one. It’s placed. Now pick any of the three.'),
       dict(c=['A', 'D', 'C', 'B'], m='aagg', t='It’s C, which is the last one left. It stays where it is, and that’s fine.'),
       dict(c=['D', 'A', 'C', 'B'], m='gggg', t='A swaps with D, and one is left. Done: every order was equally likely.')],
  task='Shuffle the cards so that every order is equally likely. pick(a, b) gives a random number from a to b, both included.',
  code=[[0, 'def shuffle(cards, pick):'], [1, 0], [1, 1], [2, 2], [2, 3], [2, 4], [1, 'return cards']],
  tiles=['last = len(cards) - 1', 'while last > 0:', 'i = pick(0, last)', 'cards[i], cards[last] = cards[last], cards[i]', 'last -= 1',
         'i = pick(0, len(cards) - 1)', 'i = pick(0, last - 1)', 'while last > 1:'],
  no=['Moves cards that are placed already, so some orders come up more often.', 'The last card can never stay where it is.', 'Stops too early: the first two cards never swap.'],
  cost=dict(q='A deck has 52 cards. How many times does it pick a random number?', o=['1', '26', '51', '52²'], a=2, why='Once for each card except the last one, which has nowhere else to go. So it’s O(n).'),
  race=dict(n=[10, 100, 1000, 10000], of='cards', unit='random picks', slow='Pick again if the card is taken', fast='Pick from what’s left'),
  steer=dict(say='The shuffle works. I ran it 1,000 times, and got a different order almost every time.', q='What would show that it’s fair?',
    o=['Run it a million times on 52 cards', 'Count how often each order of 3 cards comes up', 'Check that no card is lost', 'Check that the first card changes'], a=1, why='A shuffle can look random and still like some orders better. Three cards have only six orders, so you can count them all. Each should come up about one time in six.',
    tip='To test something random, make it small enough to count every result.'))

import itertools
def test(e):
    for n in (1, 2, 3):
        ways = {}
        for luck in itertools.product(range(6), repeat=n):
            draws = iter(luck)
            def pick(a, b): return a + next(draws) * (b - a + 1) // 6
            got = tuple(e['shuffle'](list(range(n)), pick)); ways[got] = ways.get(got, 0) + 1
        if len(ways) != [1, 1, 2, 6][n] or len(set(ways.values())) != 1: return False
    return True
def slow(n):
    return round(sum(n / k for k in range(1, n + 1)))
def fast(n): return n - 1
