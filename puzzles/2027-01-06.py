"""Count events shortly before other events, in two sorted lists"""
P = dict(kind='case', topic='Two pointers', title='Who rang the doorbell?', hook='It was the cat. But it took nine minutes to find out.',
  takeaway=dict(say='When there are two inputs, both of them can grow.', why='With 50 rings, the old code felt fine. But the cost was rings times motions, and in real life both go up together. Name each input that can grow, and ask what happens when all of them do.', where='Users and posts, orders and products, servers and services, or tests and browsers.'),
  idea=['Two lists, both in order of time. For each ring you want the motion just before it. Don’t start at the top each time: the next ring is later, so everything you skipped is still too old.',
        'Two fingers on the motion list are enough. One marks the first that’s recent enough, the other marks the end. Both only move forward, however many rings there are.'],
  cue='two sorted lists need to be matched up',
  viz=[dict(c=['3 s', '9 s', '14 s', '21 s', '26 s'], m='.gg..', t='A ring at 15. The motion at 9 and 14 is from the last 10 seconds.'),
       dict(c=['3 s', '9 s', '14 s', '21 s', '26 s'], m='ddda.', t='A ring at 25. Carry on from where you were. 14 is too old now, and 21 counts.'),
       dict(c=['3 s', '9 s', '14 s', '21 s', '26 s'], m='dddgg', t='A ring at 30. 21 still counts, and 26 joins. Neither finger ever went back.')],
  symptom=dict(say='A doorbell app shows how much motion there was in the 10 seconds before each ring. For each ring, it reads the whole motion list. This list has 10,000 motions.',
    bars=[['50 rings', '0.5 s', 0.5], ['100 rings', '1 s', 1], ['200 rings', '2 s', 2]], after=['3 ms', '3 ms', '3 ms']),
  cost=dict(q='An apartment block has 2,000 rings and 100,000 motions. How long does that take?', o=['20 s', '40 s', '200 s', '2,000 s'], a=2,
    why='The bars go up in a straight line, but only the rings changed. The cost is rings × motions. Ten times the one and ten times the other is a hundred times the 2 seconds.'),
  hands=dict(q='The doorbell rings at second 40. Which motion was in the 10 seconds before it?',
    say='Exactly 10 seconds before the ring still counts. Anything after the ring doesn’t.', row='When the camera saw motion',
    c=['22 s', '29 s', '30 s', '34 s', '41 s', '44 s'], a=[2, 3], on='Count', off='Skip',
    hint=['When did those 10 seconds start? Nothing before that counts.', 'They go from second 30 to second 40.'],
    why='From 30 to 40, so 30 and 34. The first finger goes past 22 and 29, and they never come back. The other waits at 41, ready for the next ring.'),
  race=dict(n=[10, 100, 1000, 10000], of='rings, and as many motions', unit='looks', slow='Read it all for each ring', fast='Two fingers, forward only'),
  steer=dict(idea=['Walk both lists together. Move the window over the motion forward for each ring.', 'Put all the motion in a set, then look up each of the 10 seconds before a ring.', 'Put both lists together, sort them by time, and read back from each ring.'],
    budget=['O(rings + motions) time, since no finger ever goes back.', 'O(rings × motions) time, but it stops at the first match.', 'O(rings) time, because each ring has its own short window.'],
    proof=['Try two rings close together that share some of the same motion.', 'Try one ring with a lot of motion before it, and count it by hand.', 'Try a quiet day with one ring, and no motion in the list at all.'],
    why='A set of whole seconds loses count when two motions share a second. O(rings) forgets that the motion has to be read as well. And only rings that share motion show whether the window drops too much.', tip='When there are two inputs, ask for the cost in terms of both.'),
  recall=dict(q='You match two lists that are both sorted. What makes it fast?', o=['Neither position ever has to go back', 'Each match is found by halving the list', 'The shorter list decides the total time'],
    why='The next item is never earlier, so what you skipped stays skipped. Each list is walked once: O(a + b).'),
  fix=dict(say='Done. Both lists are walked once, together. It handles rings that share motion, and rings with none.',
    code=['def motion_before(rings, moves):', '  old, end, counts = 0, 0, []', '  for ring in rings:', '    while end < len(moves) and moves[end] <= ring:', '      end += 1', '    while old < end and moves[old] < ring - 10:', '      old += 1', '    counts.append(end - old)', '  return counts'],
    ok=True, why='The end stops after the last motion up to the ring, and old stops at the first one from the last 10 seconds. Exactly 10 seconds ago still counts. No motion gives 0. Ship it.'))

def healthy(e):
    import random
    r = random.Random(6)
    for _ in range(400):
        a = sorted(r.randrange(40) for _ in range(r.randrange(6))); b = sorted(r.randrange(40) for _ in range(r.randrange(9)))
        if e['motion_before'](a, b) != [sum(x - 10 <= m <= x for m in b) for x in a]: return False
    return True
def hand(): return [i for i, x in enumerate(P['hands']['c']) if 30 <= int(x.split()[0]) <= 40]
def slow(n): return n * n
def fast(n): return 3 * n
