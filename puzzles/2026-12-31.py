"""Count what happened in the last minute"""
P = dict(kind='case', topic='Sliding window', title='The last 60 seconds', hook='Restart it, and it’s fine. Until lunch.', system=True,
  idea=['A window doesn’t need a list that’s finished. It can slide along something that never ends, like time. “The last 60 seconds” is a window whose end is always now.',
        'New things arrive at the back and old ones expire at the front, always in order. That’s a queue. Let the old ones go, and what’s left is your answer.'],
  cue='you count recent things: logins, requests, errors',
  viz=[dict(c=['0 s', '9 s', '31 s', '58 s'], m='aaaa', t='At 59 seconds, all four are recent.'),
       dict(c=['0 s', '9 s', '31 s', '58 s'], m='daaa', t='At 65 seconds, the first is too old. It leaves from the front.'),
       dict(c=['0 s', '9 s', '31 s', '58 s'], m='ddag', t='At 80 seconds, two are left. You never checked the ones at the back.')],
  symptom=dict(say='The login page allows 5 tries a minute. It notes the time of every try, and counts the ones from the last minute. A restart always helps.',
    bars=[['After 1 hour', '40 ms', 40], ['After 6 hours', '240 ms', 240], ['After a day', '960 ms', 960]], after=['1 ms', '1 ms', '1 ms']),
  cost=dict(pick=True, q='The number of users hasn’t changed, and neither has the traffic. What is growing?', o=['The limit of 5 tries', 'The list of old tries', 'The number of servers', 'The length of a minute'], a=1,
    why='Every try since the last restart is still in the list, and each login walks through all of it. That uses up time and memory together.'),
  hands=dict(q='It’s now second 70. Which tries can you forget forever?', say='Only tries from the last 60 seconds count. A try that’s exactly 60 seconds old is too old.',
    c=['2 s', '8 s', '10 s', '15 s', '50 s', '65 s'], a=[0, 1, 2], drop=True, on='Forget', off='Keep',
    why='Everything up to second 10 is too old, and it’ll never be recent again. Time only moves forward, so once something leaves the window it’s gone for good.'),
  race=dict(n=[60, 600, 3600, 86400], of='logins, one each second', unit='tries kept', slow='Keep every try', fast='Keep a minute'),
  steer=dict(idea=['Keep recent tries in a queue. Drop the old ones from the front before you count.', 'Keep every try, but move the list to a faster server.', 'Empty the whole list at the start of every minute.'],
    budget=['O(1) time for each login on average, and memory for one minute.', 'O(n) time for each login, where n is every login so far.', 'O(log n) time for each login, by sorting the list first.'],
    proof=['Replay a full day of logins. Memory should level off.', 'Log in twice and check that it works.', 'Show me that a restart still helps.'],
    why='Emptying the list each minute lets someone try 5 times at 0:59 and 5 more at 1:00. And a leak only shows if you run it for long enough.', tip='If a restart fixes it, ask your agent what keeps growing.'),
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
