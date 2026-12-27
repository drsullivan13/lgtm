"""The bouncer"""
P = dict(
  topic='System design', title='Rate limiter', hook='Let bursts in, keep floods out.', system=True,
  takeaway=dict(say='Protect the system from its best customers.', why='A limit isn’t only for attackers. One busy script can use up what everyone else needs. A fair limit allows short bursts, keeps the average steady, and tells people when they can try again.', where='Public APIs, login pages, sending email, background jobs and shared databases.'),
  idea=['Give each user a bucket of tokens. A request spends one, and the bucket refills at a steady rate. A quiet user can burst, and a noisy one gets slowed down.',
        'You don’t need a timer to refill it. Store the count and the time of the last request, then work out the refill when the next request arrives. Never fill past the limit.'],
  cue='you need to cap how fast something happens, but short bursts are fine',
  viz=[dict(c=['●', '●', '●'], m='ggg', t='A full bucket holds three tokens. Three quick requests all get in.'),
       dict(c=['○', '○', '○'], m='ddd', t='The fourth request arrives at once and finds it empty. No.'),
       dict(c=['●', '○', '○'], m='gdd', t='Two seconds later at half a token a second, one is back. One request gets in.')],
  task='Return whether to allow this request. A bucket holds up to LIMIT tokens and gains RATE a second.',
  code=[[0, 'def allow(user, now):'], [1, 'tokens, last = db.get(user, (LIMIT, now))'], [1, 0], [1, 1], [1, 2], [1, 3], [1, 4]],
  tiles=['tokens = min(LIMIT, tokens + (now - last) * RATE)', 'ok = tokens >= 1', 'if ok: tokens -= 1', 'db[user] = (tokens, now)', 'return ok',
         'tokens += (now - last) * RATE', 'ok = tokens > 0', 'if ok: return True'],
  no=['After a quiet night, a user could send thousands at once.', 'Lets a request in on a fraction of a token.', 'Leaves before saving, so the token is never spent.'],
  cost=dict(q='There are u users making r requests in total. How much does it store?', o=['O(1)', 'O(u)', 'O(r)', 'O(u × r)'], a=1, why='Two numbers per user, however many requests they send.'),
  race=dict(n=[10, 100, 1000, 10000], of='requests a minute from one user', unit='numbers stored', slow='Keep every timestamp', fast='Token bucket'),
  steer=dict(say='The rate limiter works. I tested it locally with 1,000 requests and it blocked at exactly 100.', q='You run eight servers. What do you ask next?',
    o=['Can you test it with 10,000 requests?', 'Where is the count kept?', 'Can we make the limit a setting?', 'What does the error message say?'], a=1,
    why='If each server counts in its own memory, a user gets 100 on each one, or 800 in total. The count has to live somewhere they all share.', tip='Ask where the state lives before you ask if it works.'))
ENV = {'LIMIT': 3, 'RATE': 0.5}

def test(e):
    for times in ([0, 0, 0, 0, 2, 2], [0, 0, 0, 1, 2, 3, 4], [0, 100, 100, 100, 100, 101], [0, 0, 0, 0, 1, 2, 2]):
        e['db'], tokens, last = {}, 3, times[0]
        for t in times:
            tokens = min(3, tokens + (t - last) * .5); last = t
            ok = tokens >= 1; tokens -= ok
            if e['allow']('a', t) is not ok or e['db']['a'] != (tokens, t): return False
    return True

def slow(n): return n
def fast(n): return 2
