"""Three groups, in place"""
P = dict(kind='case', topic='Two pointers', title='Three inks', hook='The poster is 400 MB. The printer has other plans.',
  takeaway=dict(say='A copy is a decision, not a default.', why='Building a new list is easy and often right. But it needs room for both, just when the data is biggest. In place saves memory and destroys the original, so choose on purpose, and say which one you want.', where='Image tools, imports of large files, phones with little memory, and big database updates.'),
  idea=['You want light dots first, then medium, then dark, without a second list. Three markers do it: light ends here, dark starts there, and one finger reads what’s in between.',
        'Light? Swap it to the light end. Dark? Swap it to the dark end, and don’t move on: the dot you got back hasn’t been read yet. Medium stays put. When the finger meets the dark part, you’re done.'],
  cue='you sort into two or three groups and memory is tight',
  viz=[dict(c=['M', 'D', 'L', 'M', 'L'], m='da...', t='Medium can stay. The next is dark, so it goes to the far end.'),
       dict(c=['M', 'L', 'L', 'M', 'D'], m='.a..d', t='The swap brought back an L. It’s new here, so read it before you move on.'),
       dict(c=['L', 'M', 'L', 'M', 'D'], m='d.a.d', t='It’s light, so it went to the front. The next one is light too.'),
       dict(c=['L', 'L', 'M', 'M', 'D'], m='ggggg', t='The last one is medium. The finger meets the dark end. Done, with no second list.')],
  symptom=dict(say='A poster printer groups the dots by ink: light, medium, dark. It fills three lists, then joins them into a new one. Big posters crash it.',
    bars=[['100 MB poster', '200 MB', 200], ['200 MB poster', '400 MB', 400], ['400 MB poster', '800 MB', 800]], after=['1 KB', '1 KB', '1 KB']),
  cost=dict(q='The bars show the extra memory. Why is it twice the poster?', o=['The three lists hold it once, and the joined list again', 'Each dot is in two of the three lists at the same time', 'The poster is read twice, once for each side of the page', 'Sorting always needs twice the memory of what it sorts'], a=0, pick=True,
    why='Every dot goes into one of the three lists, so together they’re one full copy. Joining them makes another, while the first is still there. In place, it needs neither.'),
  hands=dict(q='You just swapped the first dark dot with the last dot. Which spots haven’t you read yet?',
    say='You read from left to right. It was L, M, D, M, L. You got to the D and swapped it, and now it looks like this.', row='L is light, M is medium, D is dark',
    c=['L', 'M', 'L', 'M', 'D'], a=[2, 3], on='Read', off='Done',
    hint=['The swap put another dot in the third spot. Have you read that one before?', 'The L in the third spot came from the end, so it’s new to you. The spot after it is new too.'],
    why='The first two were read on the way. The D is where it belongs. But the L that came back from the end is new to you, so read that spot again, and then the last M.'),
  race=dict(n=[100, 1000, 10000, 100000], of='dots', unit='extra dots in memory', slow='Three lists, then join', fast='Swap in place'),
  steer=dict(idea=['Swap in place, with a marker for the light end and one for the dark end.', 'Read the poster three times, and copy one ink to the output each time.', 'Keep the three lists, but empty each one while it’s being joined.'],
    budget=['O(1) extra memory and one pass over the dots.', 'O(n) extra memory, but never more than one copy.', 'O(log n) extra memory, for sorting it in place.'],
    proof=['Compare with a normal sort on every short mix of the three inks.', 'Count the dots of each ink before and after. They should match.', 'Print the biggest poster there is, and see that it doesn’t crash.'],
    why='Copying one ink at a time is still a full copy. Emptying the lists saves one of the two, not both. The counts match even if nothing has moved, so only the order proves it.', tip='Ask for “in place” by name, and say whether the order inside a group matters.'),
  recall=dict(q='You swap an item to the end, and another comes back. What now?', o=['Read the one that came back', 'Move on to the next spot', 'Swap it with the first item'],
    why='You’ve never seen the one that came back. Skip it, and it stays wherever it landed.'),
  fix=dict(say='Done, all in place. One pass and three markers. The dots of each ink still add up on all our posters.',
    code=['def group_inks(dots):', '  light, i, dark = 0, 0, len(dots) - 1', '  while i < dark:', '    if dots[i] == "L":', '      dots[i], dots[light] = dots[light], dots[i]', '      light, i = light + 1, i + 1', '    elif dots[i] == "D":', '      dots[i], dots[dark] = dots[dark], dots[i]', '      dark -= 1', '    else:', '      i += 1', '  return dots'],
    ok=False, why='It stops one dot early. When i reaches dark, that dot hasn’t been read yet, so M, L stays M, L. It has to be <=. The counts add up anyway, because swapping never loses a dot.'))

import itertools
GOOD = [x.replace('i < dark', 'i <= dark') for x in P['fix']['code']]
def healthy(e): return all(e['group_inks'](list(t)) == sorted(t, key='LMD'.index) for n in range(7) for t in itertools.product('LMD', repeat=n))
def claim(bad, good): return bad['group_inks'](['M', 'L']) == ['M', 'L'] and good['group_inks'](['M', 'L']) == ['L', 'M']
def hand():
    dots = list('LMDML'); i = 0
    while dots[i] != 'D': i += 1
    last = 4; dots[i], dots[last] = dots[last], dots[i]; assert dots == P['hands']['c']
    return list(range(i, last))
def slow(n): return 2 * n
def fast(n): return 1
