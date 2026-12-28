"""Leave the queue without searching it"""
P = dict(kind='case', topic='Stacks and queues', title='Your call is important', hook='You are number 20,000 in line. Please hold.', system=True,
  takeaway=dict(say='Put off work until it’s cheap, but keep track of it.', why='Taking someone out of the middle is slow. A note now and a skip later costs almost nothing. It only works if the notes get cleared too. Otherwise you’ve moved the problem, not solved it.', where='Deleted emails, databases that mark rows as gone, and cleanups that run at night.'),
  idea=['People wait in line, but some hang up. They could be anywhere in the line, so taking them out means searching for them, and then closing the gap. With a long line, that’s slow.',
        'So don’t take them out. Just write down that they’ve left. When it’s their turn, look at the note, and call the next one. The work is still done, but at the front, where it costs almost nothing.'],
  cue='something has to be removed from the middle of a line',
  viz=[dict(c=[1, 2, 3, 4, 5], m='.d.d.', t='2 and 4 hang up. Write it down, and leave the line alone.'),
       dict(c=[1, 2, 3, 4, 5], m='g....', t='An agent is free. 1 hasn’t left, so 1 is next.'),
       dict(c=[1, 2, 3, 4, 5], m='ddg..', t='The next agent: 2 has left, so skip. 3 is next. Two looks, and nobody searched.')],
  symptom=dict(say='A support line keeps callers in a list. When someone hangs up, it searches the list and takes them out. On bad days, everything gets stuck.',
    bars=[['1,000 in line', '10 µs', 10], ['5,000 in line', '50 µs', 50], ['20,000 in line', '200 µs', 200]], after=['1 µs', '1 µs', '1 µs']),
  cost=dict(q='An outage: 100,000 people are in line, and all of them hang up. How long is the system busy?', o=['1 ms', '1 second', 'About 10 seconds', 'About 50 seconds'], a=3,
    why='At 100,000, one costs about 1,000 µs, or 1 ms. All of them would be 100 seconds. But the line gets shorter as they leave, so it’s about half of that. It’s O(n²) for the whole line.'),
  hands=dict(q='Two agents each take a caller from the front. Which notes can you throw away now?',
    say='You wrote a note for 1, 2, 4 and 6, who hung up. Agents skip them. Once someone is skipped, their note is done.', row='Callers in line, the first one on the left',
    c=[1, 2, 3, 4, 5, 6, 7], a=[0, 1, 3], on='Throw', off='Keep',
    hint=['Who does the first agent skip, and who do they take?', 'The first agent skips 1 and 2 and takes 3. The second goes on from 4, and stops at the next caller who’s still there.'],
    why='The first agent skips 1 and 2 and takes 3. The second skips 4 and takes 5. Those three have left the line, so their notes are done. 6 is still in line, so keep that one.'),
  race=dict(n=[100, 1000, 10000, 100000], of='callers, and all of them hang up', unit='looks', slow='Search the line', fast='Write a note'),
  steer=dict(idea=['Note who has left in a set. Skip them when they get to the front of the line.', 'Note where each caller stands in a table, and go straight there to take them out.', 'Go through the line once a minute, and take out all the callers who have left.'],
    budget=['O(1) time to hang up, and O(1) on average to find the next caller.', 'O(1) time to hang up, and O(n) to find the next caller every time.', 'O(n) time to hang up, and O(1) to find the next caller every time.'],
    proof=['Let most of the line hang up. The next caller should be right, and the notes go down.', 'Let one caller hang up in the middle. The one before and after should be served.', 'Let nobody hang up. All the callers should be served in the order that they came.'],
    why='Places in a table are wrong as soon as someone in front leaves. Once a minute, you’d still call people who are gone. And skipping can take many looks for one agent, but each caller is skipped only once, so it evens out.', tip='Ask if the work can wait until it’s cheap.'),
  recall=dict(q='Removing something from the middle of a queue is slow. What can you do?', o=['Mark it, and skip it at the front', 'Keep the queue sorted by name', 'Put the last one in its place'],
    why='Everything gets to the front sooner or later, and there it’s easy to remove. That’s called lazy deletion.'),
  fix=dict(say='Done. Hanging up only adds a note, and next_caller skips the ones who left. The notes are thrown away as it goes.',
    code=['line, left = deque(), set()', 'def hang_up(caller):', '  left.add(caller)', '', 'def next_caller():', '  while line:', '    caller = line.popleft()', '    if caller not in left:', '      return caller', '    left.remove(caller)', '  return None'],
    ok=True, why='Each caller comes off the front once, served or skipped, so it’s O(1) on average. The notes disappear with their callers and can’t pile up. If everyone has left, it says None. Every call has its own number. Ship it.'))

from collections import deque
ENV = {'deque': deque}
def healthy(e):
    import random
    r = random.Random(8)
    for _ in range(100):
        e['line'].clear(); e['left'].clear(); real, n = [], 0
        for _ in range(60):
            x = r.random()
            if x < .5: n += 1; real.append(n); e['line'].append(n)
            elif x < .8 and real: e['hang_up'](real.pop(r.randrange(len(real))))
            elif e['next_caller']() != (real.pop(0) if real else None): return False
        while e['next_caller'](): pass
        if e['left']: return False
    return True
def hand():
    line, gone, done = deque(range(1, 8)), {1, 2, 4, 6}, []
    for _ in range(2):
        while (x := line.popleft()) in gone: done.append(x - 1)
    return done
def slow(n): return n * (n + 1) // 2
def fast(n): return 2 * n
