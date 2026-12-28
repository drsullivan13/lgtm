"""Water between walls"""
P = dict(kind='case', topic='Two pointers', title='After the storm', hook='The skate park is closed. Something about puddles.',
  takeaway=dict(say='You can often decide before you know everything.', why='You never needed both walls, only to know that the other side is high enough. A bound can be as good as the exact value, and much cheaper. Ask what’s the least you need to know to be sure.', where='Search that stops early, fraud checks, query planners, and health checks that fail fast.'),
  idea=['How deep is the water at one spot? Find the highest wall to its left and the highest to its right. The water reaches the lower of the two. The floor takes up the rest.',
        'You don’t need to know both walls. Close in from the two ends. If the left end is lower than the right one, something on the right is high enough, whatever is in between. So the highest on the left decides.'],
  cue='each spot depends on the best thing on both sides',
  viz=[dict(c=[3, 0, 2, 1, 4], m='a...a', t='3 on the left, 4 on the right. The right is higher, so the left decides from here on.'),
       dict(c=[3, 0, 2, 1, 4], m='dg..a', t='The floor is 0 and the highest on the left is 3. So it’s 3 deep.'),
       dict(c=[3, 0, 2, 1, 4], m='ddg.a', t='Floor 2: 1 deep. You haven’t looked at the spot after it, and it can’t change this.'),
       dict(c=[3, 0, 2, 1, 4], m='dddga', t='Floor 1: 2 deep. That’s 3 + 1 + 2, so 6 buckets.')],
  symptom=dict(say='A skate park app says how much water to pump out after rain. For every spot on the floor, it looks for the highest wall on both sides.',
    bars=[['1,000 spots', '0.1 s', 0.1], ['3,000 spots', '0.9 s', 0.9], ['9,000 spots', '8.1 s', 8.1]], after=['1 ms', '2 ms', '5 ms']),
  cost=dict(q='You measure the park twice as finely, so 18,000 spots. How long now?', o=['16.2 s', '32.4 s', '48.6 s', '72.9 s'], a=1,
    why='The bars go up in threes, and the time in nines: O(n²). So twice the spots is four times the wait, 4 × 8.1. Check what the bars do before you reuse their number.'),
  hands=dict(q='Rain filled the skate park. Tap every spot where the water is exactly 2 deep.',
    say='Find the highest wall on each side of a spot. Water rises to the lower one. Then take away the floor.', row='How high the floor is at each spot',
    c=[3, 1, 4, 2, 0, 2, 5, 1], a=[1, 3, 5], on='2 deep', off='Not',
    hint=['Try the first 1. The highest walls beside it are 3 and 5, so the water rises to 3.', 'Between the 4 and the 5, the water rises to 4. How deep is it over each spot there?'],
    why='At the first 1, the walls are 3 and 5, so the water is up to 3. At the 2s, they’re 4 and 5, so up to 4. The 0 is 4 deep. And the last 1 has no wall on the right, so it stays dry.'),
  race=dict(n=[10, 100, 1000, 10000], of='spots', unit='looks', slow='Search both sides', fast='Close in from both ends'),
  steer=dict(idea=['Close in from both ends. The lower side can be settled with its own highest wall.', 'Slide a window over the floor, and keep the highest and lowest value inside it.', 'Find the highest wall, then fill everything up to the second highest.'],
    budget=['O(n) time and O(1) memory: two positions and two walls.', 'O(n) time and O(n) memory: the highest wall for each spot.', 'O(n log n) time and O(n) memory: all of the walls, sorted.'],
    proof=['Compare it with the slow version, with puddles of different heights.', 'Try one deep bowl, and check that the water is where it should be.', 'Try a floor that only goes up, and check that it all stays dry.'],
    why='Two lists of highest walls would work, and it’s O(n) too, but it costs memory you don’t need. One bowl can’t show if two puddles get mixed up, and a floor that only goes up never holds any water.', tip='Ask what the code can decide now, without looking at the rest.'),
  recall=dict(q='You need the best on the left and the best on the right of every spot. What helps?', o=['Close in from both ends, and settle the lower side', 'Sort the list, and then compare neighbors', 'Slide a window as wide as the widest gap'],
    why='The lower end already knows there’s something better on the other side. Its own side decides.'),
  fix=dict(say='Done, in one pass and with no lists. It matches the old version on 500 random parks.',
    code=['def buckets(floor):', '  left, right = 0, len(floor) - 1', '  wall_l = wall_r = water = 0', '  while left < right:', '    if floor[left] < floor[right]:', '      wall_l = max(wall_l, floor[left])', '      water += wall_l - floor[left]', '      left += 1', '    else:', '      wall_r = max(wall_r, floor[right])', '      water += wall_r - floor[right]', '      right -= 1', '  return water'],
    ok=True, why='The wall is updated before the water is counted, so it’s never less than zero. The lower side is always settled first, and the spot where they meet is a highest one, so it’s dry. Ship it.'))

import itertools
def deep(t): return [min(max(t[:i + 1]), max(t[i:])) - t[i] for i in range(len(t))]
def healthy(e): return all(e['buckets'](list(t)) == sum(deep(t)) for n in range(1, 8) for t in itertools.product((0, 1, 3), repeat=n))
def hand(): return [i for i, d in enumerate(deep(P['hands']['c'])) if d == 2]
def slow(n): return n * n
def fast(n): return 2 * n
