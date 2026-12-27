"""A list where a set should be"""
P = dict(kind='review',
  topic='Lookups', title='The newsletter import', hook='Fine for a hundred names. Not for a million.',
  takeaway=dict(say='One innocent line can hide a loop.', why='Looking something up in a list seems like one step, but the computer walks through all of it. Learn what your everyday tools cost. Most slow code is made of lines that look harmless.', where='Searching lists, joining text in a loop, sorting inside a loop, and copying objects.'),
  idea=['Asking “is this in the list?” sounds like one step. For a list, it means walking past every item until you find it or run out.',
        'A set works like a coat check: hand over the ticket and go straight to the right hook. The question costs the same with ten coats or ten million.'],
  cue='a loop keeps asking whether it has seen something',
  viz=[dict(c=['a', 'b', 'c', 'd', 'e', 'f'], m='aaaaa.', t='A list: five looks to find e.'),
       dict(c=['a', 'b', 'c', 'd', 'e', 'f'], m='aaaaaa', t='Is z there? Six looks to find out it isn’t.'),
       dict(c=['a', 'b', 'c', 'd', 'e', 'f'], m='....g.', t='A set goes straight to e.')],
  pr=dict(name='Import newsletter signups', say='The import cleans up emails, skips people we already have, and keeps signup order. Tests pass.',
    code=['def new_signups(emails, existing):', '  known = [e.lower() for e in existing]', '  fresh = []', '  for email in emails:', '    email = email.strip().lower()', '    if "@" not in email:', '      continue', '    if email in known:', '      continue', '    known.append(email)', '    fresh.append(email)', '  return fresh'],
    q='The import has been running since yesterday. One choice makes every lookup slow. Tap it.', a=1, why='known is a list, so every “in known” further down walks through everyone you have.'),
  cost=dict(q='10,000 people sign up and you already have a million. About how many comparisons?', o=['100 million', '10 billion', '1 trillion', '100 trillion'], a=1, why='Each of the 10,000 is compared with up to a million: 10 billion.'),
  race=dict(n=[10, 100, 1000, 10000], of='signups, and as many known', unit='comparisons', slow='The agent’s version', fast='Look it up in a set'),
  steer=dict(wrong=['Each email is compared with the whole known list.', 'The import takes too long.', 'Cleaning up each email is slow.'],
    change=['Keep the known emails in a set. Return the same result in the same order.', 'Sort both lists before the loop.', 'Split the import into ten smaller ones.'],
    proof=['Time it at 1,000 and 100,000, and compare the output with the old version.', 'Explain why it’s faster now.', 'Show that the code got shorter.'],
    why='Speed work can change behavior by accident. Say what has to stay the same, and ask to see the old and new output side by side.', tip='When you ask for faster, also say what must not change.'),
  fix=dict(say='Much faster, and shorter too! 100,000 signups now take 0.1 seconds.',
    code=['def new_signups(emails, existing):', '  known = {e.lower() for e in existing}', '  emails = {e.strip().lower()', '            for e in emails}', '  return [e for e in emails', '          if "@" in e and e not in known]'],
    ok=False, why='known is a set now, which is right. But emails became a set too, and sets don’t keep order. Signup order is lost, and the agent never compared the output like you asked.'))

GOOD = ['def new_signups(emails, existing):', '  known = {e.lower() for e in existing}', '  fresh = []', '  for email in emails:', '    email = email.strip().lower()', '    if "@" not in email:', '      continue', '    if email in known:', '      continue', '    known.add(email)', '    fresh.append(email)', '  return fresh']

def healthy(e):
    import time
    emails = [f' User{i * 7919 % 4001}@x.com ' for i in range(4000)] + ['nope', 'user1@x.com']
    want = [x.strip().lower() for x in emails[:-2] if x != ' User5@x.com ']
    if e['new_signups'](emails, ['USER5@x.com']) != want: return False
    class Spy(str):
        looks = 0
        def lower(self): return self
        def strip(self): return self
        def __hash__(self): return str.__hash__(self)
        def __eq__(self, other): Spy.looks += 1; return str.__eq__(self, other)
    e['new_signups']([Spy(f'a{i}@x') for i in range(300)], [Spy(f'b{i}@x') for i in range(300)])
    return Spy.looks < 3000

def slow(n): return n * n + n * (n - 1) // 2
def fast(n): return n
