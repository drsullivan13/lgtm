"""A cache with a limit: drop the least recently used"""
P = dict(kind='case', topic='Hashing', title='It never forgets', hook='The map got faster every day. Then the phone gave up.', system=True, more=['Python: OrderedDict, with an LRU cache', 'https://docs.python.org/3/library/collections.html#collections.OrderedDict'],
  takeaway=dict(say='Speed is bought with memory, so set a budget.', why='A cache isn’t free. Without a limit, it trades a slow app for one that crashes. Decide how much it may use and what goes first when it’s full. Then a busy day costs the same as a quiet one.', where='Browsers, image loaders, databases, content networks and connection pools.'),
  idea=['A cache keeps answers so you don’t have to work them out again. That’s a trade: memory for time. Without a limit, it’s a trade you lose in the end. So set a limit, and choose what to throw out.',
        'A good guess: what you haven’t used for the longest time, you won’t miss. Keep the entries in order of use. When one is used, move it to the back. When it’s full, drop the one at the front.'],
  cue='you keep results to save time, and there’s no end to them',
  viz=[dict(c=['A', 'B', 'C'], m='...', t='Room for three map tiles. A is at the front: not used for the longest time.'),
       dict(c=['B', 'C', 'A'], m='..g', t='You look at A again. It moves to the back, so now B is at the front.'),
       dict(c=['C', 'A', 'D'], m='..a', t='D is new and there’s no room. The front goes, and that’s B, not A.')],
  symptom=dict(say='A map app keeps every tile it has ever shown, so that it never loads one twice. Each tile is 50 KB. On long trips, the phone closes the app.',
    bars=[['After 1 hour', '150 MB', 150], ['After 2 hours', '300 MB', 300], ['After 4 hours', '600 MB', 600]], after=['50 MB', '50 MB', '50 MB']),
  cost=dict(q='You set the limit at 50 MB. How many tiles does the app remember, and how much driving is that?', o=['100 tiles, about 2 minutes', '1,000 tiles, about 20 minutes', '1,000 tiles, about 2 hours', '10,000 tiles, about 3 hours'], a=1, pick=True,
    why='50 MB is 1,000 tiles of 50 KB. It collects 150 MB an hour, so 50 MB is a third of an hour. That’s enough: nobody scrolls back to where they were this morning.'),
  hands=dict(q='The app has room for three tiles. You look at A, B, C, A, D, E. Which three does it still have?',
    say='When a new tile doesn’t fit, the app drops the one you haven’t looked at for the longest time.', row='Map tiles',
    c=['A', 'B', 'C', 'D', 'E'], a=[0, 3, 4], on='Kept', off='Gone',
    hint=['Go one by one. When D comes in, which of A, B and C did you look at the longest time ago?', 'D pushes out B, because you looked at A again. Now E comes in.'],
    why='D pushes out B, since A was used again after it. Then E pushes out C. If you dropped the one that came in first, A would be gone already, right after you used it.'),
  race=dict(n=[1000, 10000, 100000, 1000000], of='different tiles seen', unit='tiles kept', slow='Keep every tile', fast='Keep the last 1,000'),
  steer=dict(idea=['Keep the tiles in order of use. A use moves one to the back, and the front gets dropped.', 'Keep a count of uses for each tile. When it’s full, drop the one with the lowest count.', 'Keep all the tiles until the memory is low, then empty the cache and start from zero.'],
    budget=['O(1) time for each use and each drop, and memory for 1,000 tiles.', 'O(1) time for each use, O(n) for each drop, and memory for 1,000 tiles.', 'O(1) time for each use, and memory for as many tiles as the phone allows.'],
    proof=['Fill it up, use the oldest tile again, and add one more. The oldest should survive.', 'Look at 5,000 different tiles, one by one. The memory should stay at 50 MB.', 'Look at the same tile 100 times. It should only be loaded once, the first time.'],
    why='With counts, the tiles around your home stay forever, and new ones get dropped at once. Emptying it all makes the whole map load again. A steady size shows there’s a limit, not that it drops the right tile.', tip='When an agent adds a cache, ask how big it gets and what gets dropped.'),
  recall=dict(q='Your cache is full. What’s usually the best thing to drop?', o=['What hasn’t been used for the longest time', 'What was put in before everything else', 'What takes up the most room in memory'],
    why='If you used it just now, you’ll probably use it again soon, even if it’s been there from the start.'),
  fix=dict(say='Done. The cache holds 1,000 tiles, in order of use, and drops the oldest one when it’s full. Memory stays at 50 MB.',
    code=['tiles = OrderedDict()', 'def get(spot):', '  if spot in tiles:', '    tiles.move_to_end(spot)', '    return tiles[spot]', '  tile = load(spot)', '  tiles[spot] = tile', '  if len(tiles) > LIMIT:', '    tiles.popitem(last=False)', '  return tile'],
    ok=True, why='A use moves the tile to the back, and last=False drops from the front. popitem() on its own drops the newest, so that’s worth a second look. The tile is returned even if it’s dropped later. Ship it.'))

from collections import OrderedDict
ENV = {'OrderedDict': OrderedDict, 'LIMIT': 3}
def healthy(e):
    import random
    r = random.Random(3)
    for _ in range(100):
        e['tiles'].clear(); used, loads, e['load'] = [], [], lambda s: loads.append(s) or s * 2
        for _ in range(40):
            s = r.randrange(6); had, before = s in used, len(loads)
            if e['get'](s) != s * 2 or (len(loads) == before) is not had: return False
            used = ([x for x in used if x != s] + [s])[-3:]
            if list(e['tiles']) != used: return False
    return True
def hand():
    used = []
    for s in 'ABCADE': used = ([x for x in used if x != s] + [s])[-3:]
    return ['ABCDE'.index(s) for s in sorted(used)]
def slow(n): return n
def fast(n): return min(n, 1000)
