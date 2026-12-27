"""Longest stretch without a repeat"""
P = dict(kind='case', topic='Sliding window', title='The endless mix', hook='The music app hangs on big playlists. Find out why.',
  takeaway=dict(say='Don’t throw away work you’ve already done.', why='Starting over at each song repeats almost everything you just did. A window keeps what’s still true and changes only the two ends. Before you make code faster, look for the work it does twice.', where='Autocomplete, streaming, builds that only redo what changed, and pages that redraw one part.'),
  idea=['Some questions are about a stretch of a list: the longest, the shortest, the best. The slow way is to try every starting point and walk forward again each time.',
        'A sliding window never starts over. The end moves forward to take in the next item. When something breaks the rule, the start moves forward until the rule holds again. Neither one ever goes back.'],
  cue='you need the longest stretch that keeps a rule',
  viz=[dict(c=['1', '2', '3', '4', '5', '6'], m='aaa...', t='The window covers items 1 to 3, and the rule holds.'),
       dict(c=['1', '2', '3', '4', '5', '6'], m='aaaa..', t='Take in item 4. Say it clashes with item 2.'),
       dict(c=['1', '2', '3', '4', '5', '6'], m='ddaa..', t='Move the start past item 2. Item 3 was already checked, so nothing is redone.')],
  symptom=dict(say='“Longest mix” finds the longest stretch of a playlist where no artist repeats. People with huge playlists say the app freezes.',
    bars=[['2,000 songs', '0.5 s', 0.5], ['4,000 songs', '2 s', 2], ['8,000 songs', '8 s', 8]], after=['1 ms', '2 ms', '4 ms']),
  cost=dict(q='Each time the playlist doubles, the wait gets four times longer. How does the code scale?', o=['O(log n)', 'O(n)', 'O(n log n)', 'O(n²)'], a=3,
    why='Twice the songs, four times the work: that’s n × n. It starts over at every song and walks forward again. At 80,000 songs the wait would be over 13 minutes.'),
  hands=dict(q='Bo comes up again. Which songs have to leave the mix so Bo can join?', say='The mix so far is Ana, Bo, Cy, Di. Tap every song that has to go.',
    c=['Ana', 'Bo', 'Cy', 'Di', 'Bo'], open=4, a=[0, 1], drop=True, on='Out', off='Stays',
    why='The old Bo has to go, and so does everything before it, because a mix has no gaps. Cy and Di stay, and you never look at them again. The start only ever moves forward.'),
  race=dict(n=[100, 1000, 10000, 80000], of='songs, no repeats', unit='songs visited', slow='Start over', fast='Slide'),
  steer=dict(idea=['Keep one window. When an artist repeats, move its start past the old one.', 'Keep one window. When an artist repeats, start a new one at that song.', 'Check a stretch from every song, but stop at the first repeat.'],
    budget=['O(n) time, O(n) space. Remember where you last saw each artist.', 'O(n) time, O(1) space. Remember only the artist of the song before this one.', 'O(n²) time, O(n) space. Remember the artists of each stretch.'],
    proof=['Time 4,000 and 8,000 songs. The time should double, not go up four times.', 'Time 4,000 songs before and after. It should be at least twice as fast.', 'Time 8,000 songs. The app should answer in less than one second.'],
    why='You worked out the idea, so the agent only has to type it. A time and space budget is something you can check. One fast run isn’t proof of how it grows.', tip='Give your agent the idea and the budget, not only the goal.'),
  recall=dict(q='A window hits an artist it already has. Where does the start go?', o=['Past the older copy, and never back', 'Past the older copy, even if that’s behind it', 'To the new song, so nothing repeats'],
    why='The start only moves forward. If the older copy has already left the window, the start stays put.'),
  fix=dict(say='Done, with one sliding window. 4,000 songs take 2 ms and 8,000 take 4 ms, so it doubles like you asked.',
    code=['def longest_mix(songs):', '  last, start, best = {}, 0, 0', '  for i, song in enumerate(songs):', '    if song.artist in last:', '      start = last[song.artist] + 1', '    last[song.artist] = i', '    best = max(best, i - start + 1)', '  return best'],
    ok=False, why='It’s fast, but the start can move backward. Try Ana, Bo, Bo, Ana: the last Ana drags the start back to the first Bo, and Bo plays twice. It needs max(start, last[song.artist] + 1).'))

import itertools
from types import SimpleNamespace as Obj
GOOD = [x.replace('last[song.artist] + 1', 'max(start, last[song.artist] + 1)') for x in P['fix']['code']]

def best(t): return max((j - i for i in range(len(t)) for j in range(i + 1, len(t) + 1) if len(set(t[i:j])) == j - i), default=0)
def healthy(e): return all(e['longest_mix']([Obj(artist=a) for a in t]) == best(t) for n in range(6) for t in itertools.product('ABC', repeat=n))
def hand(): return [i for i in range(4) if i <= ['Ana', 'Bo', 'Cy', 'Di'].index('Bo')]
def slow(n): return n * (n + 1) // 2
def fast(n): return n
