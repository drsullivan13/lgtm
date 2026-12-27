"""Read Roman numerals from right to left"""
P = dict(
  topic='Parsing', title='Louis the what?', hook='XIV on the statue. Quick, which king is that?',
  takeaway=dict(say='Choose the direction that makes the next step obvious.', why='From the left, you have to look ahead. From the right, you already know what you need. If your code is full of special cases for the next item, try reading from the other end.', where='Parsers, reading dates and numbers, planning back from a deadline, and tracing errors.'), more=['F# for fun and profit: Choosing properties to test', 'https://fsharpforfunandprofit.com/posts/property-based-testing-2/'],
  idea=['Roman numerals add up, except when a smaller letter stands in front of a bigger one. Then you take it away: IX is 10 minus 1. Reading from the left, you’d have to peek at the next letter each time.',
        'Read from the right, and the next letter is one you’ve already seen. If this one is smaller than the last, take it away. If not, add it. Remembering one letter is enough.'],
  cue='what an item means depends on the one after it',
  viz=[dict(c=['X', 'I', 'V'], m='..a', p={2: '+5'}, t='Start on the right. V is 5.'),
       dict(c=['X', 'I', 'V'], m='.ad', p={1: '−1', 2: '+5'}, t='I is smaller than V, so take it away. That’s 4.'),
       dict(c=['X', 'I', 'V'], m='add', p={0: '+10', 1: '−1', 2: '+5'}, t='X is bigger than I, so add it. That’s 14.')],
  task='Turn a Roman numeral into a number. VALUE has what each letter is worth, so VALUE["X"] is 10.',
  code=[[0, 'def number(roman):'], [1, 0], [1, 1], [2, 2], [2, 3], [2, 4], [1, 'return total']],
  tiles=['total, last = 0, 0', 'for letter in reversed(roman):', 'v = VALUE[letter]', 'total += v if v >= last else -v', 'last = v',
         'for letter in roman:', 'total += v if v > last else -v', 'last = total'],
  no=['From the left, the V in IV comes too late to change the I.', 'Takes away letters that repeat, so II would be 0.', 'Compares with the sum so far. The third X in XXX would be taken away.'],
  cost=dict(q='A numeral has n letters. How many times does this look up a value?', o=['log n', 'n', '2n', 'n²'], a=1, why='Once for each letter. It remembers the last value, so it never has to look back or ahead.'),
  race=dict(n=[10, 100, 1000, 10000], of='letters', unit='letters read', slow='Cut off the first letter each time', fast='One pass from the right'),
  steer=dict(say='I wrote the converter, and checked it: every number from 1 to 3,999 becomes a numeral and comes back the same.', q='What does that check not tell you?',
    o=['If 4 becomes IV', 'If 1,000 works', 'If two numbers get the same numeral', 'If it returns a number'], a=0, why='There and back again only shows that the two directions agree. If both use IIII for 4, it comes back as 4 and everything is green. Check a few against a source you trust.',
    tip='If your agent wrote both sides, check one of them against something else.'))

ENV = {'VALUE': dict(I=1, V=5, X=10, L=50, C=100, D=500, M=1000)}
def test(e): return all(e['number'](r) == n for r, n in dict(I=1, II=2, IV=4, IX=9, XIV=14, XXX=30, XLIX=49, LXI=61, XCIV=94, CDXLIV=444, MMXXVII=2027).items())
def slow(n): return n * (n + 1) // 2
def fast(n): return n
