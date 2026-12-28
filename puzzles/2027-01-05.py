"""The biggest area between two poles"""
P = dict(kind='case', topic='Two pointers', title='The outdoor movie', hook='Forty poles, one bedsheet, and it’s getting dark.',
  takeaway=dict(say='Find the bottleneck. Improving anything else does nothing.', why='The sheet hangs from the shorter pole, so a taller partner can’t help. Systems work the same way: the slowest part sets the limit, and work on the other parts is wasted until that one changes.', where='Slow pages, build times, networks, teams that wait for one review, and factories.'),
  idea=['Yesterday the list was sorted, so you knew which finger to move. Today it isn’t, but you can still rule things out. Start with the widest pair of poles. From there it only gets narrower.',
        'The sheet hangs from the shorter pole. Keep that pole and move the other one, and the sheet gets narrower but never taller. So the shorter pole has seen its best. Let it go.'],
  cue='the worse of two ends decides the result',
  viz=[dict(c=[3, 7, 2, 6, 4], m='a...a', t='4 steps wide, and the shorter pole is 3. That’s 12.'),
       dict(c=[3, 7, 2, 6, 4], m='da..a', t='The 3 has seen its best. Move in from there: 3 wide and 4 tall is 12 again.'),
       dict(c=[3, 7, 2, 6, 4], m='da.ad', t='Now the 4 is the shorter one. Let it go: 2 wide and 6 tall is 12 once more.'),
       dict(c=[3, 7, 2, 6, 4], m='dgadd', t='Then the 6 goes. 1 × 2 is 2. The best is 12, after four looks.')],
  symptom=dict(say='A campsite app finds the two poles that hold the biggest movie sheet. The poles are one step apart, and the sheet can’t be taller than the shorter one.',
    bars=[['300 poles', '0.9 s', 0.9], ['600 poles', '3.6 s', 3.6], ['1,200 poles', '14.4 s', 14.4]], after=['1 ms', '1 ms', '2 ms']),
  cost=dict(q='You give it a server that’s four times faster. How many poles can it do in 14.4 s now?', o=['1,500', '2,400', '3,600', '4,800'], a=1,
    why='It’s O(n²): twice the poles, four times the work. So four times the speed buys only twice the poles. That’s why a bigger server rarely saves slow code.'),
  hands=dict(q='Tap the two poles that hold the biggest movie sheet.',
    say='Its width is the number of steps between the two poles. Its height is the shorter pole. Multiply them.', row='The height of each pole, one step apart',
    c=[2, 6, 3, 5, 4, 1], a=[1, 4], on='Hang', off='Skip',
    hint=['The two tallest poles are close together, so that sheet is narrow. Try a wider pair.', 'One of them is the 6. Try it with each pole on its right.'],
    why='The 6 and the 4 are three steps apart, and 3 × 4 is 12. The two tallest, 6 and 5, are only two steps apart: 10. The widest pair hangs from the 1, so it’s just 5.'),
  race=dict(n=[10, 100, 1000, 10000], of='poles', unit='pairs measured', slow='Measure every pair', fast='Drop the shorter pole'),
  steer=dict(idea=['Start with the outer two. Always move in from the shorter one, and keep the best.', 'Sort the poles by height, then use the two tallest that aren’t neighbors.', 'Start with the outer two. Move whichever side has the taller neighbor.'],
    budget=['O(n) time, with one look for each pole, and no extra lists.', 'O(n log n) time, since the poles have to be in order of height.', 'O(n) time, with a second list for the tallest pole so far.'],
    proof=['Compare it with every pair on small random campsites, short poles too.', 'Check the real campsite and measure the sheet it picks by hand.', 'Check a campsite where all the poles have the same height.'],
    why='Sorting by height throws away the distance, and that’s half of the answer. A taller neighbor is a hunch, not a reason. And when all poles are equal, the widest pair always wins, so that test is too kind.', tip='Ask your agent why it’s safe to skip something. “Usually” isn’t a reason.'),
  recall=dict(q='An area is as wide as two ends and as tall as the shorter one. Which end can you drop?', o=['The shorter one', 'The taller one', 'The one with the lower neighbor'],
    why='Every other partner is closer, and none can lift the height above the short one. It has already done its best.'),
  fix=dict(say='Done. It closes in from both ends and checks each pole once. Our campsite with equal poles gives the right sheet.',
    code=['def biggest_sheet(poles):', '  left, right = 0, len(poles) - 1', '  best = 0', '  while left < right:', '    height = min(poles[left], poles[right])', '    best = max(best, height * (right - left))', '    if poles[left] > poles[right]:', '      left += 1', '    else:', '      right -= 1', '  return best'],
    ok=False, why='It lets go of the taller pole. With 1, 5, 5 it drops a 5 first and answers 2, not 5. It has to be <, so the shorter one goes. With equal poles, either one can go, so the test couldn’t tell.'))

import itertools
GOOD = [x.replace('poles[left] > poles[right]', 'poles[left] < poles[right]') for x in P['fix']['code']]
def best(t): return max((min(t[i], t[j]) * (j - i) for i in range(len(t)) for j in range(i + 1, len(t))), default=0)
def healthy(e): return all(e['biggest_sheet'](list(t)) == best(t) for n in range(2, 7) for t in itertools.product((1, 2, 5), repeat=n))
def claim(bad, good): return bad['biggest_sheet']([1, 5, 5]) == 2 and good['biggest_sheet']([1, 5, 5]) == 5 and bad['biggest_sheet']([4] * 5) == 16
def hand():
    c = P['hands']['c']; top = [[i, j] for i in range(6) for j in range(i + 1, 6) if min(c[i], c[j]) * (j - i) == best(c)]
    assert len(top) == 1; return top[0]
def slow(n): return n * (n - 1) // 2
def fast(n): return n - 1
