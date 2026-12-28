"""Best stretch of k days"""
P = dict(kind='case', topic='Sliding window', title='The best month', hook='The step counter crawls when you look at a whole year.',
  takeaway=dict(say='Update the answer. Don’t work it out again.', why='When the input changes a little, the answer usually does too. Add what came in and take away what left. The cost then follows the size of the change, not the size of the data.', where='Moving averages, stock counts, shopping cart totals and search indexes.'),
  idea=['Think of a train window. As the train rolls on, one tree leaves on the left and one appears on the right. Everything in the middle is the same view, moved over.',
        'A window with a fixed length works like that. To get the new total, you don’t add everything up again. You fix the two ends.'],
  cue='you need a total or an average for every stretch of the same length',
  viz=[dict(c=[2, 5, 1, 4, 3, 6], m='aaa...', t='Three days: 2 + 5 + 1 is 8.'),
       dict(c=[2, 5, 1, 4, 3, 6], m='dggg..', t='Slide one day. The 5 and the 1 are still there. Only the ends changed.'),
       dict(c=[2, 5, 1, 4, 3, 6], m='ddd.gg', t='Whatever the length, each slide touches two numbers.')],
  symptom=dict(say='“Best stretch” finds your highest step total for any number of days in a row. A best week is quick. A best year isn’t.',
    bars=[['30 days', '0.3 s', 0.3], ['90 days', '0.9 s', 0.9], ['360 days', '3.6 s', 3.6]], after=['10 ms', '10 ms', '10 ms']),
  cost=dict(q='All three rows search the same 10 years. With n days of history and a stretch of k, how does it scale?', o=['O(n + k)', 'O(n × k)', 'O(n × k × log k)', 'O(n × k²)'], a=1,
    why='The history stays the same and a stretch 3 times longer takes 3 times as long, so it’s k for each start. There are about n starts.'),
  hands=dict(q='You know that days 1 to 4 add up to 20. Which two days turn that into the total of days 2 to 5?',
    say='One day drops out and one comes in. Start from the 20 instead of adding everything up again.', row='Steps each day, in thousands', names=['Day 1', 'Day 2', 'Day 3', 'Day 4', 'Day 5'],
    c=[6, 3, 7, 4, 5], a=[0, 4], on='Use', off='Skip',
    hint=['Days 2, 3 and 4 are in both totals, so they don’t change anything.', 'Day 1 is in the old total only. Which day is in the new one only?'],
    why='Take away the 6 that left and add the 5 that came in: 20 − 6 + 5 is 19. The middle didn’t change, so you never add it up again. That’s true for 4 days or 400.'),
  race=dict(n=[7, 30, 90, 360], of='days in the stretch, 10 years of steps', unit='additions', slow='Add it all up', fast='Fix the ends'),
  steer=dict(idea=['Keep a running total. Add the day that enters, subtract the day that leaves.', 'Keep a running total. Set it back to zero when a stretch ends.', 'Save the total of each stretch, so no stretch is added up twice.'],
    budget=['O(n) time, O(1) space. The length of the stretch shouldn’t matter.', 'O(n × k) time, O(1) space. Share the work over all cores.', 'O(n) time, O(n × k) space. Keep the days of every stretch.'],
    proof=['Time stretches of 30 and 360 days. They should take the same time.', 'Time 10 and 20 years of history. The time should double, not go up four times.', 'Time a stretch of 30 days. It should be faster than before.'],
    why='No stretch comes up twice, so saving totals helps nothing. And the slow version also doubles when the history doubles. Only a longer stretch tells the two apart.', tip='Ask for proof that the old version would fail.'),
  recall=dict(q='A 30-day total slides by one day. How many days do you look at?', o=['Two', 'One', 'Thirty'],
    why='One day leaves and one comes in. The other 29 are already in the total.'),
  fix=dict(say='Done. It keeps a running total now. 30 days and 360 days both take 10 ms.',
    code=['def best_stretch(steps, k):', '  total = sum(steps[:k])', '  best = total', '  for i in range(k, len(steps)):', '    total += steps[i] - steps[i - k]', '    best = max(best, total)', '  return best'],
    ok=True, why='The ends are right: day i comes in, day i − k goes out. It also counts the first stretch, which is easy to forget. Ship it.'))

def healthy(e): return all(e['best_stretch'](s, k) == max(sum(s[i:i + k]) for i in range(len(s) - k + 1)) for s in ([6, 3, 7, 4, 5], [9, 1, 1], [1, 2, 9], [4]) for k in range(1, len(s) + 1))
def hand(): a, b = {0, 1, 2, 3}, {1, 2, 3, 4}; return sorted(a ^ b)
def slow(k): return (3650 - k + 1) * k
def fast(k): return k + 2 * (3650 - k)
