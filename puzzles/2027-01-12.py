"""Where a rotated list starts"""
P = dict(kind='case', topic='Binary search', title='The log that ate its tail', hook='It starts on Thursday, ends on Thursday, and skips nothing.',
  takeaway=dict(say='Find the part that’s still in order.', why='The log looked unsorted, but only one spot was off. Data is rarely perfect or a complete mess. Work out exactly what is still guaranteed, and build on that and not on what usually holds.', where='Log files that wrap around, data that’s almost sorted, and events that arrive a bit late.'),
  idea=['To save space, a recorder writes over its oldest lines. So the list is sorted, except for one spot where the newest line is followed by the oldest. You can still halve it.',
        'Compare the middle with the last line. If the middle is newer, the jump is after it, so the oldest line is too. If it’s older, everything from there to the end is in order, and the oldest is there or before.'],
  cue='a list is sorted, except that it starts somewhere in the middle',
  viz=[dict(c=[61, 72, 85, 90, 14, 33, 48], m='...a..a', t='The middle is 90 and the last is 48. Newer, so the jump comes after it.'),
       dict(c=[61, 72, 85, 90, 14, 33, 48], m='dddd.aa', t='33 is older than 48. So from here on it’s in order. Keep 33, drop the 48.'),
       dict(c=[61, 72, 85, 90, 14, 33, 48], m='ddddgad', t='14 is older than 33. Keep it, and it’s the only one left. The oldest is 14.')],
  symptom=dict(say='A security camera writes over its oldest lines when the log is full. To show the log in order, it first reads it all to find the oldest line.',
    bars=[['1 day of lines', '3 s', 3], ['1 week of lines', '21 s', 21], ['4 weeks of lines', '84 s', 84]], after=['10 ms', '12 ms', '14 ms']),
  cost=dict(q='A new camera writes twice as many lines a day, and keeps 8 weeks. How long now?', o=['84 s', '168 s', '252 s', '336 s'], a=3,
    why='7 times the lines take 7 times as long, so it’s O(n). Twice the lines for twice the weeks is four times 84. With halving, it’s only two more looks.'),
  hands=dict(q='You’ve read two lines, 70 and 27. Bigger is newer. Where can the oldest line be?',
    say='The log goes up, drops once to the oldest line, then goes up again. Tap every spot where it could be.', row='The log, with ? for lines you haven’t read',
    names=['', '', '', 'Read', '', '', 'Read'], c=['?', '?', '?', 70, '?', '?', 27], open=3, a=[4, 5, 6], on='Maybe', off='No',
    hint=['From the 70 to the 27 the numbers went down. So where is the drop?', 'The drop comes after the 70. And the 27 could be the oldest line itself.'],
    why='70 is newer than 27, so the jump from newest to oldest is still ahead. Everything up to the 70 is in order and newer than what’s at the end. One look, and four of seven are out.'),
  race=dict(n=[1000, 10000, 100000, 1000000], of='lines', unit='lines read', slow='Read them all', fast='Half each time'),
  steer=dict(idea=['Compare the middle line with the last one. Keep the half that has the jump in it.', 'Compare each line with the next. Stop when the next one is older than this one.', 'Sort the log by time, and then the oldest line is always at the start.'],
    budget=['O(log n) lines read, and nothing written to the disk.', 'O(n) lines read, but only half of them on average.', 'O(n log n) time, but only the first time you open it.'],
    proof=['Try the jump at every spot, and also a log that hasn’t wrapped yet.', 'Try a log from the camera at the office, and compare the first line.', 'Try a log that’s twice as long, and check that it takes one more look.'],
    why='Half of n on average is still O(n). Sorting reads everything too. The jump can be anywhere, so test it everywhere. A log that hasn’t filled up yet has no jump at all, and that’s the one people forget.', tip='Ask your agent to test the state before anything unusual has happened.'),
  recall=dict(q='A sorted list starts somewhere in the middle and wraps. Can you still halve it?', o=['Yes, one half is always in order', 'No, it needs sorting first', 'Only if you know where it starts'],
    why='The jump is in one half, so the other one is in order. Comparing with an end tells you which.'),
  fix=dict(say='Done. It compares the middle with the end of the range. I tested the jump at every spot of a full log.',
    code=['def oldest(log):', '  low, high = 0, len(log) - 1', '  while low < high:', '    mid = (low + high) // 2', '    if log[mid] >= log[0]:', '      low = mid + 1', '    else:', '      high = mid', '  return low'],
    ok=False, why='It compares with the first line, not the last. A new log that hasn’t wrapped is newer than its first line everywhere, so 1, 2, 3 says the oldest is 3. Use > log[high]. The agent only tested full logs.'))

GOOD = [x.replace('>= log[0]', '> log[high]') for x in P['fix']['code']]
def healthy(e): return all(e['oldest']([*range(k, n), *range(k)]) == (n - k) % n for n in range(1, 12) for k in range(n))
def claim(bad, good): return bad['oldest']([1, 2, 3]) == 2 and good['oldest']([1, 2, 3]) == 0 and all(bad['oldest']([*range(k, n), *range(k)]) == n - k for n in range(2, 12) for k in range(1, n))
def hand():
    c = P['hands']['c']; assert c[3] > c[-1]; return [i for i in range(len(c)) if i > 3]
def slow(n): return n
def fast(n): return n.bit_length()
