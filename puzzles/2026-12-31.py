"""A cache that never hits"""
P = dict(kind='review',
  topic='Caching', title='The Friday crash', hook='Every few days the server just gives up.',
  idea=['A cache trades memory for time: keep an answer, and hand it back when the same question comes again. “The same question” is decided by the key.',
        'Put too little in the key and people get someone else’s answer. Put too much in and no question ever repeats, so you pay the memory and never save the time.'],
  cue='something is saved so it can be reused',
  viz=[dict(c=['ana', 'ben', 'ana'], m='aag', t='Key: the user. The second visit from ana is a hit.'),
       dict(c=['ana 9:01', 'ben 9:02', 'ana 9:03'], m='aaa', t='Key: the user and the time. Three visits, three misses.'),
       dict(c=['1', '2', '3', '4', '5', '6', '7', '8'], m='aaaaaaaa', t='And each miss stays in memory, forever.')],
  pr=dict(name='Cache profile pages', say='Profiles are cached now, so repeat visits skip the database. I included the time to keep them fresh.',
    code=['CACHE = {}', '', 'def profile(user_id, now):', '  key = (user_id, now)', '  if key in CACHE:', '    return CACHE[key]', '  user = db.user(user_id)', '  page = render(user)', '  CACHE[key] = page', '  return page'],
    q='The server runs out of memory every few days. Tap the line that causes it.', a=3, why='The time is part of the key, so no key ever comes up twice. Every visit adds a page and none is reused.'),
  cost=dict(q='1,000 people each open their profile 100 times. How many pages does the cache hold?', o=['100', '1,000', '100,000', '1 million'], a=2, why='Every visit has its own time, so it gets its own page: 1,000 × 100.'),
  race=dict(n=[100, 1000, 10000, 100000], of='visits from 100 people', unit='pages held', slow='The agent’s version', fast='One per person'),
  steer=dict(wrong=['The key has the time in it, so nothing is ever found again.', 'The cache takes too much memory.', 'Python isn’t freeing the old pages.'],
    change=['Use the user as the key, and replace pages older than 5 minutes.', 'Restart the server every night.', 'Clear the cache when memory runs low.'],
    proof=['Show me the hit rate and the cache size after 10,000 visits.', 'Show me a page that renders.', 'Show me memory right after a restart.'],
    why='A cache that never hits still passes every test, because the pages are right. Only the hit rate gives it away.', tip='For every cache, ask for the hit rate and what makes it stop growing.'),
  fix=dict(say='One page per user now, replaced after 5 minutes. After 10,000 visits from 100 people: 97% hits, 100 pages held.',
    code=['CACHE = {}', '', 'def profile(user_id, now):', '  saved = CACHE.get(user_id)', '  if saved and now - saved.at < 300:', '    return saved.page', '  page = render(db.user(user_id))', '  CACHE[user_id] = Entry(page, at=now)', '  return page'],
    ok=True, why='It holds one page per person, however often they visit, and nobody sees a page older than 5 minutes. The numbers back it up.'))

from types import SimpleNamespace as Obj
ENV = {'Entry': lambda page, at: Obj(page=page, at=at)}

def work(e, n):
    state = {'name': 'old'}
    class DB:
        def user(self, i): return (i, state['name'])
    e.update(db=DB(), render=lambda u: f'{u[0]} {u[1]}'); e['CACHE'].clear()
    for i in range(n): assert e['profile'](i % 100, i) in (f'{i % 100} old',)
    size = len(e['CACHE']); state['name'] = 'new'
    assert e['profile'](5, n + 400) == '5 new'
    return size

def healthy(e): return work(e, 5000) == 100
