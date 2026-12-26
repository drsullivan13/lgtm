"""Best stretch of k days"""
P = dict(kind='case', topic='Sliding window', title='The best month', hook='The step counter crawls when you look at a whole year.',
  idea=['Think of a train window. As the train rolls on, one tree leaves on the left and one appears on the right. Everything in the middle is the same view, moved over.',
        'A window with a fixed length works like that. To get the new total, you don’t add everything up again. You fix the two ends.'],
  cue='you need a total or an average for every stretch of the same length',
  viz=[dict(c=[2, 5, 1, 4, 3, 6], m='aaa...', t='Three days: 2 + 5 + 1 is 8.'),
       dict(c=[2, 5, 1, 4, 3, 6], m='dggg..', t='Slide one day. The 5 and the 1 are still there. Only the ends changed.'),
       dict(c=[2, 5, 1, 4, 3, 6], m='ddd.gg', t='Whatever the length, each slide touches two numbers.')],
  symptom=dict(say='“Best stretch” finds your highest step total for any number of days in a row. A best week is quick. A best year isn’t.',
    bars=[['30 days', '0.3 s', 0.3], ['90 days', '0.9 s', 0.9], ['360 days', '3.6 s', 3.6]], after=['10 ms', '10 ms', '10 ms']),
  cost=dict(q='A stretch 3 times longer takes 3 times as long. So does a history 3 times longer. With n days of history and a stretch of k, how does it scale?', o=['O(k)', 'O(n + k)', 'O(n × k)', 'O(n²)'], a=2,
    why='It adds up k days from scratch, and does that at every one of the n starting points.'),
  hands=dict(q='The window slides by one day. Which days do you need for the new total?', say='Days 1 to 4 added up to 20. Now you want days 2 to 5. Use the 20, and tap only the days you need.',
    c=[6, 3, 7, 4, 5], a=[0, 4], on='Use', off='Skip',
    why='Take away the 6 that left and add the 5 that came in: 20 − 6 + 5 is 19. The middle didn’t change, so you never add it up again. That’s true for 4 days or 400.'),
  race=dict(n=[7, 30, 90, 360], of='days in the stretch, 10 years of steps', unit='additions', slow='Add it all up', fast='Fix the ends'),
  steer=dict(idea=['Keep a running total. Add the day that enters, subtract the day that leaves.', 'Add up each stretch, but skip days with zero steps.', 'Save the total for every start and every length.'],
    budget=['O(n) time, O(1) space. The length of the stretch shouldn’t matter.', 'O(n × k) time, spread over several threads.', 'O(1) time. Only look at the latest stretch.'],
    proof=['Time stretches of 30 and 360 days. They should take the same time.', 'Time a stretch of 7 days.', 'Check that the page loads.'],
    why='Threads would split the waste without removing it. And a 7-day test was always quick, so it proves nothing.', tip='Ask for proof at the size that used to hurt.'),
  fix=dict(say='Done. It keeps a running total now. 30 days and 360 days both take 10 ms.',
    code=['def best_stretch(steps, k):', '  total = sum(steps[:k])', '  best = total', '  for i in range(k, len(steps)):', '    total += steps[i] - steps[i - k]', '    best = max(best, total)', '  return best'],
    ok=True, why='The ends are right: day i comes in, day i − k goes out. It also counts the first stretch, which is easy to forget. Ship it.'))

def healthy(e): return all(e['best_stretch'](s, k) == max(sum(s[i:i + k]) for i in range(len(s) - k + 1)) for s in ([6, 3, 7, 4, 5], [9, 1, 1], [1, 2, 9], [4]) for k in range(1, len(s) + 1))
def hand(): a, b = {0, 1, 2, 3}, {1, 2, 3, 4}; return sorted(a ^ b)
def slow(k): return (3650 - k + 1) * k
def fast(k): return k + 2 * (3650 - k)
