"""Search a file without loading it"""
P = dict(kind='case', topic='Binary search', title='What happened at 3:14?', hook='The answer is in the log. The log is not in the mood.', system=True,
  takeaway=dict(say='Bring the question to the data, not the data to the question.', why='The tool moved gigabytes to look at a few lines. Moving data is often the most expensive thing a program does. Send a small question to where the data lives, and bring back only the answer.', where='Database queries, reading parts of files in the cloud, and jobs that run near the data.'),
  idea=['You don’t need a list in memory to halve it. You only need two things: how many lines there are, and a way to read one of them. A file on a disk can do that.',
        'To get the last line up to a time, look for the first one after it, then step back by one. It’s the same search with a different question.'],
  cue='the data is sorted, but it’s too big to load',
  viz=[dict(c=['?', '?', '?', '3:20', '?', '?', '?'], m='...a...', t='Seven lines on the disk. Read only the middle one. 3:20 is after 3:14.'),
       dict(c=['?', '3:02', '?', '3:20', '?', '?', '?'], m='.a.dddd', t='So go left. 3:02 isn’t after it, so the first one after is further right.'),
       dict(c=['?', '3:02', '3:11', '3:20', '?', '?', '?'], m='ddadddd', t='3:11 isn’t after it either. So the first one after 3:14 is the 3:20.'),
       dict(c=['?', '3:02', '3:11', '3:20', '?', '?', '?'], m='ddgdddd', t='Step back by one: 3:11 was the last thing that happened.')],
  symptom=dict(say='A tool shows the last thing that happened before a crash. It loads the whole log, then looks for the time. Every line has the same length.',
    bars=[['1 GB log', '3 GB', 3], ['2 GB log', '6 GB', 6], ['4 GB log', '12 GB', 12]], after=['1 MB', '1 MB', '1 MB']),
  cost=dict(q='The server has 32 GB of memory, and 8 GB are in use. What’s the biggest log it can open?', o=['5 GB', '6 GB', '7 GB', '8 GB'], a=3,
    why='32 − 8 leaves 24 GB. Every GB of log takes 3 GB of memory, because lines turned into objects are bigger than the text. 24 ÷ 3 is 8. Speed was never the problem.'),
  hands=dict(q='You want the last line up to minute 30. Tap every line you have to read to find it.',
    say='Always read the middle of what’s left. If it’s after minute 30, go left. If not, go right.', row='The minute of each log line',
    c=[5, 12, 18, 26, 30, 37, 44], a=[3, 4, 5], on='Read', off='Skip',
    hint=['Start with the middle of all seven lines. Do you go left or right from there?', '26 isn’t after 30, so go right. Read the middle of those three, and then the one that’s left.'],
    why='26 isn’t after 30, so go right. 37 is after it, so go left. 30 isn’t after 30. So 37 is the first one after it, and 30 is the answer. Four lines never left the disk.'),
  race=dict(n=[1000, 10000, 100000, 1000000], of='lines', unit='lines in memory', slow='Load the whole log', fast='One line at a time'),
  steer=dict(idea=['Read single lines from the disk, and halve the part where the time can be.', 'Load the log in pieces of 100 MB, and stop at the piece that has the time.', 'Load only the time of each line, then search through those in memory.'],
    budget=['O(log n) lines read, and O(1) memory: one line at a time.', 'O(n) lines read, and O(1) memory: one piece at a time.', 'O(log n) time for the search, and O(n) memory for the times.'],
    proof=['Count the lines it reads from a huge log, and try times that fall between two lines.', 'Watch the memory while it opens the log that crashed the server last week.', 'Check that it finds the time of the first line, the last line and one in the middle.'],
    why='Pieces fix the memory, but it still reads up to the whole log. The times alone are smaller, and still grow with it. And real questions are about a time when nothing happened, so test between two lines.', tip='Ask whether the data has to be in memory at all.'),
  recall=dict(q='A sorted file is too big for memory. What do you need to halve it?', o=['Its length, and a way to read one line', 'An index of all the lines in memory', 'A computer with more memory'],
    why='Halving only ever looks at one item at a time. It doesn’t matter where that item is.'),
  fix=dict(say='Done. It reads one line at a time from the disk, 32 at most for a 4 GB log. If nothing happened before the time, it returns None.',
    code=['def last_up_to(count, read, when):', '  low, high = 0, count', '  while low < high:', '    mid = (low + high) // 2', '    if read(mid) > when:', '      high = mid', '    else:', '      low = mid + 1', '  return low - 1 if low else None'],
    ok=True, why='low ends at the first line after the time, or past the end if there’s none. One step back is the last line up to it, and lines at exactly that time count. Before the first line, it’s None. Ship it.'))

from bisect import bisect_right
import itertools
def healthy(e):
    for n in range(7):
        for t in itertools.combinations_with_replacement((1, 3, 4, 6), n):
            for w in range(8):
                reads = []
                got = e['last_up_to'](n, lambda i: reads.append(i) or t[i], w); i = bisect_right(t, w)
                if got != (i - 1 if i else None) or len(reads) > 3: return False
    return True
def hand():
    c = P['hands']['c']; low, high, seen = 0, len(c), []
    while low < high:
        mid = (low + high) // 2; seen.append(mid)
        if c[mid] > 30: high = mid
        else: low = mid + 1
    return sorted(seen)
def slow(n): return n
def fast(n): return 1
