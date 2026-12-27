"""Buy low, sell later"""
P = dict(
  topic='One pass', title='Buy low, sell later', hook='The best trade, without trying them all.',
  takeaway=dict(say='Keep the one fact you need, not the whole past.', why='To know today’s best trade, you only need the lowest price so far. When one small summary can stand in for all the data, you can handle a stream of any length with the same bit of memory.', where='Live dashboards, sensors, running totals, and jobs that read files too big for memory.'),
  idea=['Walk through the days once. Whatever today’s price is, the best day to have bought is the cheapest one before it, so that’s the only thing to remember.',
        'The order inside the loop matters. Sell at today’s price first, then let today count as a day to buy. Swap them and you could buy and sell on the same day.'],
  cue='each step only needs the best thing seen so far',
  viz=[dict(c=[7, 3, 5, 9, 2], m='a....', p={0: 'low'}, t='Start with the first day as the cheapest.'),
       dict(c=[7, 3, 5, 9, 2], m='dg.a.', p={1: 'low', 3: 'today'}, t='By day 4 the lowest is 3. Selling at 9 makes 6.'),
       dict(c=[7, 3, 5, 9, 2], m='dd.da', p={4: 'today'}, t='Day 5 is cheaper, but there is no day left to sell. The best stays 6.')],
  task='You must buy one day and sell on a later one. Return the best profit, even if it’s a loss. There are at least two days.',
  code=[[0, 'def profit(prices):'], [1, 0], [1, 1], [2, 2], [2, 3], [1, 4]],
  tiles=['low, best = prices[0], -INF', 'for p in prices[1:]:', 'best = max(best, p - low)', 'low = min(low, p)', 'return best',
         'for p in prices:', 'low, best = prices[0], 0', 'low = p'],
  no=['Lets you buy and sell on the first day.', 'Hides a loss: when prices only fall, it says 0.', 'Remembers yesterday’s price, not the lowest.'],
  cost=dict(q='Beyond the list of n prices, how much memory does it need?', o=['O(1)', 'O(log n)', 'O(n)', 'O(n²)'], a=0, why='It keeps two numbers, low and best, however long the list is.'),
  race=dict(n=[10, 100, 1000, 10000], of='days', unit='steps', slow='Try every pair of days', fast='One pass'),
  steer=dict(say='Backtest finished. The strategy made money on every single day it traded.', code=['def signal(day):', '  high = max(prices[day - 5:day])', '  low = min(prices[day - 5:day])', '  if prices[day + 1] > high: return "buy"', '  if prices[day] < low: return "sell"'],
    q='Tap the line that explains the perfect record.', a=3, why='It reads tomorrow’s price. That works on old data, where tomorrow is already in the list, and never in real life.',
    tip='When a result looks too good, ask what the code can see that it shouldn’t.'))

def test(e):
    return all(e['profit'](ps[:]) == max(ps[j] - ps[i] for i in range(len(ps)) for j in range(i + 1, len(ps)))
               for ps in ([7, 3, 5, 9, 2], [9, 7, 4, 1], [1, 2], [2, 1], [3, 8, 1, 4], [5, 1, 4, 2, 6], [4, 4]))

def slow(n): return n * (n - 1) // 2
def fast(n): return n - 1
