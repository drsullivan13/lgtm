"""Chairs for the party"""
P = dict(
  topic='Heaps', title='Chairs for the party', hook='Guests come and go. How many seats do you need?',
  takeaway=dict(say='Size things for the peak, not for the total.', why='A hundred guests don’t need a hundred chairs if they don’t all come at once. What matters is how many are there at the same time. That number is often much smaller, and much cheaper.', where='Servers, database connections, meeting rooms, licenses and delivery drivers.'),
  idea=['Go through guests in the order they arrive. When one walks in, the only seat worth checking is the one that frees up first. If that guest has left, reuse the chair. If not, nobody else has left either.',
        'A heap keeps the earliest leaving time on top, so that check is instant. The number of chairs only grows when every seat is taken.'],
  cue='you keep asking which one finishes first',
  viz=[dict(c=['7–9', '8–11', '9–10'], m='a..', t='The first guest needs a chair. It’s free again at 9.'),
       dict(c=['7–9', '8–11', '9–10'], m='aa.', t='At 8 that chair is still taken, so add a second.'),
       dict(c=['7–9', '8–11', '9–10'], m='gag', t='At 9 the first chair is free. Two chairs are enough.')],
  task='Each guest is (arrive, leave). Return the fewest chairs. A chair can be reused the moment someone leaves.',
  code=[[0, 'def chairs(guests):'], [1, 'ends = []'], [1, 0], [2, 1], [3, 2], [2, 3], [3, 4], [1, 'return len(ends)']],
  tiles=['for arrive, leave in sorted(guests):', 'if ends and ends[0] <= arrive:', 'heapreplace(ends, leave)', 'else:', 'heappush(ends, leave)',
         'for arrive, leave in guests:', 'if ends and ends[-1] <= arrive:', 'heappush(ends, arrive)'],
  no=['Seats people in the order they replied, not the order they arrive.', 'Looks at the last item in the heap, which isn’t the earliest.', 'Frees the chair the moment they sit down.'],
  cost=dict(q='There are n guests. How does it scale?', o=['O(n)', 'O(n log n)', 'O(n²)', 'O(2ⁿ)'], a=1, why='Sorting is O(n log n), and each guest does at most one O(log n) heap step.'),
  race=dict(n=[10, 100, 1000, 10000], of='guests', unit='seats checked', slow='Ask every chair', fast='Check the earliest'),
  steer=dict(say='Happy New Year! The yearly report is ready. It covers everything from January 1 to December 31.', code=['start = datetime(2026, 1, 1)', 'end = datetime(2026, 12, 31)', 'rows = db.orders(after=start, before=end)', 'total = sum(r.amount for r in rows)', 'print(f"2026 total: {total}")'],
    q='The total is a little low. Tap the line at fault.', a=1, why='That date means midnight at the start of December 31, so the whole last day is missing. Use January 1, 2027 and keep everything before it.',
    tip='For any date range, ask what happens at each end.'))

import heapq
ENV = {'heapreplace': heapq.heapreplace, 'heappush': heapq.heappush}

def test(e):
    def slow(gs): return max((sum(a <= t < b for a, b in gs) for t, _ in gs), default=0)
    return all(e['chairs'](gs) == slow(gs) for gs in ([], [(7, 9), (8, 11), (9, 10)], [(9, 10), (1, 9), (2, 9)], [(1, 5), (2, 3), (3, 4), (4, 6)], [(1, 2), (2, 3)], [(3, 9), (1, 4), (2, 8), (4, 5), (5, 6)], [(1, 10), (2, 4), (3, 12), (5, 7), (6, 11), (8, 9)], [(5, 6), (1, 2), (1, 9)]))

def slow(n): return sum(min(i, n // 4) for i in range(n))
def fast(n): return n
