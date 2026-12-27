"""Find a loop with two speeds"""
P = dict(
  topic='Linked lists', title='Going in circles', hook='A treasure hunt where clue 9 says “go to clue 4”.',
  takeaway=dict(say='Plan for the loop that never ends.', why='Anything that follows links can end up where it started: folders, managers, redirects. It passes every test with clean data and hangs on the first bad record. Detect it, or set a limit on the steps.', where='Redirects, org charts, imports between files, spreadsheets, and agents that call each other.'), more=['cp-algorithms: The tortoise and the hare', 'https://cp-algorithms.com/others/tortoise_and_hare.html'],
  idea=['Send two people along the chain. One takes one step at a time, the other takes two. If the chain ends, the fast one finds the end.',
        'If it loops, the fast one never gets out. It comes up behind the slow one and gets one step closer each time, so it can’t jump past. When they meet, you’ve found a loop, and you never wrote down a single clue.'],
  cue='you follow links and need to know if they ever end',
  viz=[dict(c=['A', 'B', 'C', 'D', 'E'], m='a....', p={0: 'both'}, t='E points back to C. Both start at A.'),
       dict(c=['A', 'B', 'C', 'D', 'E'], m='.aa..', p={1: 'slow', 2: 'fast'}, t='One step and two steps.'),
       dict(c=['A', 'B', 'C', 'D', 'E'], m='..a.a', p={2: 'slow', 4: 'fast'}, t='The fast one is at E. Its next two steps are C and D.'),
       dict(c=['A', 'B', 'C', 'D', 'E'], m='...g.', p={3: 'both'}, t='They meet at D, so there’s a loop.')],
  task='Say whether a chain of clues loops. Each clue has a next one, or None at the end. The chain can be empty.',
  code=[[0, 'def loops(first):'], [1, 0], [1, 1], [2, 2], [2, 3], [3, 4], [1, 'return False']],
  tiles=['slow = fast = first', 'while fast and fast.next:', 'slow, fast = slow.next, fast.next.next', 'if slow is fast:', 'return True',
         'while fast.next:', 'slow, fast = slow.next, fast.next', 'if slow is first:'],
  no=['Crashes when the fast one has already walked off the end.', 'Both take one step, so they’re always at the same clue.', 'Misses a loop that doesn’t go back to the first clue.'],
  cost=dict(q='The chain has n clues. How much memory does this need?', o=['O(1)', 'O(log n)', 'O(n)', 'O(n²)'], a=0, why='Two positions, however long the chain is. A list of clues you’ve seen would work too, but it grows with the chain.'),
  race=dict(n=[10, 100, 1000, 10000], of='clues', unit='clues remembered', slow='Write down every clue', fast='Two walkers'),
  steer=dict(say='The page hung on one account: its manager was set to itself. I added a check for that, and the page loads again.', q='Which question finds the bug that’s still there?',
    o=['What if the account has no manager?', 'What if two people manage each other?', 'What if one manager has 500 people?', 'What if the manager’s name is empty?'], a=1, why='It fixed a loop of one. Two people who manage each other are a loop of two, and it would hang again. Ask for the whole kind of bug, not the one that was reported.',
    tip='After a fix, ask what else belongs to the same kind of bug.'))

class Clue:
    next = None
def chain(n, back):
    if not n: return None
    cs = [Clue() for _ in range(n)]
    for a, b in zip(cs, cs[1:]): a.next = b
    if back is not None: cs[-1].next = cs[back]
    return cs[0]
def test(e): return all(e['loops'](chain(n, b)) is (b is not None) for n in range(7) for b in [None, *range(n)])
def slow(n): return n
def fast(n): return 2
