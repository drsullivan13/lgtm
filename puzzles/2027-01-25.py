"""Undo with a stack of small changes"""
P = dict(kind='case', topic='Stacks and queues', title='Undo, undo, undo', hook='One wrong line. Then another. Then the app was gone.',
  takeaway=dict(say='Store the change, not the whole thing.', why='A drawing is big, and one stroke is small. If you save each change and what was there before, you can go back to any point for a fraction of the memory. You also get a history for free.', where='Version control, bank ledgers, database logs, shared documents and backups.'),
  idea=['Undo takes back the newest change first, then the one before. Last in, first out: that’s a stack. Every change goes on top, and undo takes the top one off.',
        'What goes on the stack matters as much. You don’t need the whole drawing from before each step. The part that changed is enough: where it was, and what was there.'],
  cue='the newest thing has to be dealt with first',
  viz=[dict(c=['red', 'blue', 'sky'], m='..a', t='Three changes on the stack. The newest one is on top, here on the right.'),
       dict(c=['red', 'blue', 'sky'], m='..d', t='Undo takes off “sky” and puts back what was there before.'),
       dict(c=['red', 'blue', 'cat'], m='..g', t='You draw a cat, and it goes on top. “red” and “blue” are still there for later.')],
  symptom=dict(say='A drawing app saves a full copy of the picture before each change, so that you can undo everything. After a while, the phone closes the app.',
    bars=[['After 10 changes', '300 MB', 300], ['After 20 changes', '500 MB', 500], ['After 40 changes', '900 MB', 900]], after=['101 MB', '101 MB', '102 MB']),
  cost=dict(q='The phone closes apps at 1.5 GB. After how many changes is it over?', o=['60', '70', '75', '150'], a=1,
    why='10 more changes add 200 MB, so each copy is 20 MB. But it doesn’t start at zero: the app itself takes 100 MB. That leaves 1,400 MB, and 1,400 ÷ 20 is 70.'),
  hands=dict(q='You draw A, B and C, and undo twice. You draw D and E, and undo once. What’s still in the drawing?',
    say='Undo always takes back the newest change that’s still there.', row='Everything you drew',
    c=['A', 'B', 'C', 'D', 'E'], a=[0, 3], on='There', off='Gone',
    hint=['Go step by step. After A, B and C, which two do the first undos take back?', 'After two undos, only A is left. Then you add D and E, and undo once.'],
    why='The two undos take off C and then B. D and E go on top of A, and the last undo takes off E. What’s left is what’s on the stack: A, D.'),
  race=dict(n=[10, 100, 1000, 10000], of='changes of 100 dots, on a million', unit='dots saved', slow='Copy the picture', fast='Save what changed'),
  steer=dict(idea=['For each change, save the spot and what was there before, on a stack.', 'For each change, save the whole picture, but keep only the last ten.', 'For each change, save what was drawn, and draw it all again for an undo.'],
    budget=['Memory for the changes only, and O(size of one change) for each undo.', 'Memory for ten pictures, and O(size of the picture) for each undo.', 'Memory for the changes only, and O(all the changes) for each undo.'],
    proof=['Make random changes, undo them all, and compare with the picture at the start.', 'Make one change, undo it, and compare with the picture at the start.', 'Make 1,000 changes, and check that the app stays under 200 MB.'],
    why='Ten copies are still 200 MB, and the eleventh undo is gone. Drawing it all again gets slower with every change. One change can’t show if the order is right, because there’s only one to take back.', tip='Ask your agent to save what changed, not a copy of everything.'),
  recall=dict(q='You build an undo. What do you save for each step?', o=['Where it changed, and what was there', 'What the new part looks like', 'Everything, in case you need it'],
    why='To go back, you need the old value and its place. The new one is already on the screen.'),
  fix=dict(say='Done. It saves the old value of each spot that changes, and undo puts it back. Draw, undo: the picture is the same as before.',
    code=['changes = []', 'def draw(picture, spot, color):', '  changes.append((spot, picture[spot]))', '  picture[spot] = color', '', 'def undo(picture):', '  if changes:', '    spot, old = changes.pop(0)', '    picture[spot] = old'],
    ok=False, why='pop(0) takes the oldest change, not the newest. Paint one spot red and then blue, undo once, and it’s empty instead of red. It should be pop(). With a single change, the oldest and the newest are the same.'))

GOOD = [x.replace('pop(0)', 'pop()') for x in P['fix']['code']]
def healthy(e):
    import random
    r = random.Random(5)
    for _ in range(100):
        e['changes'].clear(); pic, past = [0] * 4, []
        for _ in range(30):
            if r.random() < .6: past.append(pic[:]); e['draw'](pic, r.randrange(4), r.randrange(1, 9))
            else:
                want = past.pop() if past else pic[:]; e['undo'](pic)
                if pic != want: return False
    return True
def claim(bad, good):
    out = []
    for e in (bad, good): pic = ['']; e['draw'](pic, 0, 'red'); e['draw'](pic, 0, 'blue'); e['undo'](pic); out.append(pic)
    return out == [[''], ['red']]
def hand():
    s = []
    for x in ['A', 'B', 'C', 0, 0, 'D', 'E', 0]: s.append(x) if x else s.pop()
    return ['ABCDE'.index(x) for x in s]
def slow(n): return n * 1000000
def fast(n): return n * 100
