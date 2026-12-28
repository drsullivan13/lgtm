"""Checks every daily puzzle in puzzles/ and writes the ones that pass to app/daily/.

  python3 tools/puzzles.py           check everything and write the files the apps download
  python3 tools/puzzles.py --status  show how many days are ready
  python3 tools/puzzles.py --fill 3  if fewer than 3 days are ready, use puzzles from puzzles/spare/
  python3 tools/puzzles.py --need 14 fail if fewer than 14 days are ready

Two kinds of puzzle:
  build   Put five lines in order. Passes only if exactly one of the 6,720 arrangements works.
  case    An app is struggling. Diagnose it, work one step by hand, brief the agent, check its code.
          The tool runs the good code and the agent's code, and works out the answer to the step by hand.
  review  Read an agent's pull request. The tool runs the agent's code, a good version and the
          agent's second try. The first must be unhealthy, the good one healthy, and the second
          try must match `ok`. The numbers in the race are measured by running the code.
"""
import datetime, itertools, json, random, runpy, signal, sys
from multiprocessing import Pool
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
FIRST = datetime.date(2026, 12, 26)  # Puzzle 1. The apps use the same date, so never change it.
FILES = sorted((ROOT / "puzzles").glob("20*.py"))
SPARE = sorted((ROOT / "puzzles/spare").glob("*.py"))

sys.path.insert(0, str(ROOT / "tools"))
from check_lessons import LESSONS, INF, limit
from fresh import bugs, repeats

def works(p, mod, order):
    src = "\n".join("  " * d + (x if isinstance(x, str) else p["tiles"][order[x]]) for d, x in p["code"])
    try: code = compile(src, "p", "exec")
    except SyntaxError: return False
    env = {"INF": INF, **mod.get("ENV", {})}
    sys.settrace(limit(20000))
    try: exec(code, env); return mod["test"](env) is True
    except Exception: return False
    finally: sys.settrace(None)

def run(mod, code):
    env = {"INF": INF, **mod.get("ENV", {})}
    exec(compile("\n".join(code), "p", "exec"), env)
    return env

def healthy(mod, code):
    try: return mod["healthy"](run(mod, code)) is True
    except Exception: return False

class Stuck(Exception): pass
def stuck(*_): raise Stuck

def caught(mod, code):
    """How many small bugs the puzzle's own test notices, and how many there were. A bug can also make it run forever."""
    signal.signal(signal.SIGALRM, stuck); found = total = 0
    for x in bugs(code):
        total += 1; signal.setitimer(signal.ITIMER_REAL, 3)
        try: found += mod["healthy"](run(mod, x)) is not True
        except (Exception, Stuck): found += 1
        finally: signal.setitimer(signal.ITIMER_REAL, 0)
    return found, total

BUILD = {"topic", "title", "hook", "takeaway", "idea", "cue", "viz", "task", "code", "tiles", "no", "cost", "race", "steer"}
REVIEW = {"kind", "topic", "title", "hook", "takeaway", "idea", "cue", "viz", "pr", "cost", "race", "steer", "fix"}
PATTERNS = json.loads((ROOT / "puzzles/patterns.json").read_text())
CASE = {"kind", "topic", "title", "hook", "takeaway", "idea", "cue", "viz", "symptom", "cost", "hands", "race", "steer", "fix", "recall"}
PARTS = {"review": ("wrong", "change", "proof"), "case": ("idea", "budget", "proof")}

def shape(p):
    """What's wrong with the way the puzzle is written, if anything."""
    bad, kind = [], p.get("kind", "build")
    def need(ok, what):
        if not ok: bad.append(what)
    def short(text, most, what): need(0 < len(text) <= most, f"{what} has {len(text)} characters, and {most} is the most")
    need(set(p) - {"system", "more"} == {"build": BUILD, "review": REVIEW, "case": CASE}[kind], "fields")
    if bad: return bad
    short(p["title"], 26, "title"); short(p["topic"], 18, "topic"); short(p["hook"], 60, "hook"); short(p["cue"], 90, "cue")
    need(len(p["idea"]) == 2, "idea needs two paragraphs")
    for x in p["idea"]: short(x, 300, "idea")
    need(3 <= len(p["viz"]) <= 4, "three or four pictures")
    for f in p["viz"]:
        need(len(f["c"]) == len(f["m"]) <= 8, f"picture marks: {f['t']}")
        need(set(f["m"]) <= set(".adg"), "picture marks are . a d g")
        short(f["t"], 110, "picture text")
    t = p["takeaway"]
    need(set(t) == {"say", "why", "where"}, "the takeaway needs say, why and where")
    if bad: return bad
    short(t["say"], 80, "takeaway"); short(t["why"], 230, "takeaway reason"); short(t["where"], 150, "takeaway places")
    c, s, r = p["cost"], p["steer"], p["race"]
    need(len(c["o"]) == len(set(c["o"])) == 4 and 0 <= c["a"] < 4, "four cost options")
    need(len(r["n"]) == 4 and r["n"] == sorted(r["n"]), "four race sizes")
    short(c["why"], 220, "cost reason"); short(s["why"], 240, "agent reason"); short(s["tip"], 90, "tip")
    prose = [*t.values(), p["title"], p["hook"], p["cue"], *p["idea"], c["q"], c["why"], s["why"], s["tip"], *(f["t"] for f in p["viz"])]
    if kind != "build":
        fix = p["fix"]
        short(fix["say"], 160, "agent's code message"); short(fix["why"], 260, "verdict reason")
        need(len(fix["code"]) <= 13, "13 lines of code at most")
        for x in fix["code"]: need(len(x) <= 50, f"line is over 50 characters: {x}")
        for k in PARTS[kind]:
            need(len(s[k]) == len(set(s[k])) == 3, f"three choices for {k}, the right one first")
            for x in s[k]: short(x, 90, f"choice {x!r}")
            if kind == "case": need(max(map(len, s[k])) <= 1.7 * min(map(len, s[k])), f"the choices for {k} should be about as long as each other")
        if kind == "case": need(sum(len(s[k][0]) == max(map(len, s[k])) for k in PARTS[kind]) < 3, "the longest choice is the right one every time")
        prose += [fix["say"], fix["why"], *(x for k in PARTS[kind] for x in s[k])]
    if kind == "case":
        y, h, m = p["symptom"], p["hands"], p["recall"]
        short(m["q"], 100, "recall question"); short(m["why"], 160, "recall reason"); need(len(set(m["o"])) == 3, "three recall choices, the right one first")
        for x in m["o"]: short(x, 50, f"recall choice {x!r}")
        need(p["topic"] in PATTERNS, f"{p['topic']} needs a card in patterns.json")
        short(y["say"], 170, "symptom"); need(len(y["bars"]) == len(y["after"]) == 3, "three bars, before and after")
        for name, text, _ in y["bars"]: short(name, 20, "bar name"); short(text, 7, "bar value")
        need(4 <= len(h["c"]) <= 8 and h["a"] == sorted(set(h["a"])), "four to eight things to tap")
        short(h["q"], 110, "hands question"); short(h["say"], 130, "hands help"); short(h["why"], 230, "hands reason"); short(h["on"], 6, "on"); short(h["off"], 6, "off")
        # Puzzle 1 came before these.
        if "hint" in h or "row" in h or p["title"] != "The endless mix":
            need(set(h) >= {"row", "hint"} and len(h["hint"]) == 2, "the hands step needs row, what the things are, and two hints")
            if bad: return bad
            short(h["row"], 50, "hands row"); prose += [h["row"], *h["hint"]]
            for x in h["hint"]: short(x, 130, "hint")
        if "names" in h: need(len(h["names"]) == len(h["c"]) and max(map(len, h["names"])) <= 6, "a name of six letters at most for each thing")
        prose += [m["q"], m["why"], *m["o"], y["say"], h["q"], h["say"], h["why"]]
    elif kind == "review":
        pr = p["pr"]
        short(pr["name"], 34, "pull request name"); short(pr["say"], 160, "agent message")
        short(pr["q"], 130, "question"); short(pr["why"], 200, "line reason")
        need(8 <= len(pr["code"]) <= 13, "8 to 13 lines of code")
        for x in pr["code"]: need(len(x) <= 50, f"line is over 50 characters: {x}")
        need(pr["code"][pr["a"]].strip() and pr["code"].count(pr["code"][pr["a"]]) == 1, "the line to find is unique")
        prose += [pr["name"], pr["say"], pr["q"], pr["why"]]
    else:
        short(p["task"], 150, "task"); short(s["say"], 160, "agent message")
        need(len(p["tiles"]) == len(set(p["tiles"])) == 8 and len(p["no"]) == 3, "eight different tiles and three reasons")
        for x in p["tiles"]: short(x, 50, f"tile {x!r}")
        for x in p["no"]: short(x, 90, "trap reason")
        need([x for _, x in p["code"] if not isinstance(x, str)] == [0, 1, 2, 3, 4], "slots 0 to 4 in order")
        need(("code" in s) != ("o" in s), "the agent round has either code or options")
        options = s.get("code") or s["o"]
        need(4 <= len(options) <= 6 and len(options) == len(set(options)) and 0 <= s["a"] < len(options), "four to six agent options")
        prose += [p["task"], *p["no"], s["say"], s["q"]]
    prose = " ".join(prose)
    need("—" not in prose, "no em dashes")
    need("'" not in prose, "use ’ in prose")
    return bad

def check(file):
    try:
        mod = runpy.run_path(str(file)); p = mod["P"]; r = p["race"]
        bad = shape(p)
        if bad: return file.stem, None, bad
        if p.get("kind", "build") != "build":
            fix, s = p["fix"], p["steer"]
            good = mod.get("GOOD", fix["code"])
            if not healthy(mod, good): bad.append("the good version isn't healthy")
            found, total = caught(mod, good)
            if found < (0.5 if p["kind"] == "review" else 0.7) * total: bad.append(f"the test only notices {found} of {total} small bugs in the good version")
            if p["kind"] == "case" and not fix["ok"] and file.stem >= "2027-01-04":
                if "claim" not in mod: bad.append("claim(bad, good) should run the example from the reason")
                elif mod["claim"](run(mod, fix["code"]), run(mod, good)) is not True: bad.append("the example in the reason isn't what the code does")
            if healthy(mod, fix["code"]) is not fix["ok"]: bad.append(f"the agent's code doesn't match ok={fix['ok']}")
            p["good"] = good
            diff = [i for i, (x, y) in enumerate(zip(fix["code"], good)) if x != y]
            if not fix["ok"]:
                if len(diff) == 1 and len(fix["code"]) == len(good): fix["a"], fix["now"] = diff[0], good[diff[0]]
                elif p["kind"] == "case": bad.append("GOOD should differ from the agent's code in one line, so people can find it")
            if p["kind"] == "review":
                pr = p["pr"]
                if healthy(mod, pr["code"]): bad.append("the agent's first version is healthy")
                if pr["code"][pr["a"]] in good: bad.append("the line to find is still in the good version")
            elif mod["hand"]() != p["hands"]["a"]: bad.append(f"by hand, the answer is {mod['hand']()}")
            if bad: return file.stem, None, bad
            # The apps collect a card for each pattern. `more` is the page to read next.
            if p["topic"] in PATTERNS: p["card"] = PATTERNS[p["topic"]]; p.setdefault("more", p["card"]["more"])
            # The right choice is written first. Mix them up the same way every time.
            mix = random.Random(file.stem); parts = []
            for k in PARTS[p["kind"]]:
                o = s.pop(k); right = o[0]; mix.shuffle(o); parts.append({"o": o, "a": o.index(right)})
            s["parts"] = parts
            if p["kind"] == "case": m = p["recall"]; right = m["o"][0]; mix.shuffle(m["o"]); m["a"] = m["o"].index(right)
        else:
            p["kind"] = "build"
            good = [o for o in itertools.permutations(range(8), 5) if works(p, mod, o)]
            if good != [(0, 1, 2, 3, 4)]: return file.stem, None, [f"{len(good)} arrangements work: " + " | ".join(str([p["tiles"][t] for t in g]) for g in good[:3])]
        if "work" in mod:
            r["a"] = [mod["work"](run(mod, pr["code"]), n) for n in r["n"]]; r["b"] = [mod["work"](run(mod, good), n) for n in r["n"]]
        else: r["a"] = [mod["slow"](n) for n in r["n"]]; r["b"] = [mod["fast"](n) for n in r["n"]]
        if not all(isinstance(x, int) and x >= 0 for x in r["a"] + r["b"]) or r["a"][-1] < 5 * max(r["b"][-1], 1): return file.stem, None, ["the race should be a clear win for the good way"]
        return file.stem, p, []
    except Exception as e: return file.stem, None, [f"{type(e).__name__}: {e}"]

def cards():
    """What's wrong with the pattern cards, if anything."""
    bad = []
    for name, c in PATTERNS.items():
        if set(c) != {"say", "when", "code", "time", "space", "trap", "more"}: bad.append(f"{name}: fields"); continue
        if len(c["when"]) != 3 or len(c["code"]) > 9 or any(len(x) > 40 for x in c["code"]): bad.append(f"{name}: three cues, and nine lines of 40 characters at most")
        if any(len(x) > 90 for x in (c["say"], c["time"], c["space"], c["trap"], *c["when"])): bad.append(f"{name}: 90 characters at most")
        if not c["more"][1].startswith("https://"): bad.append(f"{name}: an https link")
        if "—" in str(c) or "'" in "".join((c["say"], c["time"], c["space"], c["trap"], *c["when"])): bad.append(f"{name}: no em dashes, and ’ in prose")
    return bad

def ready(say=True):
    days = {datetime.date.fromisoformat(f.stem) for f in (ROOT / "app/daily").glob("20*.json")}
    today = datetime.datetime.now(datetime.timezone.utc).date(); last = today
    while last in days: last += datetime.timedelta(1)
    if say: print(f"{(last - today).days} days ready from {today} (UTC). The next day without a puzzle is {last}. {len(SPARE)} more in puzzles/spare/.")
    return (last - today).days, last

def fill(days):
    """Nobody wrote the next puzzles? Then use the spare ones, so that no morning is without one."""
    have, day = ready(False)
    while have < days and SPARE:
        sunday = day.weekday() == 6
        file = next((f for f in SPARE if ("kind='review'" not in f.read_text()) is sunday), SPARE[0])
        SPARE.remove(file); file.rename(ROOT / f"puzzles/{day}.py"); print(f"{file.stem} is now the puzzle for {day}")
        have, day = have + 1, day + datetime.timedelta(1)
    FILES[:] = sorted((ROOT / "puzzles").glob("20*.py"))

def number(flag): return int(sys.argv[sys.argv.index(flag) + 1])

def main():
    if "--status" in sys.argv: return ready()
    if "--need" in sys.argv: return sys.exit(ready()[0] < number("--need"))
    if "--fill" in sys.argv: fill(number("--fill"))
    bad = cards()
    if bad: print("FAIL  patterns.json", *bad, sep="  ")
    failed, titles, spots = len(bad), {l["title"].lower(): "a lesson" for l in LESSONS}, []
    with Pool() as pool: results = pool.map(check, FILES + SPARE, chunksize=1)
    again = repeats([(day, p) for day, p, _ in results if p], LESSONS)
    results = [(day, p, bad + again.get(day, [])) for day, p, bad in results]
    for name, p, bad in results[len(FILES):]:
        print("ok  " if not bad else "FAIL", "spare", p["title"] if p else name, *bad, sep="  "); failed += bool(bad)
    for i, (day, p, bad) in enumerate(results[:len(FILES)]):
        n = (datetime.date.fromisoformat(day) - FIRST).days + 1
        if i + 1 != n: bad = bad + [f"should be puzzle {n}, but it's file {i + 1}. A day is missing"]
        if p and p["title"].lower() in titles: bad = bad + [f"same title as {titles[p['title'].lower()]}"]
        print("ok  " if not bad else "FAIL", day, p["title"] if p else "", *bad, sep="  ")
        failed += bool(bad)
        if bad: continue
        titles[p["title"].lower()] = day; spots.append(p["cost"]["a"])
        p.pop("good", None)
        out = json.dumps({"v": 1, "n": n, "date": day, **p}, ensure_ascii=False, separators=(",", ":")) + "\n"
        file = ROOT / f"app/daily/{day}.json"
        today = datetime.datetime.now(datetime.timezone.utc).date().isoformat()
        if file.exists() and file.read_text() != out and day <= today and "--fix-past" not in sys.argv:
            print("FAIL", day, " people have already played this one. Use --fix-past to correct a mistake in it"); failed += 1; continue
        file.write_text(out)
    print("Cost answers, first to fourth:", [spots.count(k) for k in range(4)])
    ready()
    sys.exit(failed > 0)

if __name__ == "__main__": main()
