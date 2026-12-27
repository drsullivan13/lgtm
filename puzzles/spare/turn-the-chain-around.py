"""Reverse a linked list"""
P = dict(
  topic='Linked lists', title='Turn the chain around', hook='Three names, one loop, no lost links.',
  takeaway=dict(say='Save what you’re about to overwrite.', why='Turn one link around, and the way to the rest is gone. Before you change something in place, keep whatever you still need to finish. It’s one extra line, and it’s the one people forget.', where='Swapping values, moving files, data migrations, renaming things, and config changes.'),
  idea=['Each link only knows the next one. To reverse the chain, visit each link and point it at the one before it.',
        'The moment you change a link, you lose the way forward. So save the rest of the chain first, then turn the link, then step.'],
  cue='you have to rewire links without copying them',
  viz=[dict(c=['A', 'B', 'C'], m='a..', p={0: 'head', 1: 'rest'}, t='Save the way to B before you touch A.'),
       dict(c=['A', 'B', 'C'], m='ga.', p={0: 'prev', 1: 'head', 2: 'rest'}, t='A now ends the chain. Turn B to point at A.'),
       dict(c=['A', 'B', 'C'], m='ggg', p={2: 'prev'}, t='C points at B. prev is the new front.')],
  task='Reverse a linked list in place and return its new first link. The list may be empty.',
  code=[[0, 'def reverse(head):'], [1, 0], [1, 1], [2, 2], [2, 3], [2, 4], [1, 'return prev']],
  tiles=['prev = None', 'while head:', 'rest = head.next', 'head.next = prev', 'prev, head = head, rest',
         'while head.next:', 'prev, head = head, head.next', 'prev = head'],
  no=['Stops one link early, and crashes on an empty list.', 'By now next points backward, so the loop walks the wrong way.', 'Starts by pointing the first link at itself.'],
  cost=dict(q='The chain has n links. How much extra memory does this use?', o=['O(n)', 'O(log n)', 'O(1)', 'O(n log n)'], a=2, why='Three names, whatever the length. Copying the values into a list would take O(n).'),
  race=dict(n=[10, 100, 1000, 10000], of='links', unit='extra values held', slow='Copy into a list', fast='Turn the links'),
  steer=dict(say='I removed the deleted users from the list while looping over it.', code=['def clean(users):', '  for user in users:', '    if user.deleted:', '      users.remove(user)', '  return users'],
    q='Two deleted users in a row, and one survives. Tap the line at fault.', a=3, why='Removing an item shifts the rest left, and the loop steps right over the next one. Build a new list of the users to keep.',
    tip='When an agent changes something while reading it, ask what gets skipped.'))

class Link:
    def __init__(self, v, next=None): self.v, self.next = v, next

def test(e):
    for n in range(5):
        links = [Link(i) for i in range(n)]
        for a, b in zip(links, links[1:]): a.next = b
        at, seen = e['reverse'](links[0] if n else None), []
        while at and len(seen) <= n: seen.append(at); at = at.next
        if seen != links[::-1]: return False
    return True

def slow(n): return n
def fast(n): return 3
