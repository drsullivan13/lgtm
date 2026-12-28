"""A queue without repeats: queue plus set"""
P = dict(kind='case', topic='Stacks and queues', title='Print it again', hook='One lunch menu. One nervous cook. Forty thousand jobs.', system=True,
  takeaway=dict(say='Do less before you do it faster.', why='36,000 jobs were 900 real ones. More machines would have repeated the same work sooner. Before you scale, count how much of the load is needed at all. The cheapest job is the one you never run.', where='Search boxes that wait until you stop typing, repeated requests, and builds nobody uses.'),
  idea=['Jobs wait in a line, and the oldest is served first. That’s a queue. But if someone taps “Save” ten times, the same page gets in line ten times, and nine of those jobs are for nothing.',
        'So before you let a job in, ask if it’s already waiting. A queue can’t answer that without reading the whole line. Keep a set next to it: the queue knows the order, and the set knows who’s in it.'],
  cue='the same job comes in more often than it needs to be done',
  viz=[dict(c=['menu', 'trip', 'plan'], m='...', t='Three pages in line. “trip” comes in again. Is it already waiting?'),
       dict(c=['menu', 'trip', 'plan'], m='.g.', t='One look in the set: yes. So don’t add it. The line stays at three.'),
       dict(c=['menu', 'trip', 'plan'], m='d..', t='“menu” is served. It leaves the queue and the set, so it can come back later.')],
  symptom=dict(say='A school site turns each page into a PDF. Every “Save” adds a job, even if that page is waiting already. Before the holidays, parents see old versions.',
    bars=[['Pages waiting', '900', 900], ['Jobs waiting', '36,000', 36000], ['Jobs a minute', '300', 300]], after=['900', '900', '300']),
  cost=dict(q='You save a page now. How long until it’s your turn, today and without the repeats?', o=['2 hours, and 3 minutes', '2 hours, and 30 minutes', '12 minutes, and 3 minutes', '12 hours, and 3 minutes'], a=0, pick=True,
    why='36,000 jobs at 300 a minute are 120 minutes. The 900 pages need only 3. More machines would do the same useless work faster. Not doing it at all is free.'),
  hands=dict(q='Six print jobs come in, and nothing has been printed yet. Which ones do you let into the line?',
    say='A job only gets in if the same page isn’t in the line already.', row='Jobs, the first one on the left',
    c=['menu', 'trip', 'menu', 'plan', 'trip', 'menu'], a=[0, 1, 3], on='In', off='Skip',
    hint=['Go from left to right. Is that page in the line already?', 'The first menu and the first trip get in. When they come again, they don’t.'],
    why='The first menu, trip and plan get in, and the others are waiting already. Now “menu” is served. If it comes in again after that, let it in: the page may have changed.'),
  race=dict(n=[10, 100, 1000, 10000], of='pages waiting, and each comes in again', unit='jobs looked at', slow='Read the line', fast='Ask the set'),
  steer=dict(idea=['Keep a set of the pages in line. Skip a job if its page is in there already.', 'Keep a set of all pages that were ever printed. Skip a job if it’s in there.', 'Keep the queue as it is, and add nine more workers to it before the holidays.'],
    budget=['O(1) time to add or serve a job, and memory for the pages in line.', 'O(n) time to add a job and O(1) to serve one, with no extra memory.', 'O(1) time to add or serve a job, and memory for all pages there ever were.'],
    proof=['Add a page twice, serve it, then add it again. It should be served twice in all.', 'Add 1,000 different pages, and check that they come out in the same order.', 'Add the same page 1,000 times, and check that there’s only one job in line.'],
    why='A set of everything that was ever printed never lets a changed page back in, and never stops growing. Nine more workers do the same page ten times at once. The best test covers both: skip it now, allow it later.', tip='When a queue is long, ask how many of the jobs are the same.'),
  recall=dict(q='You need the order things came in, and a quick “is it in there?”. What do you use?', o=['A queue and a set, side by side', 'A queue, and search it each time', 'A sorted list, and halve it'],
    why='The queue keeps the order, and the set answers in one look. Two simple tools beat one clever one.'),
  fix=dict(say='Done, with a queue and a set side by side. Repeats don’t get in, and pages can come back after they’re served.',
    code=['queue, in_line = deque(), set()', 'def add(page):', '  if page in queue:', '    return False', '  queue.append(page)', '  in_line.add(page)', '  return True', '', 'def serve():', '  page = queue.popleft()', '  in_line.remove(page)', '  return page'],
    ok=False, why='It does the right thing, slowly. “in queue” reads the whole line for every “Save”, and the set next to it is never asked. It should be “in in_line”. Every test for right answers would pass, so read what it does, too.'))

from collections import deque
class Line(deque):
    looks = 0
    def __contains__(self, x): Line.looks += len(self); return super().__contains__(x)
ENV = {'deque': Line}
GOOD = [x.replace('page in queue', 'page in in_line') for x in P['fix']['code']]
def right(e):
    import random
    r, line = random.Random(7), []
    for _ in range(400):
        if r.random() < .6 or not line:
            x = r.randrange(6)
            if e['add'](x) is not (x not in line): return False
            if x not in line: line.append(x)
        elif e['serve']() != line.pop(0): return False
    return list(e['queue']) == line
def healthy(e): Line.looks = 0; return right(e) and Line.looks == 0
def claim(bad, good): return right(bad) and right(good) and not healthy(bad)
def hand(): c = P['hands']['c']; return [i for i, x in enumerate(c) if x not in c[:i]]
def slow(n): return n * n
def fast(n): return n
