"""Merge new items into a sorted list from the back"""
P = dict(kind='case', topic='Two pointers', title='Back from vacation', hook='Two weeks offline. Your phone has some catching up to do.', system=True,
  takeaway=dict(say='Do the work in the order that never undoes itself.', why='From the front, each insert moves what you just placed. From the back, everything lands once. The steps are the same, and only the order changed. Look for the order in which nothing has to move twice.', where='Data migrations, deploys, layout on a page, and deleting items while you go through a list.'),
  idea=['Putting one item into the middle of a list isn’t free. Everything after it has to move over. Do that for each new item, and the same old items move again and again.',
        'So fill the list from the back. Make room at the end, compare the last old item with the last new one, and put the later one in the last free spot. Each item moves once, straight to its final place.'],
  cue='you merge into a list that you also want to keep',
  viz=[dict(c=[10, 40, 70, '', ''], m='..a..', t='Old: 10, 40, 70, and two free spots at the end. New: 30, 50.'),
       dict(c=[10, 40, '', 70, ''], m='.a..g', p={4: '70'}, t='70 is later than 50, so 70 goes last.'),
       dict(c=[10, 40, '', 50, 70], m='.a.gg', t='50 is later than 40, so 50 is next.'),
       dict(c=[10, 30, 40, 50, 70], m='.gggg', t='Then 40, then 30. No new items left, so the 10 never had to move.')],
  symptom=dict(say='When your phone is back online, new messages go into the saved ones by time. It inserts them one by one. The chat has 100,000 old messages.',
    bars=[['1,000 new', '0.5 s', 0.5], ['2,000 new', '1 s', 1], ['4,000 new', '2 s', 2]], after=['9 ms', '9 ms', '9 ms']),
  cost=dict(q='A family chat has 400,000 old messages and 4,000 new ones. How long now?', o=['2 s', '4 s', '6 s', '8 s'], a=3,
    why='Each insert moves up to all the old messages over by one. Four times the old messages means four times the work for every insert: O(old × new). So 4 × 2 s.'),
  hands=dict(q='New messages from minute 25 and minute 45 go into this list. Which old messages have to move over?',
    say='The list stays sorted by time. A message moves if something new goes in before it.', row='The minute of each old message',
    c=[10, 20, 30, 40, 50], a=[2, 3, 4], on='Move', off='Stay',
    hint=['Where does the 25 go? Everything after that spot has to move.', 'The 25 goes between 20 and 30. The 45 comes later, so it only moves messages that move anyway.'],
    why='Everything after 25 moves: 30, 40 and 50. One by one, the 50 would move twice. From the back, you know its final place at once: two spots over.'),
  race=dict(n=[10, 100, 1000, 10000], of='old messages, and as many new', unit='moves', slow='Insert one by one', fast='Fill from the back'),
  steer=dict(idea=['Make room at the end, then fill from the back with the later of the two.', 'Add the new ones to the end, then move each one forward to its place.', 'Merge from the front, and put the earlier of the two in the first spot.'],
    budget=['O(old + new) time, and room for the new messages only.', 'O(old + new) time, and room for a second copy of the chat.', 'O(new × log old) time, since each place is found by halving.'],
    proof=['Merge new messages that are all older than anything on the phone.', 'Merge new messages that are all newer than anything on the phone.', 'Merge 4,000 new messages and check that it takes under 10 ms.'],
    why='From the front, you’d write over messages you haven’t read yet. Halving finds the place quickly, but the moving is what costs. New messages at the end are the easy case: nothing old has to move.', tip='Ask what happens when one of the two lists runs out first.'),
  recall=dict(q='You merge into a list with free room at the end. Where do you start writing?', o=['At the back, with the largest', 'At the front, with the smallest', 'In the middle, then both ways'],
    why='The free room is at the back. Writing there never covers an item you still need.'),
  fix=dict(say='Done. It fills from the back, so nothing is copied twice. I tested new messages at the end, in the middle and an empty list.',
    code=['def merge(old, new):', '  i, j = len(old) - 1, len(new) - 1', '  old.extend(new)', '  while j >= 0:', '    if old[i] > new[j]:', '      old[i + j + 1] = old[i]', '      i -= 1', '    else:', '      old[i + j + 1] = new[j]', '      j -= 1', '  return old'],
    ok=False, why='When the old messages run out first, i is −1, and in Python that quietly reads the last item. With 5 on the phone and a new 1, it crashes. Check i >= 0 first. The tests never had a new message older than all the others.'))

import itertools
GOOD = [x.replace('if old[i]', 'if i >= 0 and old[i]') for x in P['fix']['code']]
def healthy(e):
    lists = [sorted(t) for n in range(4) for t in itertools.product((1, 2, 5, 7), repeat=n)]
    return all(e['merge'](a[:], b[:]) == sorted(a + b) for a in lists for b in lists)
def claim(bad, good):
    assert bad['merge']([1, 2], [3]) == [1, 2, 3] and bad['merge']([1, 4], [3]) == [1, 3, 4] and bad['merge']([1], []) == [1] and good['merge']([5], [1]) == [1, 5]
    try: bad['merge']([5], [1])
    except IndexError: return True
def hand(): return [i for i, x in enumerate(P['hands']['c']) if x > 25]
def slow(n): return n * n
def fast(n): return 2 * n
