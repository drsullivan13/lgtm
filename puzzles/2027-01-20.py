"""A table of sorted lists: value at a point in time"""
P = dict(kind='case', topic='Hashing', title='What did milk cost?', hook='A customer says it was cheaper in March. Prove it.',
  takeaway=dict(say='Match the structure to the question.', why='A table is great for “which one?” and useless for “what was it before?”. No structure is best at everything. List the questions you’ll ask most often, then choose. Two simple ones together are fine.', where='Price history, permissions over time, version control, and picking database indexes.'),
  idea=['You want the price of one product on one day. That’s two questions, and they need two tools. Which product? That’s an exact match, so a table finds it in one look.',
        'Which price? You rarely ask for the very day it changed. You want the last change up to that day. A table can’t do “the last one before”. But the changes are in order, and you know what to do with a sorted list.'],
  cue='you look up one thing exactly, and another by “the latest before”',
  viz=[dict(c=['bread', 'milk', 'eggs', 'rice'], m='.g..', t='What was milk on day 50? First, one look in the table to find milk.'),
       dict(c=['day 1', 'day 20', 'day 44', 'day 61'], m='..a.', t='It has a list of the days when its price changed. Halve it.'),
       dict(c=['day 1', 'day 20', 'day 44', 'day 61'], m='ddgd', t='The last change up to day 50 is from day 44. That’s your price.')],
  symptom=dict(say='A shop keeps every price change in one long list. To see what a product cost on some day, it reads the whole list.',
    bars=[['1 year of changes', '0.3 s', 0.3], ['2 years', '0.6 s', 0.6], ['4 years', '1.2 s', 1.2]], after=['1 ms', '1 ms', '1 ms']),
  cost=dict(q='A receipt from last year has 25 products. After 4 years, how long does it take to check it?', o=['1.2 s', '5 s', '12 s', '30 s'], a=3,
    why='The time for one lookup is O(all changes), whatever the product. 25 products read the same list 25 times: 25 × 1.2 s. A small loop around a slow lookup is how pages die.'),
  hands=dict(q='The price of milk changed on these days. Which change set the price on day 90?',
    say='A new price counts from the day it changed, and it stays until the next change.', row='Days when the price changed',
    c=[1, 20, 44, 61, 90, 120], a=[4], on='This', off='No',
    hint=['Go to the last change that isn’t after day 90.', 'A price that changes on day 90 already counts on day 90.'],
    why='A price that changes on day 90 counts on day 90. On day 89 it would be the one from day 61. Decide this before you write the code, because it’s where most of these searches go wrong.'),
  race=dict(n=[1000, 10000, 100000, 1000000], of='price changes, 100 for each product', unit='changes read', slow='Read the whole list', fast='Table, then halve'),
  steer=dict(idea=['A table from product to its changes, in order of day. Then halve the days.', 'A table from product and day to the price. Then one look finds any price.', 'One list of all the changes, in order of day. Then halve it to find the day.'],
    budget=['O(log c) time, for c changes of one product, and one entry for each change.', 'O(1) time, and an entry for every product on every day, changed or not.', 'O(log n) time, for n changes in the shop, and one entry for each change.'],
    proof=['Ask for the day of a change, the day before it, and a day before the first one.', 'Ask for today’s price of every product, and compare with what’s on the shelf.', 'Ask for the price of milk on a day in March, and compare with a receipt.'],
    why='One entry for each day fills up with prices that didn’t change. One long list finds the day, but the last change on it is probably for some other product. And today’s price only tests the end of the list.', tip='Split a slow question into its parts. Each may need another tool.'),
  recall=dict(q='What can’t you ask a hash table quickly?', o=['The last entry before some day', 'If some key has an entry at all', 'What’s stored for an exact key'],
    why='A table knows nothing about order. For “before” and “after”, you want something sorted.'),
  fix=dict(say='Done. One look for the product, then it halves the days. It returns None if the product wasn’t sold yet.',
    code=['def price_on(product, day):', '  days, prices = history[product]', '  i = bisect_left(days, day)', '  if i == 0:', '    return None', '  return prices[i - 1]'],
    ok=False, why='bisect_left stops before an equal day. On day 90, the day of the change, you still get the old price. And on the day a product arrives, it says None. It needs bisect_right, which stops after it.'))

from bisect import bisect_left, bisect_right
ENV = {'bisect_left': bisect_left, 'bisect_right': bisect_right}
GOOD = [x.replace('bisect_left', 'bisect_right') for x in P['fix']['code']]
def healthy(e):
    import itertools
    for n in range(1, 5):
        for t in itertools.combinations((1, 3, 4, 7, 9), n):
            e['history'] = {'milk': (list(t), [x * 10 for x in t])}
            if any(e['price_on']('milk', d) != max((x * 10 for x in t if x <= d), default=None) for d in range(12)): return False
    return True
def claim(bad, good):
    for e in (bad, good): e['history'] = {'milk': ([1, 61, 90], [5, 6, 7])}
    return bad['price_on']('milk', 90) == 6 and good['price_on']('milk', 90) == 7 and bad['price_on']('milk', 1) is None
def hand(): return [max(i for i, d in enumerate(P['hands']['c']) if d <= 90)]
def slow(n): return n
def fast(n): return 1 + (100).bit_length()
