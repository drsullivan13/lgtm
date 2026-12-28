"""What belongs in a cache key"""
P = dict(kind='case', topic='Hashing', title='The cache that never hits', hook='We added a cache. The bill didn’t notice.', system=True,
  takeaway=dict(say='Measure if it helps, not if it’s there.', why='The cache existed, ran without errors and did nothing. “We added it” isn’t a result. Pick the number that should change before you build, and look at it after you ship.', where='Hit rates, database indexes nobody uses, alerts nobody reads, and new features.'),
  idea=['A cache only helps if the same question comes back with the same key. If the key holds something that’s always new, like a time or an ID, every question looks new too, and you pay each time.',
        'So the key should hold everything that changes the answer, and nothing else. One thing too many, and it never hits. One too few is worse: somebody gets the answer to a different question.'],
  cue='you save answers and want to use them again',
  viz=[dict(c=['pizza', '9:01', 'en'], m='.d.', t='A search for “pizza” at 9:01, in English. The time doesn’t change the answer.'),
       dict(c=['pizza', '9:02', 'en'], m='.d.', t='Another person, a minute later. With the time in the key, it’s a miss.'),
       dict(c=['pizza', 'en'], m='gg', t='Leave the time out, and it’s a hit. The language stays: it does change the answer.')],
  symptom=dict(say='A recipe site pays for every search. Its cache uses the whole request as the key, even its ID and the time. The bars show how often it hits.',
    bars=[['Search', '2%', 2], ['Popular recipes', '3%', 3], ['Home page', '96%', 96]], after=['71%', '88%', '96%']),
  cost=dict(q='At 2% hits you pay for 98,000 of 100,000 searches. How many at 71%?', o=['29,000', '51,000', '69,000', '71,000'], a=0,
    why='You pay for what misses: 100 − 71 is 29%. That’s less than a third of today’s bill. Going from 90 to 95% would sound small, and still cut the bill in half.'),
  hands=dict(q='The app saves search results to use them again. Which parts of a search decide what the results are?',
    say='Everyone gets the same recipes. For each part, ask: if only this changed, would other recipes come up?', row='What the app knows about each search',
    c=['text', 'time', 'language', 'user ID', 'page', 'browser'], a=[0, 2, 4], on='In', off='Out',
    hint=['Would you see other recipes in another browser? If not, it doesn’t matter here.', 'Three parts matter: what you type, and two more that change what’s on the screen.'],
    why='The text, the language and the page change what you see. Everyone gets the same recipes, so the user doesn’t matter here. If the results were personal, leaving out the user would be a leak.'),
  race=dict(n=[100, 1000, 10000, 100000], of='searches, for 20 different things', unit='searches you pay for', slow='Whole request as the key', fast='Only what matters'),
  steer=dict(idea=['Build the key from what changes the results: the text, the language and the page.', 'Keep the whole request as the key, and give the cache ten times more memory.', 'Build the key from the text alone, since that’s what people really search for.'],
    budget=['Pay once for each different search, and look the others up in O(1).', 'Pay once for each different visitor, and look the others up in O(1).', 'Pay for every search, but in the background, so that nobody has to wait.'],
    proof=['Search twice with each part changed, one at a time. See which ones hit.', 'Search for the 20 most popular words twice. The second time should all hit.', 'Watch the hit rate for a day. It should go from 2% to more than 70%.'],
    why='More memory just stores more things that nobody asks for again. With the text alone, page 2 shows page 1. And a high hit rate looks great even when half of the hits are wrong, so change one part at a time.', tip='Ask your agent to list what’s in the cache key, and why each part is there.'),
  recall=dict(q='What belongs in a cache key?', o=['Everything that changes the answer, and no more', 'Everything the request has, just to be safe', 'As little as possible, so that it hits more'],
    why='Too much, and it never hits. Too little, and people get someone else’s answer.'),
  fix=dict(say='Done. No more time or ID in the key, and “Pizza ” and “pizza” now share one. The hit rate went from 2 to 83%.',
    code=['def search(request):', '  text = request["text"].strip().lower()', '  key = (text, request["page"])', '  if key not in cache:', '    cache[key] = find(text, request["lang"],', '                      request["page"])', '  return cache[key]'],
    ok=False, why='The language is gone from the key, but find still uses it. The first person to search for “pasta” decides which language everyone gets. The hit rate looks better than expected, and that should make you suspicious.'))

GOOD = [x.replace('(text, request["page"])', '(text, request["lang"], request["page"])') for x in P['fix']['code']]
def healthy(e):
    import itertools
    e['cache'], paid = {}, []
    def find(text, lang, page): paid.append(1); return text, lang, page
    e['find'] = find
    asks = list(itertools.product(('pizza', ' Pizza', 'pasta'), ('en', 'fr'), (1, 2)))
    for i, (t, l, p) in enumerate(asks * 2):
        if e['search']({'text': t, 'lang': l, 'page': p, 'id': i, 'time': i}) != (t.strip().lower(), l, p): return False
    return len(paid) == 8
def claim(bad, good):
    for e in (bad, good): e['cache'], e['find'] = {}, lambda *a: a[1]
    ask = lambda e: [e['search']({'text': 'pasta', 'lang': l, 'page': 1}) for l in ('en', 'fr')]
    return ask(bad) == ['en', 'en'] and ask(good) == ['en', 'fr']
def hand(): return [i for i, x in enumerate(P['hands']['c']) if x in ('text', 'language', 'page')]
def slow(n): return n
def fast(n): return 20
