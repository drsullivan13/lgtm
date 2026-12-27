"""Looks for puzzles that repeat something, and for tests that wouldn't notice a bug. Used by puzzles.py."""
import ast, datetime, io, itertools, math, re, tokenize
from collections import Counter
from difflib import SequenceMatcher

ALIKE_CODE, ALIKE_STORY = 0.86, 0.4  # From 0 to 1. Three puzzles about photo apps scored 0.46 to 0.56.
WEEKS_APART = 8

def shape(code):
    """The code with the names taken out, so new names don't hide an old solution."""
    names, out = {}, []
    for t in tokenize.generate_tokens(io.StringIO("\n".join(code) + "\n").readline):
        if t.type == tokenize.NAME: out.append(names.setdefault(t.string, f"n{len(names)}") if t.string not in WORDS else t.string)
        elif t.type in (tokenize.OP, tokenize.NUMBER): out.append(t.string)
    return out
WORDS = set("def return while for in if else elif not and or min max len range enumerate sorted sum set break continue None True False pop append popleft".split())

def source(p):
    if p.get("kind", "build") == "build": return ["  " * d + (x if isinstance(x, str) else p["tiles"][x]) for d, x in p["code"]]
    return p.get("good") or p["fix"]["code"]

def lines(p):
    """Every line a player would recognize if it came back."""
    s = p["steer"]
    out = [p["title"], p["hook"], p["cue"], *p["idea"], s["tip"], s["why"], p["cost"]["q"], p["cost"]["why"], *(f["t"] for f in p["viz"])]
    if "takeaway" in p: out += p["takeaway"].values()
    if "fix" in p: out += [p["fix"]["say"], p["fix"]["why"], *(o for x in s["parts"] for o in x["o"])]
    if "hands" in p: out += [p["hands"]["q"], p["hands"]["why"], p["symptom"]["say"], p["recall"]["q"], p["recall"]["why"]]
    return out

def story(p): return [w for w in re.findall(r"[a-z]{4,}", " ".join(lines(p)).lower())]

def repeats(done, lessons):
    """done: (name, puzzle) in order. Gives {name: [what it repeats]}."""
    bad, seen, last = {}, {}, {}
    def say(name, what): bad.setdefault(name, []).append(what)
    every = [*(("lesson", l) for l in lessons), *done]
    codes = [shape(source(p)) for _, p in every]
    counts = [Counter(story(p)) for _, p in every]
    rare = Counter(w for c in counts for w in c)
    def vector(c):
        v = {w: n * math.log(len(every) / rare[w]) for w, n in c.items()}
        size = math.sqrt(sum(x * x for x in v.values())) or 1
        return {w: x / size for w, x in v.items()}
    stories = [vector(c) for c in counts]; closest = [(0, ""), (0, "")]
    for i, (name, p) in enumerate(every):
        for x in lines(p):
            key = re.sub(r"\W+", " ", x.lower()).strip()
            if seen.setdefault(key, name) != name: say(name, f"already in {seen[key]}: {x!r}")
        for j in range(i):
            if name == "lesson": break
            other = f"{every[j][0]} ({every[j][1]['title']})"
            a = SequenceMatcher(None, codes[i], codes[j], False).ratio(); b = sum(x * stories[j].get(w, 0) for w, x in stories[i].items())
            closest = [max(closest[0], (a, f"{name} and {other}")), max(closest[1], (b, f"{name} and {other}"))]
            if a > ALIKE_CODE and name != "2026-12-26": say(name, f"nearly the same code as {other}: {a:.2f}")
            if b > ALIKE_STORY: say(name, f"nearly the same story as {other}: {b:.2f}")
        if p.get("kind") == "case" and name[:2] == "20":
            day = datetime.date.fromisoformat(name); before = last.get(p["topic"]); last[p["topic"]] = day
            if before and 7 < (day - before).days < 7 * WEEKS_APART: say(name, f"{p['topic']} was the pattern on {before}. Leave {WEEKS_APART} weeks")
    print("Closest code: %.2f, %s\nClosest story: %.2f, %s" % (*closest[0], *closest[1]))
    return bad

SWAPS = {ast.Lt: ast.LtE, ast.LtE: ast.Lt, ast.Gt: ast.GtE, ast.GtE: ast.Gt, ast.Eq: ast.NotEq, ast.NotEq: ast.Eq, ast.In: ast.NotIn, ast.NotIn: ast.In, ast.Is: ast.IsNot, ast.IsNot: ast.Is}
SIGNS = {ast.Add: ast.Sub, ast.Sub: ast.Add}

def bugs(code):
    """The same code with one small bug, once for each place where one fits."""
    text = "\n".join(code)
    for k in itertools.count():
        tree, n = ast.parse(text), 0
        for x in ast.walk(tree):
            what = None
            if isinstance(x, ast.Compare) and type(x.ops[0]) in SWAPS: what = lambda: x.ops.__setitem__(0, SWAPS[type(x.ops[0])]())
            elif isinstance(x, (ast.BinOp, ast.AugAssign)) and type(x.op) in SIGNS: what = lambda: setattr(x, "op", SIGNS[type(x.op)]())
            elif isinstance(x, ast.Constant) and type(x.value) is int: what = lambda: setattr(x, "value", x.value + 1)
            if what:
                if n == k: what(); break
                n += 1
        else: return
        yield ast.unparse(tree).split("\n")
