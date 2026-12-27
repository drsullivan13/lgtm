"""Matching brackets"""
P = dict(
  topic='Stacks', title='Matching brackets', hook='How your editor knows you forgot one.',
  takeaway=dict(say='What opens last has to close first.', why='Code is full of pairs: open and close, lock and unlock, start and stop. They have to nest cleanly, even when something fails halfway. Let the structure of the code guarantee it, and not your memory.', where='Files, locks, database transactions, HTML, and tests that clean up after themselves.'),
  idea=['Brackets close in the opposite order they open, so keep a pile. Opening one puts the closer you expect on top. Closing one takes the top off and compares.',
        'Three things can go wrong: the wrong closer, a closer with nothing open, and something still open at the end. A good answer handles all three.'],
  cue='the last thing opened has to be the first thing closed',
  viz=[dict(c=['(', '[', ']', ')'], m='aa..', t='Two openers. The pile now expects ) and then ] on top.'),
       dict(c=['(', '[', ']', ')'], m='agg.', t='] matches the top of the pile, so take it off.'),
       dict(c=['(', '[', ']', ')'], m='gggg', t=') matches too, and the pile is empty. Balanced.')],
  task='text has only brackets. Return whether each one is closed in the right order. PAIR gives the closer for each opener.',
  code=[[0, 'def balanced(text):'], [1, 0], [1, 'for ch in text:'], [2, 'if ch in PAIR:'], [3, 1], [2, 2], [3, 3], [1, 4]],
  tiles=['stack = []', 'stack.append(PAIR[ch])', 'elif not stack or stack.pop() != ch:', 'return False', 'return not stack',
         'elif stack.pop() != ch:', 'return True', 'stack.append(ch)'],
  no=['Crashes on a closer with nothing open.', 'Misses brackets that are still open at the end.', 'Piles up openers, which never equal a closer.'],
  cost=dict(q='The text has n characters. What’s the most memory the pile can take?', o=['O(1)', 'O(log n)', 'O(√n)', 'O(n)'], a=3, why='If all n are openers, all n wait on the pile.'),
  race=dict(n=[10, 100, 1000, 10000], of='brackets, nested', unit='steps', slow='Delete pairs and rescan', fast='One pass with a pile'),
  steer=dict(say='The API sometimes sends back JSON that is cut off. I can add the missing brackets so it always parses.', q='What do you tell your agent?',
    o=['Good idea. Close whatever is open.', 'Wrap the parse in try and return an empty object if it fails.', 'Find out why it’s cut off. Until then, treat a cut-off reply as an error and retry.', 'Ask the API for shorter replies and hope they fit.'], a=2,
    why='A reply that parses isn’t the same as a reply that’s complete. Patching the brackets turns a loud failure into quiet missing data.', tip='Don’t let an agent fix the symptom until it can name the cause.'))
ENV = {'PAIR': {'(': ')', '[': ']', '{': '}'}}

def test(e):
    import itertools
    def ok(t):
        while True:
            u = t.replace('()', '').replace('[]', '')
            if u == t: return not t
            t = u
    return all(e['balanced'](''.join(t)) is ok(''.join(t)) for n in range(5) for t in itertools.product('()[]', repeat=n))

def slow(n): return sum(range(2, n + 1, 2))
def fast(n): return n
