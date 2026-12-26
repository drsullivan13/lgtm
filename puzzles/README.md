# Daily puzzles

One file per day, named for its date. Everyone gets the same puzzle on that date in their own time zone. Puzzle 1 is
2026-12-26, and there can't be gaps. `python3 tools/puzzles.py` checks every puzzle and writes `app/daily/`;
`--status` shows how many days are ready..

- **Monday to Saturday:** `kind='review'`, an agent's pull request. Copy the shape of `2026-12-29.py`.
- **Sunday:** five lines to put in order. Copy `2026-12-27.py`, or move one in from `spare/`.

## What makes a good review

- **A bug people really ship.** Mix speed, memory, concurrency, security, system design, data loss, dates, retries,
  caching and testing. Don't repeat a bug or a story that was used in the last 60 days.
- **The agent sounds confident, and has a reason to.** It ran something, and that something couldn't have shown the bug.
- **Exactly one line to tap.** Read the other lines as a skeptical senior engineer. If anyone could argue for a second
  line, change the code or make the question more specific.
- **A cost people can work out in their head.** Real numbers with a surprise in them. Spread the right answer over all
  four places.
- **The comment has three parts,** with the right choice written first (the tool mixes them): the cause and not the
  symptom, a change that removes the cause, and proof that would fail if the bug were still there. The wrong choices are
  things a busy person would really write.
- **The second version is a real decision.** About half are ready to merge. The others fix the bug and break something
  else: lost order, a dropped check, a leak. Vary it, so nobody can guess from a pattern.
- **The tip is one habit** to use with an agent the same day.
- **Easier on Monday, hardest on Saturday.** Four to six minutes in all. Plain Python that someone who writes another
  language can read.

`healthy(e)` runs a version of the code against small stand-ins for the database, clock and so on, and returns whether it
does everything it should. `work(e, n)` runs it and counts something real, for the race. `GOOD` is a healthy version, needed
when the agent's second version isn't one. The tool insists that the first version fails, `GOOD` passes, and the second
version matches `ok`.

Write short, plain and a little funny. Use ’ in prose, no em dashes, and no real companies or people. Once a puzzle's day
has started, don't change it, unless it has a mistake.
