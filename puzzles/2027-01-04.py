"""The two items that come closest to a total"""
P = dict(kind='case', topic='Two pointers', title='Spend the gift card', hook='Forty dollars, two items, and nothing left behind.',
  takeaway=dict(say='Use what you already know about the data.', why='The prices were sorted, and the slow code ignored it. Order is a promise that lets you rule out many options with one look. Before you add a cache or a server, ask what’s already true about the input.', where='Indexes, sorted feeds, IDs that go up with time, and data that arrives in order.'),
  idea=['Put one finger on the cheapest item and one on the priciest. Too much money? The pricey one has to go, because even the cheapest partner was too much for it.',
        'Still room on the card? Then the cheap one is done: it already had the best partner that’s left. Every look rules out one item for good, so n items take n looks.'],
  cue='the list is sorted and you want two things that fit together',
  viz=[dict(c=[2, 5, 9, 12, 18], m='a...a', t='The card has 20. 2 + 18 is exactly 20, so look no further. Now try 16.'),
       dict(c=[2, 5, 9, 12, 18], m='a..ad', t='18 is out: even with the 2, it’s over 16. Next, 2 + 12 is 14, which fits.'),
       dict(c=[2, 5, 9, 12, 18], m='da.ad', t='The 2 has had its best partner, so it’s out. 5 + 12 is 17, over by one.'),
       dict(c=[2, 5, 9, 12, 18], m='dggdd', t='12 is out. 5 + 9 is 14 again. Four looks, not ten pairs.')],
  symptom=dict(say='“Use it up” finds the two items that come closest to a gift card without going over. The products are already sorted by price.',
    bars=[['500 products', '0.5 s', 0.5], ['1,000 products', '2 s', 2], ['2,000 products', '8 s', 8]], after=['1 ms', '1 ms', '2 ms']),
  cost=dict(q='The page gives up after 32 seconds. How big can the shop get?', o=['3,000 products', '4,000 products', '8,000 products', '32,000 products'], a=1,
    why='Twice the products, four times the wait: O(n²), because it tries every pair. From 8 s to 32 s is one more four, so that’s only one more doubling.'),
  hands=dict(q='You have a $40 gift card. Tap the two items that use up the most of it.',
    say='Together they can’t cost more than $40. The prices are sorted, so start with a finger at each end.', row='Prices in dollars',
    c=[3, 8, 14, 21, 30, 42], a=[1, 4], on='Buy', off='Skip',
    hint=['The 42 is too much on its own. So what’s the best partner for the 30?', '3 + 30 is 33. There’s room for something bigger than the 3.'],
    why='8 + 30 is 38. The 42 goes first, since it’s too much alone. Then 3 + 30 fits, so the 3 is done. 8 + 30 fits better, and nothing after it does.'),
  race=dict(n=[10, 100, 1000, 10000], of='products', unit='pairs tried', slow='Try every pair', fast='Close in from both ends'),
  steer=dict(idea=['Start at both ends. Over the limit, drop the pricey one. Under it, drop the cheap one.', 'Start at the priciest that fits. Add the priciest that fits in what’s left.', 'Start both at the cheap end. Move whichever one adds less, until it’s over.'],
    budget=['O(n) time and two positions. The list is already sorted.', 'O(n log n) time, because the list has to be sorted again first.', 'O(n) time, with a set that holds all the prices you’ve seen.'],
    proof=['Compare it with every pair on thousands of small random shops.', 'Check that the total it finds is never more than the card has.', 'Try the ten most popular gift cards and look at the totals.'],
    why='Taking the priciest first is greedy: with 38, 21 and 19 and a $40 card, it takes 38 and stops. A total under the limit can still be a bad answer. Only the slow version knows the best one.', tip='Tell your agent what’s already sorted. It changes the best answer.'),
  recall=dict(q='A finger at each end of a sorted list. The sum is too big. Which one moves?', o=['The one at the big end', 'The one at the small end', 'Both, one step each'],
    why='The big one had the smallest partner there is and was still too much. It can’t be in any answer.'),
  fix=dict(say='Done. One finger from each end, and it stops when they meet. 2,000 products take 2 ms.',
    code=['def use_up(prices, card):', '  left, right = 0, len(prices) - 1', '  best = 0', '  while left < right:', '    total = prices[left] + prices[right]', '    if total > card:', '      right -= 1', '    else:', '      best = max(best, total)', '      left += 1', '  return best'],
    ok=True, why='It never pairs an item with itself, it remembers the best total that fits, and each step drops an item that can’t do better. If no two items fit, it says 0. Ship it.'))

import itertools
def healthy(e):
    return all(e['use_up'](sorted(t), card) == max([a + b for a, b in itertools.combinations(t, 2) if a + b <= card], default=0)
               for n in range(2, 6) for t in itertools.product((1, 3, 4, 8), repeat=n) for card in (1, 5, 7, 9, 20))
def hand():
    c = P['hands']['c']; fits = [(c[i] + c[j], [i, j]) for i in range(6) for j in range(i + 1, 6) if c[i] + c[j] <= 40]
    top = [x for x in fits if x[0] == max(fits)[0]]; assert len(top) == 1; return top[0][1]
def slow(n): return n * (n - 1) // 2
def fast(n): return n - 1
