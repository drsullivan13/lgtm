"""Runs every arrangement of every puzzle's tiles and checks that only the intended one works."""
import heapq, itertools, json, subprocess, sys, uuid
from collections import deque
from multiprocessing import Pool
from pathlib import Path

LESSONS = json.loads(subprocess.check_output(
    ["node", "--input-type=module", "-e",
     f"import {{LESSONS}} from '{Path(__file__).resolve().parent.parent}/app/lessons.js'; console.log(JSON.stringify(LESSONS))"]))
INF = float("inf")

class TooLong(Exception): pass

def limit(steps):
    left = [steps]
    def trace(frame, event, arg):
        left[0] -= 1
        if left[0] < 0: raise TooLong
        return trace
    return trace

class Node:
    def __init__(self, left=None, right=None): self.left, self.right = left, right

def chain(n): return Node(chain(n - 1)) if n else None

class Cache:
    def __init__(self, log): self.d, self.log = {}, log
    def get(self, k): self.log.append("get"); return self.d.get(k)
    def set(self, k, v, ttl=None): self.log.append(("set", k, dict(v) if isinstance(v, dict) else v, ttl)); self.d[k] = v
    def delete(self, k): self.log.append(("delete", k)); self.d.pop(k, None)

class Users:
    def __init__(self, log): self.d, self.log = {1: {"name": "a"}}, log
    def read(self, k): self.log.append("read"); return dict(self.d[k])
    def write(self, k, name): self.log.append("write"); self.d[k] = {"name": name}

def near(grid, cell):
    r, c = cell
    return [(a, b) for a, b in ((r+1, c), (r, c+1), (r-1, c), (r, c-1))
            if 0 <= a < len(grid) and 0 <= b < len(grid[0]) and grid[a][b] == "."]

def t0(e): return all(e["search"](a, x) == (a.index(x) if x in a else -1) for a in ([], [4], [1, 3], [1, 3, 5, 7, 9, 11]) for x in range(13))
def t1(e):
    for n in range(1, 9):
        for bad in range(n):
            calls = []
            e["is_bad"] = lambda m: calls.append(m) or m >= bad
            if e["first_bad"](n) != bad or len(calls) > 4: return False
    return True
def t2(e):
    for a in ([1, 4, 6, 9, 13], [2, 5], [3], [1, 2, 3, 4, 5, 6]):
        for t in range(0, 27):
            got = e["pair"](a, t)
            ok = [(i, j) for i in range(len(a)) for j in range(i + 1, len(a)) if a[i] + a[j] == t]
            if (got not in ok) if ok else got is not None: return False
    return True
def t3(e):
    for a in ([], [1], [1, 1], [1, 2], [1, 1, 2, 2, 3], [3, 3, 5, 5, 8], [1, 2, 3, 3, 3, 4]):
        b = a[:]; n = e["dedupe"](b)
        if b[:n] != sorted(set(a)) or n != len(set(a)): return False
    return True
def t4(e):
    def slow(s): return max((j - i for i in range(len(s)) for j in range(i + 1, len(s) + 1) if len(set(s[i:j])) == j - i), default=0)
    return all(e["longest"](s) == slow(s) for s in ("", "a", "abba", "abcba", "abcabcbb", "bbbb", "pwwkew", "tmmzuxt"))
def t5(e):
    def slow(a, k): return sum(sum(a[i:j]) == k for i in range(len(a)) for j in range(i + 1, len(a) + 1))
    return all(e["count"](a, k) == slow(a, k) for a in ([], [2, 1, 3, -1, 1], [1, 1, 1], [0, 0], [1, -1, 2]) for k in (0, 1, 2, 3))
def t6(e):
    log = []; e["cache"], e["db"] = Cache(log), Users(log)
    if e["get_user"](1) != {"name": "a"} or log != ["get", "read", ("set", 1, {"name": "a"}, 300)]: return False
    log.clear()
    if e["get_user"](1) != {"name": "a"} or log != ["get"]: return False
    log.clear(); e["rename"](1, "b")
    return log == ["write", ("delete", 1)] and e["get_user"](1) == {"name": "b"}
def t7(e):
    e["open_near"] = near
    for g, s, t, want in ((["....", "..#.", "...."], (0, 0), (2, 3), 5), ([".#", "#."], (0, 0), (1, 1), -1), (["."], (0, 0), (0, 0), 0), (["...", "...", "..."], (1, 1), (0, 0), 2), (["...", "...", "..."], (0, 0), (0, 1), 1)):
        if e["steps"](g, s, t) != want: return False
    cells = [(r, c) for r in range(3) for c in range(3)]
    return all(e["steps"](["..."] * 3, a, b) == abs(a[0] - b[0]) + abs(a[1] - b[1]) for a in cells for b in cells)
def t8(e):
    N = Node
    return all(e["height"](t) == w for t, w in ((None, 0), (N(), 1), (N(N()), 2), (N(None, N()), 2), (chain(3), -1), (N(N(N()), N()), 3), (N(chain(3), chain(3)), -1), (N(N(), chain(3)), -1), (N(chain(3), N()), -1)))
class Path(list):
    target = 0
    def append(self, x):
        super().append(x)
        assert sum(self) <= self.target
    def __getitem__(self, i): return list(super().__getitem__(i)) if isinstance(i, slice) else super().__getitem__(i)
def t9(e):
    for nums, target in (([1, 2, 3, 4], 4), ([1, 2, 3, 4, 5], 6), ([2, 4], 3), ([1, 1, 2], 2)):
        e.update(nums=nums, target=target, out=[], path=Path()); e["path"].target = target
        e["find"](0, 0)
        want = sorted([nums[i] for i in c] for r in range(len(nums) + 1) for c in itertools.combinations(range(len(nums)), r) if sum(nums[i] for i in c) == target)
        if sorted(e["out"]) != want: return False
    return True
def t10(e): return all(sorted(e["top_k"](a, k)) == sorted(a)[-k:] for a in ([7, 3, 9, 1, 8], [5, 5, 1], [2, 1]) for k in (1, 2))
def t11(e):
    for needs in ({"a": [], "b": ["a"], "c": ["a", "b"], "d": ["b", "c"]}, {"a": ["b"], "b": ["a"], "c": []}, {"a": []}, {"d": ["a", "b", "c"], "a": [], "b": [], "c": ["a"]}):
        unlocks = {t: [u for u in needs if t in needs[u]] for t in needs}
        got = e["order"](list(needs), needs, unlocks)
        if "b" in needs.get("a", []):
            if got is not None: return False
        elif got is None or sorted(got) != sorted(needs) or any(got.index(n) > got.index(t) for t in needs for n in needs[t]): return False
    return True
def t12(e):
    def slow(cs, a): return 0 if a == 0 else min((slow(cs, a - c) + 1 for c in cs if c <= a), default=INF)
    return all(e["fewest"](cs, a) == slow(cs, a) for cs in ([1, 2, 5], [2, 4], [5, 1], [3, 4, 1]) for a in range(9))
def t13(e):
    class Row: result = None
    for crash in (False, True):
        rows, charged, locked, calls = {}, [], [], []
        class DB:
            def claim(self, k): locked.append(k); return rows.setdefault(k, Row())
            def save(self, k, r):
                if crash and len(charged) == 1 and not getattr(self, "down", 0): self.down = 1; raise ConnectionError
                rows[k].result = r
        class Bank:
            def charge(self, amount, key=None):
                assert locked; calls.append(key)
                if key is None or key not in [c[0] for c in charged]: charged.append((key, amount))
                return "receipt"
        e["db"], e["bank"] = DB(), Bank()
        for i in range(3):
            try: got = e["charge"]("k", 5)
            except ConnectionError: continue
            if got != "receipt": return False
        if len(calls) != 1 + crash or len(charged) != 1 or list(rows) != ["k"] or rows["k"].result != "receipt": return False
    return True

TESTS = [t0, t1, t2, t3, t4, t5, t6, t7, t8, t9, t10, t11, t12, t13]

def works(i, order):
    l = LESSONS[i]
    src = "\n".join("  " * d + (x if isinstance(x, str) else l["tiles"][order[x]]) for d, x in l["code"])
    env = {"deque": deque, "heapq": heapq, "INF": INF, "uuid4": uuid.uuid4}
    try: code = compile(src, "p", "exec")
    except SyntaxError: return False
    sys.settrace(limit(20000))
    try: exec(code, env); return TESTS[i](env)
    except Exception: return False
    finally: sys.settrace(None)

def check(i):
    l = LESSONS[i]
    assert len(l["tiles"]) == 8 and len(set(l["tiles"])) == 8 and len(l["no"]) == 3
    assert [x for _, x in l["code"] if not isinstance(x, str)] == [0, 1, 2, 3, 4]
    for f in l["viz"]: assert len(f["c"]) == len(f["m"]), (l["title"], f["t"])
    return i, [p for p in itertools.permutations(range(8), 5) if works(i, p)]

if __name__ == "__main__":
    bad = 0
    with Pool() as pool:
        for i, good in pool.imap(check, range(len(LESSONS))):
            ok = good == [(0, 1, 2, 3, 4)]
            bad += not ok
            print("ok  " if ok else "FAIL", LESSONS[i]["title"], "" if ok else [[LESSONS[i]["tiles"][t] for t in g] for g in good])
    sys.exit(bad > 0)
