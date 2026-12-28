"""Choosing the key: same letters, any order"""
P = dict(kind='case', topic='Hashing', title='Seven letters, no vowels', hook='The game says there’s a word in there. It takes its time.',
  takeaway=dict(say='Give equal things one standard form.', why='Sorted letters turn a hard question, “are these the same letters?”, into an easy one, “are these equal?”. Do it once, when the data comes in, and no other code has to think about it again.', where='Email addresses, phone numbers, time zones, search words, and links with extra parts.'),
  idea=['You have some letters and want every word that uses exactly those. Trying all the orders gets out of hand: 7 letters have 5,040. The trick is a key that doesn’t care about order.',
        'Sort the letters. “tea”, “eat” and “ate” all become “aet”. Do that once for the whole dictionary, and group the words by key. From then on, finding the words is one look.'],
  cue='things count as the same even when their order is different',
  viz=[dict(c=['tea', 'tan', 'eat', 'net', 'ant'], m='a....', p={0: 'aet'}, t='Sort the letters of “tea”, and you get aet. That’s its key.'),
       dict(c=['tea', 'tan', 'eat', 'net', 'ant'], m='gaga.', p={0: 'aet', 1: 'ant', 2: 'aet', 3: 'ent'}, t='“eat” gets the same key, so they share a drawer.'),
       dict(c=['tea', 'tan', 'eat', 'net', 'ant'], m='dgddg', p={1: 'ant', 4: 'ant'}, t='Your letters are n, a, t. Sorted: ant. One look, two words.')],
  symptom=dict(say='A word game finds every word that uses all of your letters. It tries each order of the letters, and checks if it’s in the dictionary.',
    bars=[['6 letters', '7 ms', 7], ['7 letters', '50 ms', 50], ['8 letters', '400 ms', 400]], after=['1 ms', '1 ms', '1 ms']),
  cost=dict(q='A new mode has 10 letters. How long will that take?', o=['0.6 s', '3.2 s', '36 s', '6 minutes'], a=2,
    why='7 letters took 7 times as long as 6, and 8 took 8 times as long as 7. So it’s O(n!). For 10, that’s 400 ms × 9 × 10, which is 36 seconds. One more letter, and it’s over 6 minutes.'),
  hands=dict(q='Your letters are E, S, T and S. Which of these words use exactly those four letters?',
    say='You have two S’s and one T. Use each letter as often as you have it.', row='Words in the dictionary',
    c=['sets', 'test', 'stet', 'tess', 'nest', 'best'], a=[0, 3], on='Yes', off='No',
    hint=['Count the S’s and the T’s in each word.', 'A word with two T’s is out, and so is one with a new letter like N or B.'],
    why='Sort their letters, and both are esst. “test” and “stet” have the same three letters, but with two T’s and one S: estt. So how many there are of each letter has to be part of the key.'),
  race=dict(n=[3, 5, 7, 9], of='letters', unit='looks in the dictionary', slow='Try every order', fast='Sort the letters'),
  steer=dict(idea=['Sort the letters of each word, and use that as the key for a table of words.', 'Add up the letters of each word, with A as 1, and use that sum as the key.', 'Keep a list of words for each letter, and find the words that are in all of them.'],
    budget=['One pass over the dictionary at the start, then one look for each search.', 'One pass over the dictionary for each search, with no extra memory at all.', 'All the orders of each word at the start, and then one look for each search.'],
    proof=['Try letters that come twice, and words that use the same letters more or less often.', 'Try the 100 longest words in the dictionary, and check that each finds itself.', 'Try the letters of “tea”, and check that it finds “eat” and “ate” as well.'],
    why='Sums collide: “ad” and “bc” both make 5. Words that share all the letters can still use them a different number of times. Any key at all finds the word itself, so test what must not match too.', tip='Test a key in both directions: what must match, and what must not.'),
  recall=dict(q='Two things count as the same if they have the same parts in any order. What’s a good key?', o=['The parts, sorted', 'The sum of the parts', 'The set of the parts'],
    why='Sorting removes the order and nothing else. A sum or a set also loses which parts there were, or how many.'),
  fix=dict(say='Done. The dictionary is grouped once at the start, and a search is one look. “tea”, “eat” and “ate” find each other.',
    code=['words_by_key = {}', 'def key(word):', '  return "".join(sorted(set(word)))', '', 'def load(dictionary):', '  for word in dictionary:', '    same = words_by_key.setdefault(key(word), [])', '    same.append(word)', '', 'def find(letters):', '  return words_by_key.get(key(letters), [])'],
    ok=False, why='The set drops letters that come twice. “to” and “too” get the same key, so with T and O it offers “too”, which you can’t spell. Sort the word itself. “tea” has no double letters, so it couldn’t show this.'))

import itertools
GOOD = [x.replace('sorted(set(word))', 'sorted(word)') for x in P['fix']['code']]
WORDS = [''.join(w) for n in range(1, 5) for w in itertools.product('ot', repeat=n)] + ['tea', 'eat', 'ate', 'ad', 'bc']
def healthy(e):
    e['words_by_key'].clear(); e['load'](WORDS)
    return all(e['find'](x) == [w for w in WORDS if sorted(w) == sorted(x)] for x in [*WORDS, 'zz'])
def claim(bad, good):
    for e in (bad, good): e['load'](['to', 'too', 'tea', 'eat', 'ate'])
    return bad['find']('to') == ['to', 'too'] and good['find']('to') == ['to'] and bad['find']('tea') == ['tea', 'eat', 'ate']
def hand(): return [i for i, w in enumerate(P['hands']['c']) if sorted(w) == sorted('ests')]
def slow(n):
    from math import factorial
    return factorial(n)
def fast(n): return 1
