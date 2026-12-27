"""The export that eats all the memory"""
P = dict(kind='review',
  topic='Memory', title='The nightly export', hook='Works on 500 rows. Tonight there are 8 million.',
  takeaway=dict(say='Let data flow through. Don’t collect it first.', why='If each row can be handled alone, there’s no need to hold them all. A program that streams uses the same memory on its worst day as on its first. It also shows results sooner.', where='Exports, video, file uploads, log processing, and answers that appear word by word.'),
  idea=['You can move a lake through a garden hose. You don’t need a bucket the size of the lake. Code that handles one row at a time uses the same memory for ten rows or ten million.',
        'A stream hands you rows as you ask for them. It can only be read once, and some innocent-looking code will quietly fill the bucket.'],
  cue='the data could be bigger than the machine’s memory',
  viz=[dict(c=['1', '2', '3', '4', '5', '6'], m='aaaaaa', t='The bucket: every row is in memory before the first one is written.'),
       dict(c=['1', '2', '3', '4', '5', '6'], m='dda...', t='The hose: row 3 is in memory. Rows 1 and 2 are written and gone.'),
       dict(c=['1', '2', '3', '4', '5', '6'], m='dddddg', t='Same file at the end, and never more than one row held.')],
  pr=dict(name='Export events every night', say='The export is ready. I ran it on a sample of 500 events and the file looks perfect.',
    code=['def export_events(path, day):', '  total = 0', '  with open(path, "w") as out:', '    out.write(HEADER)', '    events = list(db.stream(day))', '    for event in events:', '      out.write(to_csv(event))', '      total += 1', '  log.info("exported %d", total)', '  return total'],
    q='At night the job gets killed for using too much memory. Tap the line to blame.', a=4, why='list() reads the whole stream into memory before the loop writes a single line.'),
  cost=dict(q='An event is about 1 KB, and a busy day has 8 million. How much memory does it need?', o=['80 MB', '800 MB', '8 GB', '80 GB'], a=2, why='8 million times 1 KB is 8 GB. The sample needed half a megabyte, so nothing looked wrong.'),
  race=dict(n=[10, 100, 1000, 10000], of='events', unit='events held at once', slow='The agent’s version', fast='One at a time'),
  steer=dict(wrong=['list() holds the whole day in memory before writing.', 'The job crashes at night.', 'Writing one line at a time is slow.'],
    change=['Loop over the stream directly, one event at a time.', 'Run it on a machine with more memory.', 'Export the first million events only.'],
    proof=['Show me peak memory for 1,000 and 1,000,000 events.', 'Check that the file opens.', 'Time it on the sample again.'],
    why='A bigger machine only moves the day it breaks. Asking for memory at two sizes shows whether it still grows.', tip='Ask for the same measurement at two sizes. A flat line is the proof.'),
  fix=dict(say='Fixed! It streams now. I also added a handy log line at the start with the number of events.',
    code=['def export_events(path, day):', '  total = 0', '  with open(path, "w") as out:', '    out.write(HEADER)', '    events = db.stream(day)', '    log.info("found %d", len(list(events)))', '    for event in events:', '      out.write(to_csv(event))', '      total += 1', '  log.info("exported %d", total)', '  return total'],
    ok=False, why='The handy log line calls list() again, so it still fills the memory. It also uses up the stream, so the loop finds nothing and the file has only a header.'))

import io

def work(e, n):
    live = [0, 0]
    class Event:
        def __init__(self, i): self.i = i; live[0] += 1; live[1] = max(live)
        def __del__(self): live[0] -= 1
    class File(io.StringIO):
        def close(self): e['text'] = self.getvalue(); super().close()
    class DB:
        def stream(self, day): return (Event(i) for i in range(n))
    class Log:
        def info(self, *a): pass
    e.update(db=DB(), log=Log(), HEADER='id\n', to_csv=lambda ev: f'{ev.i}\n', open=lambda *a: File())
    assert e['export_events']('x', 1) == n and e['text'] == 'id\n' + ''.join(f'{i}\n' for i in range(n))
    return live[1]

GOOD = ['def export_events(path, day):', '  total = 0', '  with open(path, "w") as out:', '    out.write(HEADER)', '    for event in db.stream(day):', '      out.write(to_csv(event))', '      total += 1', '  log.info("exported %d", total)', '  return total']
def healthy(e): return work(e, 1000) <= 3
