"""Highest value in every window"""
P = dict(kind='case', more=['cp-algorithms: Minimum queue', 'https://cp-algorithms.com/data_structures/stack_queue_modification.html'], topic='Sliding window', title='The high of the hour', hook='A smooth line on the chart. A rough time for the server.',
  takeaway=dict(say='Forget what can never matter again.', why='A smaller, older value can’t win anymore, so there’s no reason to keep it. The fastest work is on data you’ve proved you don’t need. The proof is the important part: be sure before you drop it.', where='Old versions in databases, price alerts, routing, and undo steps that nobody can reach.'),
  idea=['Totals are easy to slide: add one, subtract one. A maximum isn’t. When the highest value leaves the window, who’s next? You’d have to look through all of it.',
        'Unless you kept only the values that could still win. If a new one is bigger than an older one, the older one is finished: it’s smaller, and it leaves first.'],
  cue='you need the highest or lowest value in every window',
  viz=[dict(c=[4, 2, 5, 1, 3, 2], m='aa....', t='4, then 2. The 2 could win once the 4 has left, so keep both.'),
       dict(c=[4, 2, 5, 1, 3, 2], m='dda...', t='Here comes 5. It beats both of them and stays longer. Drop them.'),
       dict(c=[4, 2, 5, 1, 3, 2], m='ddgdg.', t='1 waits behind 5 until 3 beats it. What’s left always goes down, and the first is the highest.')],
  symptom=dict(say='The weather chart draws a line for the highest wind in the last few minutes. With a longer window, the whole page stutters.',
    bars=[['5 minutes', '0.1 s', 0.1], ['15 minutes', '0.3 s', 0.3], ['60 minutes', '1.2 s', 1.2]], after=['20 ms', '20 ms', '20 ms']),
  cost=dict(q='You double the window to 120 minutes, and the chart gets twice the points. How long now?', o=['2.4 s', '4.8 s', '9.6 s', '19.2 s'], a=1,
    why='The time grows with the window, and every point needs its own search: O(n × k). Double both and it’s 2 × 2, so 4 × 1.2.'),
  hands=dict(q='The chart shows the highest recent value. A 7 comes in. Which older values can never be the highest again?',
    say='Old values leave from the left, so the 7 will stay longer than all the others.', row='Wind speeds, the oldest on the left',
    c=[8, 3, 5, 6, 7], open=4, a=[1, 2, 3], drop=True, on='Drop', off='Keep',
    hint=['Compare each one with the 7. Which are lower, and also leave sooner?', 'The 8 is still the highest, so it stays. What about the others?'],
    why='3, 5 and 6 are smaller than 7, and they leave before it does. They can’t win anymore. The 8 still rules until it leaves, and then it’s the 7’s turn.'),
  race=dict(n=[5, 15, 60, 240], of='points in the window, 10,000 on the chart', unit='looks', slow='Search the window', fast='Keep the contenders'),
  steer=dict(idea=['Keep a queue of values that can still win. A new one removes the smaller ones before it.', 'Keep the highest value and the second highest. When one leaves, use the other.', 'Keep the window sorted, and put each new value in its place.'],
    budget=['O(n) time in total. Each value goes in once and comes out once.', 'O(n log k) time in total. Keep the window in a heap.', 'O(n × k) time, but only when the highest value leaves.'],
    proof=['Compare with the slow version when the wind only drops.', 'Compare with the slow version when the wind only rises.', 'Compare with the slow version when the wind doesn’t change.'],
    why='Two values run out once both have left. On rising or steady wind, each new value beats the old ones, so nothing gets too old. Only dropping wind tests that part.', tip='Choose the test input that uses the risky line.'),
  recall=dict(q='You track the highest value in a window, and a bigger one arrives. What can you forget?', o=['Every smaller value before it', 'The value that was highest', 'Nothing until a value leaves'],
    why='Smaller values that came earlier also leave earlier, so they can never be the highest again.'),
  fix=dict(say='Done, with a queue of values that can still win. 5 or 60 minutes, it takes 20 ms, and a morning of rising wind matches the slow version.',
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
