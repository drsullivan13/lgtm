"""The k closest values in a sorted list"""
P = dict(kind='case', topic='Binary search', title='Songs for your pace', hook='You run at 162 steps a minute. The app plays a ballad.',
  takeaway=dict(say='Change what you search for.', why='Looking for five songs is messy. Looking for one starting point is a yes or no question. When a problem feels tangled, try to describe the answer with fewer unknowns before you write any code.', where='Pages of results, map tiles, time slots for bookings, and choosing where to split a file.'),
  idea=['You want the five songs closest to your pace. The songs are sorted by beat, so the five are always next to each other. The only question is where that stretch starts.',
        'So don’t search for a song. Search for the start. Compare the first song in the stretch with the one right after it. If the one after is closer to your pace, the stretch starts too early. That’s a yes or no, so you can halve.'],
  cue='you want the few closest to a value, and the list is sorted',
  viz=[dict(c=[90, 100, 110, 125, 130, 160], m='.aaa.a', p={1: 'first', 4: 'next'}, t='Three closest to 128. Try a start at 100. 130 is right after, and it’s closer.'),
       dict(c=[90, 100, 110, 125, 130, 160], m='dd.aaa', t='So no stretch with the 100 in it can win. Starts at 110 and 125 are left.'),
       dict(c=[90, 100, 110, 125, 130, 160], m='ddgggd', t='Try 110. 160 is right after it, and it’s further away. So start at 110.')],
  symptom=dict(say='A running app picks the songs closest to your pace. Each time you speed up or slow down, it sorts all the songs by how close they are.',
    bars=[['10,000 songs', '13 ms', 13], ['100,000 songs', '170 ms', 170], ['1,000,000 songs', '2 s', 2000]], after=['1 ms', '1 ms', '1 ms']),
  cost=dict(q='Ten times the songs, a bit more than ten times the wait. What’s the pattern?', o=['O(log n)', 'O(n)', 'O(n log n)', 'O(n²)'], a=2,
    why='O(n) would be 130 and 1,300 ms, and O(n²) would be 1,300 ms already at 100,000. A bit more than ten times is what sorting costs. And the list was sorted by beat to begin with.'),
  hands=dict(q='Your pace is 140 steps a minute. Tap the three nearest songs.',
    say='Nearest means the smallest difference from 140, faster or slower.', row='Beats a minute, the slowest song first',
    c=[120, 128, 135, 141, 150, 158], a=[2, 3, 4], on='Play', off='Skip',
    hint=['Work out how far each song is from 140.', '141 and 135 are in. Which is closer to 140: 128 or 150?'],
    why='Start at 128, and the one right after the stretch is 150. That’s 10 away, and 128 is 12 away, so move on. Start at 135, and next is 158, which is worse. Stop there.'),
  race=dict(n=[1000, 10000, 100000, 1000000], of='songs', unit='looks', slow='Sort by distance', fast='Halve the start'),
  steer=dict(idea=['Halve the possible starts. Compare the first song with the one after the stretch.', 'Find the song closest to the pace, then take the two before it and two after it.', 'Keep the five best songs so far, and check every song against the worst of them.'],
    budget=['O(log n) time, plus the five songs that you give back.', 'O(n) time, which is as good as it gets for a search.', 'O(n log n) time once a run, then O(1) each time you ask.'],
    proof=['Compare with the slow version at every pace, below and above all the songs too.', 'Compare with the slow version at the pace that most people run at, and time it.', 'Check that you always get five songs back, and that all of them are different.'],
    why='Two on each side is wrong if the songs bunch up on one side. Checking every song ignores that they’re sorted. And five different songs can still be the wrong five. The ends of the list are where a stretch falls off.', tip='If the answer is a stretch, search for where it starts.'),
  recall=dict(q='The answer is k neighbors in a sorted list. What do you halve?', o=['The places where they could start', 'The k neighbors themselves', 'The distance to the furthest one'],
    why='Once you know the start, you know them all. And “start later?” is a yes or no question.'),
  fix=dict(say='Done. It halves the starting point and gives back k songs. It matches the slow version at every pace from 60 to 220.',
    code=['def songs_for(beats, pace, k):', '  low, high = 0, len(beats) - k', '  while low < high:', '    mid = (low + high) // 2', '    if pace - beats[mid] > beats[mid + k] - pace:', '      low = mid + 1', '    else:', '      high = mid', '  return beats[low:low + k]'],
    ok=True, why='The start can’t go past len − k, so there are always k songs and mid + k is never off the end. When both are equally far, it keeps the slower song. That’s a choice, not a bug. Ship it.'))

import itertools
def healthy(e):
    return all(e['songs_for'](list(t), p, k) == sorted(sorted(t, key=lambda x: (abs(x - p), x))[:k])
               for n in range(1, 7) for t in itertools.combinations((1, 2, 4, 7, 8, 12, 13), n) for k in range(1, n + 1) for p in range(15))
def hand():
    c = P['hands']['c']; return sorted(sorted(range(6), key=lambda i: abs(c[i] - 140))[:3])
def slow(n): return n * n.bit_length()
def fast(n): return 2 * n.bit_length()
