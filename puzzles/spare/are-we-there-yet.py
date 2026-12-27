"""Polling without mercy"""
P = dict(kind='review',
  topic='Load', title='Are we there yet?', hook='The most annoying kid in the back seat is a loop.',
  takeaway=dict(say='Be a good guest on someone else’s server.', why='A loop that asks as fast as it can works well for one person. With a thousand, it’s an attack you wrote yourself. Always ask how your code behaves when everyone runs it at the same moment.', where='Status pages, chat apps, sync tools, calls to other companies, and phones that reconnect.'),
  idea=['Asking a server “are you done?” is cheap once. In a tight loop, one waiting person turns into hundreds of requests, and a crowd turns into an outage.',
        'Wait a little, then a little longer each time. Short jobs still feel quick, long jobs make few calls, and a limit makes sure the loop ends.'],
  cue='code waits for something it doesn’t control',
  viz=[dict(c=['?', '?', '?', '?', '?', '?', '?', '?'], m='aaaaaaaa', t='Asking nonstop: eight calls, and it’s still the first second.'),
       dict(c=['?', '', '?', '', '', '', '?', ''], m='a.a...a.', t='Backing off: ask, wait 1, ask, wait 2, ask, wait 4.'),
       dict(c=['1', '2', '4', '8', '16', '30'], m='aaaaag', t='The wait doubles until it reaches a cap.')],
  pr=dict(name='Wait for the yearly report', say='The page now waits for the report and downloads it the moment it’s ready. It feels great.',
    code=['def wait_for_report(job):', '  started = now()', '  while now() - started < 600:', '    status = api.status(job)', '    if status == "done":', '      return api.download(job)', '    if status == "failed":', '      raise ReportFailed(job)', '    sleep(0.01)', '  raise TimedOut(job)'],
    q='It’s January 1, everyone wants their yearly report, and the API is down. Tap the line that did it.', a=8, why='A hundredth of a second between calls means up to 100 calls a second for each person waiting.'),
  cost=dict(q='200 people wait for a report that takes a minute. At most, how many status calls is that?', o=['12,000', '120,000', '1.2 million', '12 million'], a=2, why='100 a second × 60 seconds × 200 people is 1.2 million.'),
  race=dict(n=[5, 30, 120, 500], of='seconds until it’s ready', unit='status calls', slow='The agent’s version', fast='Wait longer each time'),
  steer=dict(wrong=['It asks up to 100 times a second for each person waiting.', 'The API can’t handle real traffic.', 'The loop never ends.'],
    change=['Wait 1 second, then double it each time, up to 30.', 'Raise the API’s limits for January.', 'Stop after 10 tries.'],
    proof=['Show me how many calls a 60-second report makes.', 'Show me that the report downloads.', 'Show me that the loop ends.'],
    why='Counting the calls is the only check that sees this problem. The report downloads either way.', tip='When code waits, ask how many times it asks.'),
  fix=dict(say='It backs off now: 1 second, 2, 4, up to 30. A 60-second report makes 7 calls.',
    code=['def wait_for_report(job):', '  started, wait = now(), 1', '  while now() - started < 600:', '    status = api.status(job)', '    if status == "done":', '      return api.download(job)', '    sleep(wait)', '    wait = min(wait * 2, 30)', '  raise TimedOut(job)'],
    ok=False, why='Look at what disappeared. The check for “failed” is gone, so a broken report now keeps people waiting ten minutes. Read the lines an agent removes, not only the ones it adds.'))

class ReportFailed(Exception): pass
class TimedOut(Exception): pass
ENV = {'ReportFailed': ReportFailed, 'TimedOut': TimedOut}
GOOD = ['def wait_for_report(job):', '  started, wait = now(), 1', '  while now() - started < 600:', '    status = api.status(job)', '    if status == "done":', '      return api.download(job)', '    if status == "failed":', '      raise ReportFailed(job)', '    sleep(wait)', '    wait = min(wait * 2, 30)', '  raise TimedOut(job)']

def run(e, ready, end='done'):
    clock, calls = [0], [0]
    class API:
        def status(self, job): calls[0] += 1; return end if clock[0] >= ready else 'running'
        def download(self, job): return 'pdf'
    def sleep(s): clock[0] = round(clock[0] + s, 4)
    e.update(api=API(), now=lambda: clock[0], sleep=sleep)
    try: got = e['wait_for_report'](1)
    except (ReportFailed, TimedOut) as x: got = type(x).__name__
    return got, calls[0], clock[0]

def work(e, n):
    got, calls, _ = run(e, n); assert got == 'pdf'; return calls

def healthy(e):
    got, _, clock = run(e, 5, 'failed')
    return work(e, 60) == 7 and got == 'ReportFailed' and clock < 40 and run(e, 9999)[0] == 'TimedOut'
