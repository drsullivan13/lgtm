"""First item on or after a value"""
P = dict(kind='case', topic='Binary search', title='The day you were born', hook='Your thumb hurts, and the archive is only back to 2011.',
  takeaway=dict(say='Ask questions that rule out half of what’s left.', why='Twenty good questions can search a million pages. This isn’t only for lists: each time you debug, pick the check that splits the possible causes in two, not the one that’s easiest to run.', where='Finding the commit that broke something, narrowing down outages, and database indexes.'),
  idea=['The front pages are sorted by date, so a look at the middle one tells you about half of them. If it’s too early, so is everything before it. Throw that half out and look at the middle of the rest.',
        'You want the first page on or after a date. So when the middle one is late enough, don’t throw it out: it could be the first. Keep it, and drop only what’s after it.'],
  cue='the list is sorted and you want the first one that’s enough',
  viz=[dict(c=[2, 5, 7, 11, 13, 17, 19], m='...a...', t='Find the first one from 10 on. The middle is 11: late enough, so keep it.'),
       dict(c=[2, 5, 7, 11, 13, 17, 19], m='.a..ddd', t='Look at what’s before it. 5 is too early, so it’s out, with everything before it.'),
       dict(c=[2, 5, 7, 11, 13, 17, 19], m='dda.ddd', t='7 is too early as well.'),
       dict(c=[2, 5, 7, 11, 13, 17, 19], m='dddgddd', t='Only the 11 is left. Three looks for seven pages.')],
  symptom=dict(say='A newspaper archive has a “Jump to date” button. The pages are sorted, but it opens them one after another until it finds the date.',
    bars=[['250,000 pages', '1 s', 1], ['500,000 pages', '2 s', 2], ['1,000,000 pages', '4 s', 4]], after=['1 ms', '1 ms', '1 ms']),
  cost=dict(q='If each look throws out half, how many looks do a million pages need?', o=['20', '200', '1,000', '500,000'], a=0,
    why='A thousand is about ten halvings, and a million is a thousand thousands, so that’s twenty. Two million is just one more. That’s O(log n).'),
  hands=dict(q='You want the first page from day 20 or later. Tap every page you open to find it.',
    say='Always open the middle page of what’s left. If it’s before day 20, go right. If not, keep it and go left.', row='The day each page was printed',
    c=[3, 8, 12, 19, 23, 31, 40], a=[3, 4, 5], on='Look', off='Skip',
    hint=['Start with the middle of all seven pages. Is it before day 20?', '19 is too early, so three pages are left on the right. Open the middle one, then go left.'],
    why='19 is too early, so the left half is out. The middle of 23, 31 and 40 is late enough, but something before it could be too. That’s 23. Three looks, and four pages you never opened.'),
  race=dict(n=[1000, 10000, 100000, 1000000], of='pages', unit='pages opened', slow='One after another', fast='Half each time'),
  steer=dict(idea=['Look at the middle, and keep the half that has the first page on that day or later.', 'Look at the middle, and stop as soon as you hit a page from that day.', 'Jump ahead 1,000 pages at a time, then go back one by one at the end.'],
    budget=['O(log n) time. A million pages take about 20 looks.', 'O(n) time, but 1,000 times fewer looks than today.', 'O(1) time. The date tells you where the page has to be.'],
    proof=['Try days with no paper, days with many pages, and a day after the last one.', 'Try 100 days that you know had a paper, and see if it finds one.', 'Try the first and the last page, and time how long each one takes.'],
    why='Stopping at any page from that day can land you in the sports section. Jumps of 1,000 are still O(n). And if you only test days that had a paper, you never see where it lands when there’s none.', tip='Say exactly which one you want: the first, the last, or any.'),
  recall=dict(q='You halve a sorted list to find the first item that’s enough. The middle one is enough. What now?', o=['Keep it, and look before it', 'Return it, you’re done', 'Throw it out, and look before it'],
    why='It could be the first, so keep it. But an earlier one might be enough too.'),
  fix=dict(say='Done. It halves the list each time. For a million pages, it opens 20 at most, and all the dates I tried were found.',
    code=['def jump_to(days, day):', '  low, high = 0, len(days)', '  while low < high:', '    mid = (low + high) // 2', '    if days[mid] < day:', '      low = mid + 1', '    else:', '      high = mid - 1', '  return low'],
    ok=False, why='It throws out a page that could be the answer. For day 2 in 1, 2, 3 it answers 1, a day too early. Here high is the end, and not a page you’ve ruled out, so it has to be high = mid.'))

from bisect import bisect_left
import itertools
GOOD = [x.replace('high = mid - 1', 'high = mid') for x in P['fix']['code']]
def healthy(e): return all(e['jump_to'](sorted(t), d) == bisect_left(sorted(t), d) for n in range(7) for t in itertools.product((1, 3, 4), repeat=n) for d in range(6))
def claim(bad, good): return bad['jump_to']([1, 2, 3], 2) == 0 and good['jump_to']([1, 2, 3], 2) == 1
def hand():
    c = P['hands']['c']; low, high, seen = 0, len(c), []
    while low < high:
        mid = (low + high) // 2; seen.append(mid)
        if c[mid] < 20: low = mid + 1
        else: high = mid
    return sorted(seen)
def slow(n): return n
def fast(n): return n.bit_length()
