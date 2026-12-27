"""Merge the meetings"""
P = dict(
  topic='Intervals', title='Merge the meetings', hook='Turn a messy calendar into clean blocks.',
  takeaway=dict(say='Put things in order first, and hard questions get local.', why='Unsorted, any meeting could overlap any other. Sorted, only the neighbor matters. A little work up front can turn “compare with everything” into “compare with the last one”.', where='Calendars, joins in databases, finding duplicates, and merging changes from two people.'),
  idea=['Sort the meetings by start time and each one can only overlap the block you’re building right now. You never have to look further back.',
        'If the next meeting starts before the block ends, stretch the block. If it starts later, begin a new one. Watch for a short meeting inside a long one: it must not pull the end back.'],
  cue='ranges can overlap and you want the combined result',
  viz=[dict(c=['1–4', '9–11', '2–3', '4–6'], m='....', t='Four meetings, in the order they were booked.'),
       dict(c=['1–4', '2–3', '4–6', '9–11'], m='aa..', t='Sorted by start. 2–3 sits inside 1–4, so the end stays at 4.'),
       dict(c=['1–4', '2–3', '4–6', '9–11'], m='gggg', t='4–6 touches the block, so it grows to 1–6. 9–11 starts a new one.')],
  task='Merge meetings that overlap or touch. Each one is [start, end], and there is at least one.',
  code=[[0, 'def merge(meetings):'], [1, 0], [1, 1], [1, 'for start, end in meetings[1:]:'], [2, 2], [3, 3], [2, 'else:'], [3, 4], [1, 'return out']],
  tiles=['meetings.sort()', 'out = [meetings[0]]', 'if start <= out[-1][1]:', 'out[-1][1] = max(out[-1][1], end)', 'out.append([start, end])',
         'meetings.sort(key=lambda m: m[1])', 'out[-1][1] = end', 'if start < out[-1][1]:'],
  no=['Sorted by end, a long meeting can arrive after the ones inside it.', 'A short meeting inside a long one cuts the block short.', 'Leaves two blocks where one ends and the next begins.'],
  cost=dict(q='There are n meetings. How does the merge scale?', o=['O(log n)', 'O(n)', 'O(n log n)', 'O(n²)'], a=2, why='The pass over the meetings is O(n), but the sort before it is O(n log n), and the bigger part wins.'),
  race=dict(n=[10, 100, 1000, 10000], of='meetings', unit='comparisons', slow='Compare every pair', fast='Sort, then one pass'),
  steer=dict(say='I added the calendar merge and wrote a test: [1, 3] and [2, 5] become [1, 5]. It passes.', q='Which extra test is most likely to catch a bug?',
    o=['[1, 3] and [2, 6]', '[1, 9] and [2, 5]', '[2, 5] and [3, 7]', '[1, 4] and [3, 5]'], a=1, why='The other three are the same case with new numbers. A meeting inside another one is a different shape, and it’s where end gets overwritten.',
    tip='Ask for tests with a new shape, not new numbers.'))

def test(e):
    def slow(ms):
        out = []
        for s, t in sorted(ms):
            if out and s <= out[-1][1]: out[-1][1] = max(out[-1][1], t)
            else: out.append([s, t])
        return out
    return all(e['merge']([m[:] for m in ms]) == slow(ms) for ms in ([[1, 4], [9, 11], [2, 3], [4, 6]], [[1, 10], [2, 3]], [[5, 6], [1, 2]], [[1, 2], [2, 3]], [[3, 4]], [[1, 9], [2, 3], [4, 5], [10, 12]], [[4, 8], [1, 5], [7, 9]]))

def slow(n): return n * (n - 1) // 2
def fast(n):
    import functools, random
    count = [0]
    def cmp(a, b): count[0] += 1; return a - b
    sorted(random.Random(n).sample(range(n * 9), n), key=functools.cmp_to_key(cmp))
    return count[0] + n - 1
