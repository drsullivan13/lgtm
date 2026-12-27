"""Try again, politely"""
P = dict(
  topic='System design', title='Try again, politely', hook='A retry can finish off a server that’s down.', system=True,
  takeaway=dict(say='A fix that helps one can hurt all.', why='Trying again right away is smart for one client. When a thousand do it together, they keep the server down. Wait longer each time, add some chance, and give up at some point.', where='Payments, apps that go online again, message queues, and services that call each other.'),
  idea=['When a call times out, trying again often works. But if a thousand clients all try again after one second, the server gets hit by the same wave that knocked it over.',
        'Two fixes work together. Double the longest wait each time, so pressure drops. Then pick a random moment inside that wait, so clients spread out.'],
  cue='many clients depend on something that can fail for a moment',
  viz=[dict(c=['1', '2', '4', '8'], m='a...', t='The longest wait doubles after each failure, in seconds.'),
       dict(c=['×', '', '×', '', '×'], m='a.a.a', t='Same wait for everyone: the crowd comes back together.'),
       dict(c=['×', '×', '×', '×', '×'], m='ggggg', t='Random waits: the same crowd, spread out.')],
  task='Try up to 5 times. After failure n, wait a random part of 2ⁿ seconds. If the last try fails, raise the error.',
  code=[[0, 'def call(send):'], [1, 0], [2, 1], [2, 2], [3, 3], [3, 4]],
  tiles=['for n in range(5):', 'try: return send()', 'except Timeout:', 'if n == 4: raise', 'sleep(random() * 2 ** n)',
         'sleep(2 ** n)', 'for n in range(4):', 'if n == 4: return None'],
  no=['Every client waits the same time and comes back together.', 'Gives up a try early and never raises the error.', 'Hides the failure. The caller thinks it worked.'],
  cost=dict(q='Three services call each other in a chain, and each one tries 5 times. The last one is down. How many calls can hit it?', o=['5', '15', '25', '125'], a=3,
    why='Each layer multiplies: 5 × 5 × 5. Retry in one place, not in every layer.'),
  race=dict(n=[10, 100, 1000, 10000], of='clients on their fourth wait', unit='calls in the worst second', slow='Same wait', fast='Random wait'),
  steer=dict(say='Checkout was flaky, so I wrapped every call in a retry. All green now.', code=['retry(lambda: api.get_cart(user))', 'retry(lambda: api.get_prices(cart))', 'retry(lambda: api.place_order(cart))', 'retry(lambda: api.get_receipt(order))'],
    q='Tap the retry that can hurt a customer.', a=2, why='Reading twice is harmless. If place_order went through but the reply was lost, the retry orders again. It needs a key that makes repeats safe.',
    tip='Before you accept a retry, ask what happens if the first try worked.'))

class Timeout(Exception): pass
ENV = {'Timeout': Timeout}

def test(e):
    for fails in range(7):
        slept, calls = [], []
        def send():
            calls.append(1)
            if len(calls) <= fails: raise Timeout
            return 'ok'
        e['random'], e['sleep'] = (lambda: .25), slept.append
        try: got = e['call'](send)
        except Timeout: got = 'raised'
        n = min(fails, 4)
        if got != ('ok' if fails < 5 else 'raised') or slept != [.25 * 2 ** i for i in range(n)] or len(calls) != n + 1: return False
    return True

def slow(n): return n
def fast(n):
    import collections, random
    r = random.Random(1)
    return max(collections.Counter(int(r.random() * 8) for _ in range(n)).values())
