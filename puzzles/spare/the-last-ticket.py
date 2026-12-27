"""One seat, fifty buyers"""
P = dict(kind='review',
  topic='Concurrency', title='The last ticket', hook='One seat left. Fifty thumbs on the button.',
  takeaway=dict(say='Between checking and acting, the world can change.', why='The seat was free when you looked, and gone when you saved. When many people share something, check and change it in one step, and let the database be the referee.', where='Tickets, stock, usernames, bank balances, coupons, and two people editing one page.'),
  idea=['Code reads top to bottom, but real life doesn’t. Between the line that checks and the line that saves, someone else can run the very same code.',
        'The cure is to check and change in a single step that the database does for you. Either you got the seat or you didn’t. There’s no gap to fall into.'],
  cue='two people can do the same thing at the same moment',
  viz=[dict(c=['seats: 1'], m='g', t='One seat left.'),
       dict(c=['Ana: 1', 'Ben: 1'], m='aa', t='Ana and Ben both look. Both see one seat.'),
       dict(c=['Ana ✓', 'Ben ✓'], m='aa', t='Both save “0 left”. Two tickets, one seat, one awkward evening.')],
  pr=dict(name='Sell tickets', say='Ticket sales work. I bought one, and the count went from 100 to 99.',
    code=['def buy(event, user):', '  seats = db.seats_left(event)', '  if seats == 0:', '    return "sold out"', '  payment = bank.charge(user, PRICE)', '  db.add_ticket(event, user, payment)', '  email.send_ticket(user)', '  db.set_seats_left(event, seats - 1)', '  return "ok"'],
    q='A 100-seat show sold 130 tickets. Tap the line that saves an old number.', a=7, why='seats was read before the payment. By now other people have bought, and this writes over their change.'),
  cost=dict(q='One seat is left and 50 people tap Buy in the same second. At worst, how many get charged?', o=['1', '2', '25', '50'], a=3, why='If all 50 read “1 left” before anyone saves, all 50 get past the check.'),
  race=dict(n=[2, 10, 50, 200], of='people after the last seat', unit='people charged', slow='The agent’s version', fast='Take the seat first'),
  steer=dict(wrong=['The count is read, then saved later, so buyers overwrite each other.', 'Too many people are buying at once.', 'The seat count is sometimes wrong.'],
    change=['Take the seat in one database step that fails at zero, before charging.', 'Read the count again right before saving it.', 'Make each buyer wait a random moment first.'],
    proof=['Add a test where 50 buyers race for one seat and one gets it.', 'Add a test where one buyer gets one seat.', 'Buy a ticket and check the count.'],
    why='Reading again only makes the gap smaller. A race needs a test that races, because one buyer at a time always works.', tip='For anything shared, ask for a test with many users at once.'),
  fix=dict(say='take_seat now subtracts one only if a seat is left, and says whether it did. In the test, 50 buyers race and one gets in.',
    code=['def buy(event, user):', '  if not db.take_seat(event):', '    return "sold out"', '  try:', '    payment = bank.charge(user, PRICE)', '  except PaymentFailed:', '    db.give_back_seat(event)', '    return "payment failed"', '  db.add_ticket(event, user, payment)', '  email.send_ticket(user)', '  return "ok"'],
    ok=True, why='The seat is taken in one step before any money moves, and a failed payment gives it back. The test races, too.'))

class PaymentFailed(Exception): pass
ENV = {'PaymentFailed': PaymentFailed, 'PRICE': 30}

def work(e, n, broke=()):
    """n buyers who all look before anyone saves."""
    class DB:
        left, tickets = 1, []
        def seats_left(self, ev): return 1
        def set_seats_left(self, ev, x): self.left = x
        def take_seat(self, ev):
            if self.left == 0: return False
            self.left -= 1; return True
        def give_back_seat(self, ev): self.left += 1
        def add_ticket(self, *a): self.tickets.append(a)
    class Bank:
        charged = 0
        def charge(self, user, price):
            if user in broke: raise PaymentFailed
            self.charged += 1; return 1
    class Email:
        def send_ticket(self, user): pass
    db, bank = DB(), Bank(); db.tickets = []
    e.update(db=db, bank=bank, email=Email())
    said = [e['buy']('show', u) for u in range(n)]
    assert said.count('ok') == bank.charged == len(db.tickets)
    return bank.charged

def healthy(e): return work(e, 50) == 1 and work(e, 50, broke={0, 1}) == 1
