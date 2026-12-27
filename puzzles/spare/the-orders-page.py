"""One database call per order"""
P = dict(kind='review',
  topic='Databases', title='The orders page', hook='It loads instantly. With three orders.',
  takeaway=dict(say='Count the trips, not the lines.', why='The code was short and the page was slow, because each line in the loop went to the database. Anything that leaves the program is thousands of times slower than what stays. Ask once, for everything.', where='Database queries, calls to other services, reading files, and apps on slow phones.'),
  idea=['A trip to the database costs far more than anything the code does with the answer. So when a page feels slow, count the trips before you read the logic.',
        'The classic trap is a trip inside a loop. With three test rows nobody notices. With real customers, the trips grow with the data.'],
  cue='code talks to something over a network',
  viz=[dict(c=['page', 'db'], m='ag', t='One trip: ask for the list. That’s fine.'),
       dict(c=['1', '2', '3', '4', '5', '6'], m='aaaaaa', t='A trip per row: six rows, six more trips.'),
       dict(c=['1–6', 'db'], m='ag', t='One trip for all six rows. The count stops growing.')],
  pr=dict(name='Add the orders page', say='Done! The page shows every order with the city it ships to. All tests pass and it loads instantly.',
    code=['def orders_page(shop_id):', '  orders = db.orders_for(shop_id)', '  rows = []', '  for order in orders:', '    buyer = db.customer(order.buyer_id)', '    rows.append({', '      "id": order.id,', '      "total": order.total,', '      "city": buyer.city,', '    })', '  return rows'],
    q='A big shop says this page takes ten seconds. Tap the line to blame.', a=4, why='It’s a database call inside a loop, so every order adds another trip.'),
  cost=dict(q='A shop has 200 orders. How many database calls does the page make?', o=['2', '201', '400', '40,000'], a=1, why='One call for the list, then one for each of the 200 orders.'),
  race=dict(n=[3, 20, 200, 2000], of='orders', unit='database calls', slow='The agent’s version', fast='Ask once for everyone'),
  steer=dict(wrong=['The page makes one customer call for every order.', 'The page feels slow for some shops.', 'The database is too slow for this page.'],
    change=['Fetch all the buyers in one call, then match them up.', 'Load the buyers on several threads.', 'Cache each buyer for an hour.'],
    proof=['Show me the call count is the same for 10 and 200 orders.', 'Make sure it’s fast now.', 'Run the tests again.'],
    why='It names the cause, asks for a change that removes it, and wants proof that would fail if the problem were still there. The old tests passed all along.', tip='Ask for a number that would look bad if the bug were still there.'),
  fix=dict(say='Good catch. Buyers now come in one call, keyed by ID. It’s 2 calls for 10 orders and 2 calls for 200.',
    code=['def orders_page(shop_id):', '  orders = db.orders_for(shop_id)', '  ids = {o.buyer_id for o in orders}', '  buyers = db.customers(ids)', '  return [{', '    "id": o.id,', '    "total": o.total,', '    "city": buyers[o.buyer_id].city,', '  } for o in orders]'],
    ok=True, why='Two calls at any size, the same rows in the same order, and a number to prove it. That’s a merge.'))

from types import SimpleNamespace as Obj

class DB:
    def __init__(self, n):
        self.calls, self.people = 0, {i: Obj(city=f'city {i}') for i in range(7)}
        self.orders = [Obj(id=i, total=i * 3, buyer_id=i * 5 % 7) for i in range(n)]
    def orders_for(self, shop): self.calls += 1; return self.orders
    def customer(self, i): self.calls += 1; return self.people[i]
    def customers(self, ids): self.calls += 1; return {i: self.people[i] for i in ids}

def work(e, n):
    e['db'] = db = DB(n); rows = e['orders_page'](1)
    assert rows == [{'id': o.id, 'total': o.total, 'city': db.people[o.buyer_id].city} for o in db.orders]
    return db.calls

def healthy(e): return work(e, 200) <= 3
