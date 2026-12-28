"""Count what happened in the last minute"""
P = dict(kind='case', more=['Cloudflare: How we built rate limiting', 'https://blog.cloudflare.com/counting-things-a-lot-of-different-things/'], topic='Sliding window', title='The last 60 seconds', hook='Restart it, and it’s fine. Until lunch.', system=True,
  takeaway=dict(say='Everything you store needs a plan for leaving.', why='Memory that only grows works in every demo and fails in production. For each thing you keep, decide when it stops being useful, and let it go right there. That’s part of the design, not a cleanup for later.', where='Sessions, logs, caches, queues, event listeners and login limits.'),
  idea=['A window doesn’t need a list that’s finished. It can slide along something that never ends, like time. “The last 60 seconds” is a window whose end is always now.',
        'New things arrive at the back and old ones expire at the front, always in order. That’s a queue. Let the old ones go, and what’s left is your answer.'],
  cue='you count recent things: logins, requests, errors',
  viz=[dict(c=['0 s', '9 s', '31 s', '58 s'], m='aaaa', t='At 59 seconds, all four are recent.'),
       dict(c=['0 s', '9 s', '31 s', '58 s'], m='daaa', t='At 65 seconds, the first is too old. It leaves from the front.'),
       dict(c=['0 s', '9 s', '31 s', '58 s'], m='ddag', t='At 80 seconds, two are left. You never checked the ones at the back.')],
  symptom=dict(say='The login page allows 5 tries a minute. It notes the time of every try, and counts the ones from the last minute. A restart always helps.',
    bars=[['After 1 hour', '40 ms', 40], ['After 6 hours', '240 ms', 240], ['After a day', '960 ms', 960]], after=['1 ms', '1 ms', '1 ms']),
  cost=dict(q='The traffic is flat all day. What does one login cost?', o=['O(1)', 'O(tries in the last minute)', 'O(tries since the restart)', 'O(tries since the restart, squared)'], a=2,
    why='Six times the hours, six times the wait. Every try since the restart is still in the list, and each login walks through all of it. That uses up memory too.'),
  hands=dict(q='It’s now second 70. Which login tries are too old to count, now and forever?',
    say='Only tries from the last 60 seconds count. A try that’s exactly 60 seconds old is too old.', row='When each try happened',
    c=['2 s', '8 s', '10 s', '15 s', '50 s', '65 s'], a=[0, 1, 2], drop=True, on='Forget', off='Keep',
    hint=['Work out the cutoff first: which second was it 60 seconds ago?', '60 seconds ago was second 10. Everything up to then is too old.'],
    why='Everything up to second 10 is too old, and it’ll never be recent again. Time only moves forward, so once something leaves the window it’s gone for good.'),
  race=dict(n=[60, 600, 3600, 86400], of='logins, one each second', unit='tries kept', slow='Keep every try', fast='Keep a minute'),
  steer=dict(idea=['Keep recent tries in a queue. Drop the old ones from the front before you count.', 'Keep one counter per user. Set it back to zero every minute.', 'Keep every try in order, and find the last minute with binary search.'],
    budget=['O(1) time for each login on average, and memory for one minute.', 'O(log n) time for each login, and memory for every try.', 'O(1) time for each login, and one number for each user.'],
    proof=['Replay a full day of logins. Memory should level off.', 'Replay the first minute of the day. Each login should take 1 ms.', 'Try six logins in a row. The sixth should be blocked.'],
    why='A counter that resets lets someone try 5 times at 0:59 and 5 more at 1:00. Binary search is fast, but it still keeps everything. And a leak only shows if you run it for long enough.', tip='If a restart fixes it, ask your agent what keeps growing.'),
  recall=dict(q='A restart fixes it every time. What do you look for first?', o=['Something that keeps growing', 'A query that was always slow', 'A limit that’s set too low'],
    why='A restart empties memory. If that helps, something was filling it: a list, a cache, or connections nobody closed.'),
  fix=dict(say='Done, with one queue per user. I replayed a full day, and memory levels off after the first minute.',
    code=['def allow(user, now):', '  recent = tries[user]', '  while recent and recent[0] <= now - 60:', '    recent.popleft()', '  if len(recent) >= 5:', '    return False', '  recent.append(now)', '  return True'],
    ok=True, why='Old tries leave from the front, and a try at exactly 60 seconds is out. Blocked tries aren’t added, so people get back in after a minute. Ship it.'))

from collections import defaultdict, deque
ENV = {}
def healthy(e):
    import random
    r = random.Random(4)
    for _ in range(200):
        e['tries'], now, let = defaultdict(deque), 0, []
        for _ in range(40):
            now += r.choice((0, 1, 5, 20, 60)); want = sum(t > now - 60 for t in let) < 5
            if e['allow']('a', now) is not want or len(e['tries']['a']) > 5: return False
            if want: let.append(now)
    return True
def hand(): return [i for i, x in enumerate(P['hands']['c']) if int(x.split()[0]) <= 70 - 60]
def slow(n): return n
def fast(n): return min(n, 60)
