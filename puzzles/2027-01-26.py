"""How long until something beats it"""
P = dict(kind='case', topic='Stacks and queues', title='Beaten by Tuesday', hook='Every personal best ends one day. Finding it takes ages.',
  takeaway=dict(say='Let the answer come to you.', why='Every day looked ahead for its own answer, over and over. Turned around, each day waits, and the one that settles it does the work once. Asking “is it there yet?” is often slower than being told.', where='Notifications, webhooks, events in a user interface, and jobs that wait for other jobs.'),
  idea=['For each run, you want to know how many days it took to beat it. Don’t send each day looking ahead. Let them wait. When a better day comes along, it answers everyone it beats.',
        'The ones who are waiting always go from best to worst: if a better one had come after them, they’d have been answered. So a new day only looks at the newest one who waits. Beaten? Take it off, and look at the next.'],
  cue='each item waits for the next one that’s bigger',
  viz=[dict(c=[7, 4, 2, 5, 9], m='aaa..', t='7, 4 and 2 km. Nobody has been beaten yet, so all three wait.'),
       dict(c=[7, 4, 2, 5, 9], m='aggg.', p={1: '2', 2: '1'}, t='5 km beats the 2, after one day, and the 4, after two. It doesn’t beat the 7, so stop.'),
       dict(c=[7, 4, 2, 5, 9], m='gddgg', p={0: '4', 3: '1'}, t='9 km beats the 5 after one day, and the 7 after four. Now only the 9 waits.')],
  symptom=dict(say='A running app shows how long each run stayed unbeaten. From each day, it looks ahead until it finds a longer run. For one runner, it’s very slow.',
    bars=[['Ups and downs', '10 ms', 10], ['Always longer', '6 ms', 6], ['Always shorter', '4 s', 4000]], after=['8 ms', '8 ms', '8 ms']),
  cost=dict(q='All three have 10,000 runs. Why is the last one slow?', o=['Nobody is ever beaten, so each day looks at all the days after it', 'Each run is beaten the next day, so there’s more to save', 'Shorter runs have less data, so they’re compressed more', 'The list is sorted the wrong way, so it gets sorted first'], a=0, pick=True,
    why='Looking ahead stops at the first longer run. If there’s none, it goes to the end: 10,000 + 9,999 + 9,998, and so on. That’s O(n²), but only for this shape.'),
  hands=dict(q='Today you run 8 km. Which of your earlier runs did you just beat?',
    say='None of these has been beaten yet. Only a longer run beats one.', row='Earlier runs in km, the newest on the right',
    c=[15, 11, 8, 6, 5, 2], a=[3, 4, 5], on='Beaten', off='Waits',
    hint=['Is 8 more than each of them? The same distance doesn’t beat it.', 'Start on the right, and stop at the first run you don’t beat.'],
    why='From the right: 2, 5 and 6 are beaten. The other 8 is only equal, so it stays, and you can stop right there. Everything to its left is at least as long.'),
  race=dict(n=[10, 100, 1000, 10000], of='runs, each shorter than the last', unit='days looked at', slow='Look ahead from each', fast='Let them wait'),
  steer=dict(idea=['Keep the days that wait on a stack. Each new day takes off the ones it beats.', 'Keep the longest run so far. When a new day beats it, note the days in between.', 'Sort the days by length, and then the next one in the list is the one that beats it.'],
    budget=['O(n) time: each day goes on the stack once, and comes off at most once.', 'O(n²) time in the worst case, since a day can take off all the others.', 'O(n log n) time: each day has to find its place among the ones that wait.'],
    proof=['Compare it with the slow version on random runs, with some of equal length.', 'Check the runner who was slow before, and see that it takes 8 ms now.', 'Check a runner who gets better each day. All the answers should be 1.'],
    why='The longest so far tells you nothing about the smaller ones. Sorted by length, the next longer run may be from last year. The slow runner is never beaten, so all of those answers are “never”, whatever the code does.', tip='Ask your agent which input makes it slowest, then test that shape too.'),
  recall=dict(q='Each item waits for the next bigger one. A new item arrives. Which ones do you check first?', o=['The ones that came last', 'The ones that came first', 'The biggest ones'],
    why='Those that wait go from big to small, so the newest is the easiest to beat. If it holds, they all do.'),
  fix=dict(say='Done, with a stack of the days that wait. Every day goes on once and comes off once. It matches the old version on random runs.',
    code=['def days_until_beaten(runs):', '  answer, waiting = [None] * len(runs), []', '  for day, km in enumerate(runs):', '    while waiting and runs[waiting[-1]] < km:', '      beaten = waiting.pop()', '      answer[beaten] = day - beaten', '    waiting.append(day)', '  return answer'],
    ok=True, why='It compares with the newest one that waits, and only a longer run beats it. The stack holds days and not kilometers, so it can work out how long it took. Who’s left at the end was never beaten: None. Ship it.'))

import itertools
def healthy(e): return all(e['days_until_beaten'](list(t)) == [next((j - i for j in range(i + 1, n) if t[j] > t[i]), None) for i in range(n)] for n in range(7) for t in itertools.product((1, 2, 3), repeat=n))
def hand(): return [i for i, x in enumerate(P['hands']['c']) if x < 8]
def slow(n): return n * (n - 1) // 2
def fast(n): return 2 * n
