"""Majority vote with one counter"""
P = dict(
  topic='One pass', title='Landslide', hook='Count an election with one name and one number.',
  takeaway=dict(say='A clever shortcut comes with a condition. Write it down.', why='One name and one number are enough, but only if someone has more than half. The code can’t tell you when that’s not true. Put the condition in a comment, a check or a test, where the next person will see it.', where='Unique names, sorted input, “never empty” lists, and one writer at a time.'), more=['J Moore: A linear time majority vote algorithm', 'https://www.cs.utexas.edu/~moore/best-ideas/mjrty/'],
  idea=['Someone won more than half of the votes. To find out who, you don’t need a tally for everyone. Let the votes cancel out: one for A and one for B, and both are gone.',
        'Keep one name and its lead. A vote for the name adds one, any other takes one away. At zero, the next vote picks a new name. The winner has more votes than everyone else together, so they can’t be canceled out.'],
  cue='one value makes up more than half of a list',
  viz=[dict(c=['A', 'B', 'C', 'B', 'B'], m='a....', p={0: 'A 1'}, t='A leads by one.'),
       dict(c=['A', 'B', 'C', 'B', 'B'], m='dd...', p={1: 'A 0'}, t='A vote for B cancels it. Both are gone.'),
       dict(c=['A', 'B', 'C', 'B', 'B'], m='dddd.', p={3: 'C 0'}, t='C takes over, and the next B cancels that too.'),
       dict(c=['A', 'B', 'C', 'B', 'B'], m='ddddg', p={4: 'B 1'}, t='B is left standing, with 3 of 5 votes.')],
  task='One name has more than half of the votes. Return it, with one pass over the list and no table of counts.',
  code=[[0, 'def winner(votes):'], [1, 0], [1, 1], [2, 2], [3, 3], [2, 4], [1, 'return name']],
  tiles=['name, lead = None, 0', 'for vote in votes:', 'if lead == 0:', 'name = vote', 'lead += 1 if vote == name else -1',
         'if vote != name:', 'lead = 1', 'lead += vote == name'],
  no=['Changes its mind at every new name, so the last vote wins.', 'Forgets how far ahead someone was.', 'Never takes votes away, so the first name always wins.'],
  cost=dict(q='A million votes, for up to 50,000 names. How much does it keep in memory?', o=['A million votes', '50,000 counts', 'Half of the names', 'One name and one number'], a=3, why='That’s O(1), however many names there are. A table of counts would need a line for each name.'),
  race=dict(n=[10, 100, 1000, 10000], of='different names', unit='counts kept', slow='A tally for each name', fast='One name and its lead'),
  steer=dict(say='I replaced the table of counts with one counter. It finds the most common error in the log, and uses almost no memory.', q='When does this give a wrong answer without telling you?',
    o=['When the log is empty', 'When no error makes up more than half', 'When the same error comes twice in a row', 'When the log is very long'], a=1, why='It always ends with some name. Without a majority, that’s just whoever was left at the end. A promise like “more than half” is part of the algorithm.',
    tip='Ask your agent what has to be true for the clever version to work.'))

import itertools
VOTES = [(list(v), max('ABC', key=v.count)) for n in range(1, 6) for v in itertools.product('ABC', repeat=n) if max(map(v.count, 'ABC')) * 2 > n]
def test(e): return all(e['winner'](v) == name for v, name in VOTES)
def slow(n): return n
def fast(n): return 1
