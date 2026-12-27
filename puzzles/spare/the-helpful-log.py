"""Passwords in the log"""
P = dict(kind='review',
  topic='Security', title='The helpful log', hook='It writes down everything. Everything.',
  takeaway=dict(say='Collect only what you’re ready to lose.', why='Data you never stored can’t leak. Each copy of a secret, in a log, a backup or an error report, is one more place to protect. Choose what goes in on purpose, and don’t dump everything to be safe.', where='Logs, analytics, error reports, support tickets, and prompts that you send to an AI.'),
  idea=['Logs feel private, but they get copied to other tools, kept for months and read by lots of people. Treat a log line like a postcard.',
        'Agents love to log a whole object, because it helps with debugging. The question for you is what’s inside it, today and after someone adds a field.'],
  cue='data leaves the place where it’s protected',
  viz=[dict(c=['form', 'app', 'database'], m='aag', t='The password is checked against a hash. The password itself is never saved.'),
       dict(c=['form', 'app', 'log'], m='aaa', t='But one log line copies the form, password included.'),
       dict(c=['log', 'backup', 'search', 'laptop'], m='aaaa', t='And then the log gets copied, and copied again.')],
  pr=dict(name='Add login', say='Login works, passwords are hashed, and I added logs so problems are easy to debug.',
    code=['def login(request):', '  log.info("login: %s", request.form)', '  user = db.find(request.form["email"])', '  if user is None:', '    return error("Wrong email or password")', '  if not matches(request.form, user):', '    log.info("bad password, user %s", user.id)', '    return error("Wrong email or password")', '  return start_session(user)'],
    q='Tap the line that leaks something private.', a=1, why='request.form holds the email and the password, exactly as typed.'),
  cost=dict(q='2,000 people log in each day and logs are kept for 30 days. How many typed passwords are in there?', o=['0', '60,000', '120,000', '600,000'], a=1, why='Every login adds one: 2,000 × 30. Hashing them in the database doesn’t help here.'),
  race=dict(n=[10, 100, 1000, 10000], of='logins', unit='passwords in the log', slow='The agent’s version', fast='Log the user ID'),
  steer=dict(wrong=['request.form has the password in it, and it goes into the log.', 'There’s too much logging here.', 'The passwords aren’t hashed well enough.'],
    change=['Log only the user ID, and delete the logs that have passwords.', 'Turn off logging for this page.', 'Log only the first half of the password.'],
    proof=['Add a test that logs in, then searches the log for the password.', 'Promise that nothing private is logged.', 'Show me that login still works.'],
    why='The fix has two halves: stop the leak, and clean up what already leaked. The test keeps it from coming back.', tip='After a leak, ask what’s already out there.'),
  fix=dict(say='The password is out of the logs, the old logs are deleted, and there’s a test. I made the errors friendlier too.',
    code=['def login(request):', '  user = db.find(request.form["email"])', '  if user is None:', '    return error("No account with that email")', '  if not matches(request.form, user):', '    log.info("bad password, user %s", user.id)', '    return error("Wrong password")', '  return start_session(user)'],
    ok=False, why='The log is clean, but the friendlier errors tell a stranger which emails have an account. The first version was vague on purpose.'))

from types import SimpleNamespace as Obj
GOOD = ['def login(request):', '  user = db.find(request.form["email"])', '  if user is None:', '    return error("Wrong email or password")', '  if not matches(request.form, user):', '    log.info("bad password, user %s", user.id)', '    return error("Wrong email or password")', '  return start_session(user)']

def setup(e):
    lines = []
    class DB:
        def find(self, email): return Obj(id=7) if email == 'a@x' else None
    class Log:
        def info(self, text, *a): lines.append(text % a)
    e.update(db=DB(), log=Log(), error=lambda t: t, matches=lambda f, u: f['password'] == 'hunter2', start_session=lambda u: 'in')
    return lines, lambda email, password: e['login'](Obj(form={'email': email, 'password': password}))

def work(e, n):
    lines, go = setup(e)
    for _ in range(n): assert go('a@x', 'hunter2') == 'in'
    return sum('hunter2' in x for x in lines)

def healthy(e):
    lines, go = setup(e)
    said = [go('a@x', 'sesame'), go('b@x', 'sesame')]
    return work(e, 5) == 0 and said[0] == said[1] and not any('sesame' in x for x in lines)
