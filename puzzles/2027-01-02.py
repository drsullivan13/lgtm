"""Highest value in every window"""
P = dict(kind='case', topic='Sliding window', title='The high of the hour', hook='A smooth line on the chart. A rough time for the server.',
  idea=['Totals are easy to slide: add one, subtract one. A maximum isn’t. When the highest value leaves the window, who’s next? You’d have to look through all of it.',
        'Unless you kept only the values that could still win. If a new one is bigger than an older one, the older one is finished: it’s smaller, and it leaves first.'],
  cue='you need the highest or lowest value in every window',
  viz=[dict(c=[4, 2, 5, 1, 3, 2], m='aa....', t='4, then 2. The 2 could win once the 4 has left, so keep both.'),
       dict(c=[4, 2, 5, 1, 3, 2], m='dda...', t='Here comes 5. It beats both of them and stays longer. Drop them.'),
       dict(c=[4, 2, 5, 1, 3, 2], m='ddgdg.', t='1 waits behind 5 until 3 beats it. What’s left always goes down, and the first is the highest.')],
  symptom=dict(say='The weather chart draws a line for the highest wind in the last few minutes. With a longer window, the whole page stutters.',
    bars=[['5 minutes', '0.1 s', 0.1], ['15 minutes', '0.3 s', 0.3], ['60 minutes', '1.2 s', 1.2]], after=['20 ms', '20 ms', '20 ms']),
  cost=dict(q='The chart always has the same number of points. What does the code do again for each point?', o=['Look at nothing new', 'Look at one point', 'Look through the whole window', 'Look through the whole chart'], a=2,
    why='The time grows with the window, so it must search the full window at every point: O(n × k).'),
  hands=dict(q='A 7 arrives. Which of the older values can never be the highest again?', say='The window slides to the right, so the values on the left leave first.',
    c=[8, 3, 5, 6, 7], open=4, a=[1, 2, 3], drop=True, on='Drop', off='Keep',
    why='3, 5 and 6 are smaller than 7, and they leave before it does. They can’t win anymore. The 8 still rules until it leaves, and then it’s the 7’s turn.'),
  race=dict(n=[5, 15, 60, 240], of='points in the window, 10,000 on the chart', unit='looks', slow='Search the window', fast='Keep the contenders'),
  steer=dict(idea=['Keep a queue of values that can still win. A new one removes the smaller ones before it.', 'Remember only the highest value so far.', 'Sort the window each time it moves.'],
    budget=['O(n) time in total. Each value goes in once and comes out once.', 'O(n log k) time in total. Nothing can beat sorting.', 'O(1) space. One number is enough.'],
    proof=['Compare with the slow version when the wind only drops.', 'Compare with the slow version when the wind only rises.', 'Look at the chart and see if it’s smooth.'],
    why='When the wind only drops, nobody gets beaten and values leave only by getting too old. That’s the part that’s easy to get wrong. When it rises, any code looks right.', tip='Choose the test input that uses the risky line.'),
  fix=dict(say='Done, with a queue of values that can still win. 5 or 60 minutes, it takes 20 ms. Rising wind matches perfectly!',
    code=['def highs(wind, k):', '  queue, out = deque(), []', '  for i, speed in enumerate(wind):', '    while queue and wind[queue[-1]] <= speed:', '      queue.pop()', '    queue.append(i)', '    if queue[0] < i - k:', '      queue.popleft()', '    if i >= k - 1:', '      out.append(wind[queue[0]])', '  return out'],
    ok=False, why='Old values leave one step late. With k = 2 and 9, 5, 3 it says 9, 9, not 9, 5. It needs <= i - k. The agent tested rising wind, where this line never runs.'))

import itertools
from collections import deque
ENV = {'deque': deque}
GOOD = [x.replace('< i - k', '<= i - k') for x in P['fix']['code']]
def healthy(e): return all(e['highs'](list(t), k) == [max(t[i:i + k]) for i in range(len(t) - k + 1)] for n in range(1, 7) for t in itertools.product((1, 2, 3), repeat=n) for k in range(1, n + 1))
def hand(): c = P['hands']['c']; return [i for i in range(4) if c[i] <= c[4]]
def slow(k): return (10000 - k + 1) * k
def fast(k): return 20000
