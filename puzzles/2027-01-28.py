"""Recursion depth: use your own stack"""
P = dict(kind='case', topic='Stacks and queues', title='Reply to a reply to a…', hook='Two people argued about butter for 3,000 comments.',
  takeaway=dict(say='Know the limits you didn’t choose.', why='Nobody wrote “at most 1,000 replies”. The language did. Hidden limits stay quiet until real data finds them. Move the work to where you control the limit, or set your own, with a clear message.', where='Upload sizes, open files, timeouts, address lengths, and how many connections you get.'),
  idea=['When a function calls itself, the computer puts the unfinished call on a stack and starts the new one. That stack is small. Go a few thousand calls deep, and the program stops.',
        'You can keep the stack yourself, as a normal list. Take the top comment off, show it, and put its replies on top. It’s the same order, but now it holds only what’s left to do, in memory that you have plenty of.'],
  cue='things are inside things, and nobody promised how deep',
  viz=[dict(c=['A'], m='a', t='A has the replies B and E. B has a reply C. Start with A on the stack.'),
       dict(c=['E', 'B'], m='.a', t='Show A, then put its replies on. E first, then B, so that B is on top.'),
       dict(c=['E', 'C'], m='.a', t='Show B, and put C on top. E has to wait until everything under B is done.'),
       dict(c=['E'], m='a', t='Show C, then E. The order is A, B, C, E, and there were never more than two on the stack.')],
  symptom=dict(say='A forum shows comments with replies inside replies. One function shows a comment, then calls itself for each reply. One page always crashes.',
    bars=[['40,000 flat replies', 'fine', 1], ['900 deep', 'fine', 900], ['1,000 deep', 'crash', 1000]], after=['fine', 'fine', 'fine']),
  cost=dict(q='What runs out on the page that crashes?', o=['The memory for the text of the comments', 'The time that a page is allowed to take', 'The stack of calls that aren’t finished yet', 'The connections to the database'], a=2, pick=True,
    why='40,000 replies are fine if they’re next to each other, because each call ends before the next one starts. In a deep thread, all of them are open at once. Python stops at about 1,000.'),
  hands=dict(q='You keep a pile of comments you still have to show. You’ve just shown A, then B. What’s on the pile now?',
    say='A has replies B and C. B has replies D and E. Showing a comment takes it off the pile and puts its replies on.', row='All the comments',
    c=['A', 'B', 'C', 'D', 'E'], a=[2, 3, 4], on='On it', off='Not',
    hint=['Start with A. It comes off, and its two replies go on. Then do the same with B.', 'After A, the pile has B and C. Then B comes off, and D and E go on.'],
    why='A and B are done, so they’re gone. C has been waiting since A was shown, and D and E just went on top of it. The call stack would still hold A and B, only to come back to them.'),
  race=dict(n=[10, 100, 900, 100000], of='replies, one inside the other', unit='most things on the stack', slow='Calls that wait', fast='Your own stack'),
  steer=dict(idea=['Use a list as a stack. Take one off, show it, and put its replies on in reverse.', 'Use a list as a queue. Take the first one, show it, and put its replies at the end.', 'Keep the function as it is, and set Python’s limit for calls to a million.'],
    budget=['O(n) time, and memory for the comments that still have to be shown.', 'O(n) time, and memory for all the comments that were shown already.', 'O(n²) time, since each comment has to look for the comment it belongs to.'],
    proof=['Compare the order with the old version, then try a thread that’s 100,000 deep.', 'Try the page that crashes, and check that it loads and shows all the comments.', 'Try a page with 40,000 flat replies, and check that it isn’t slower than before.'],
    why='A queue shows all the first replies, then all the second ones, so the talk makes no sense. A higher limit moves the crash, and a big enough one takes down the whole program. And “it loads” doesn’t check the order.', tip='Ask your agent how deep it can go, not just how much it can handle.'),
  recall=dict(q='A recursive function crashes on some inputs, but not on bigger ones. What’s different?', o=['They’re nested deeper', 'They have more items', 'They have longer text'],
    why='Calls that finish make room again. Only calls inside calls pile up, so depth is what counts.'),
  fix=dict(say='Done, with a list as the stack. The order is the same as before, and a thread that’s 100,000 deep loads fine.',
    code=['def in_order(first):', '  shown, stack = [], [first]', '  while stack:', '    comment = stack.pop()', '    shown.append(comment["text"])', '    for reply in reversed(comment["replies"]):', '      stack.append(reply)', '  return shown'],
    ok=True, why='The replies go on in reverse, so the first one is on top and gets shown first, with everything under it. Nothing calls itself, so depth is no problem. Without reversed, the last reply would come first. Ship it.'))

def tree(r, left):
    kids = []
    while left[0] > 0 and r.random() < .6: left[0] -= 1; kids.append(tree(r, left))
    left[1] += 1
    return {'text': str(left[1]), 'replies': kids}
def old(c): return [c['text'], *(t for x in c['replies'] for t in old(x))]
def healthy(e):
    import random
    r = random.Random(2)
    if any(e['in_order'](t) != old(t) for t in (tree(r, [12, 0]) for _ in range(200))): return False
    deep = {'text': 'x', 'replies': []}
    for _ in range(5000): deep = {'text': 'x', 'replies': [deep]}
    return len(e['in_order'](deep)) == 5001
def hand():
    kids, stack = dict(A='BC', B='DE'), ['A']
    while True:
        x = stack.pop(); stack.extend(reversed(kids.get(x, '')))
        if x == 'B': return sorted('ABCDE'.index(s) for s in stack)
def slow(n): return n
def fast(n): return 1
