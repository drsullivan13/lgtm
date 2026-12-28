# Daily puzzles

One file per day, named for its date. Everyone gets the same puzzle on that date in their own time zone. Puzzle 1 is
2026-12-26, and there can't be gaps. `python3 tools/puzzles.py` checks every puzzle and writes `app/daily/`;
`--status` shows how many days are ready.

## Never a morning without one

- Keep at least 35 days ready.
- Every night, GitHub checks that the next days are live. If fewer than 21 are ready, the run fails and GitHub sends an email.
- If fewer than 4 are ready, it uses puzzles from `spare/` by itself. Don't take from `spare/` when you write a new week, and
  add one when you have a good one left over.

## Never the same one twice

`tools/puzzles.py` compares each puzzle with all the others, the spare ones and the lessons in the library. It fails if:

- the code is nearly the same once the names are taken out,
- the story is nearly the same (three puzzles about photo apps were too many),
- a sentence, a choice, a tip or a title comes back,
- a pattern comes back within eight weeks.

It also puts small bugs into the good code, one at a time, and fails if `healthy` doesn't notice most of them. And when the
agent's code has a bug, `claim(bad, good)` has to run the example that the reason gives, so that what we tell people is true.
What it can't see is the same idea in other words. Read the titles, hooks and recall questions of the last eight weeks first.

- **Monday to Saturday:** `kind='case'`. An app is struggling: read the signs, do one step by hand, brief the agent, check
  its code. Copy the shape of `2026-12-29.py`.
- **Sunday:** five lines to put in order, a breather. Copy `2026-12-27.py`.
- **Now and then:** `kind='review'`, an agent's pull request. `spare/` has six, kept for emergencies.

## A week is one pattern

Monday to Saturday teach the same pattern (`topic`), and each day adds one new idea to it. Order the patterns the way a
good algorithms course would: sliding window, two pointers, binary search, hashing and caching, stacks and queues, heaps,
prefix sums, trees, graphs, backtracking, dynamic programming, greedy, then system design (indexes, batching, queues,
backpressure, retries, sharding). After that, come back to each with harder stories. Don't repeat a pattern within
eight weeks, or a story ever.

From the second week on, Wednesday and Saturday also need a pattern from an earlier week, and nothing says which. Bringing
it back from memory is what makes it stick. The lesson is easy and the puzzle is hard: teach one idea in plain words, then
ask people to use it somewhere new.

Monday is the plain idea. Tuesday to Thursday each bend it. Friday uses it in a real system or on a
nasty input. Saturday is the hard version. For the week of December 28: fixed length, shortest that reaches a goal, one
miss forgiven, a window over time, has everything, highest in every window.

Each new pattern also needs a card in `patterns.json`, which players collect: when to use it, its shape in code, its time
and space, the usual mistake, and `more`, one great page to read next. A day can have its own `more=[title, url]`. Open the
page and read it before you link it. Prefer the people who built or teach the thing over summaries.

## What makes a good case

- **The signs are enough.** Three bars with real numbers. From them, people can work out how the code grows without
  seeing it. Mix up what's asked: how it scales, how long the next size takes, what is using the memory, the worst input.
  When the four options have no order from less to more, set `pick=True`.
- **Speed and space both matter.** At least one day a week is about memory.
- **The step by hand is the insight.** Someone who gets it could explain the algorithm to a friend. Four to eight things
  to tap and one right answer. `hand()` works it out in code, so the tool can check it.
- **Anyone can tell what the step by hand asks for.** dan got stuck on one (2026-12-28) and couldn't tell what it wanted. The
  thinking can be hard, but the question can't be. Write it for someone who skipped the lesson:
  - `q` says what to find and what to tap, in the words of the story. Don't use the pattern's words (window, key, stack,
    pointer) unless you explain them right there. Read it alone: if a second answer fits, rewrite it.
  - `say` gives every rule they need, with ties and edges.
  - `row` says what the things are, with the unit. If a thing hasn't been read yet, show `?` instead of its value.
  - `hint` has two hints. The first says where to start. The second gives most of it away.
  - `names` goes under the things when the question talks about them by name, like Day 1. Six letters at most.
- **The brief has three parts,** with the right choice written first (the tool mixes them): the idea, a time and space
  budget, and proof that would fail if the code were wrong. The wrong ones are things a busy person would really say.
- **The agent's code is a real decision.** About half are ready to merge. The others have one subtle bug on one line, in the
  part that the lesson is about. `GOOD` changes only that line: players have to tap it, and then see it corrected.
- **It takes some thought.** dan called the first puzzle easy, so aim a step above it. Every wrong choice is one that a
  good engineer in a hurry would defend. No joke answers, and no question that gives its own answer away. The agent's
  message never hints at whether there's a bug. Vary whether there's a bug,
  so nobody can guess from a pattern. The reason names an input that breaks it.
- **The choices give nothing away.** About the same length and the same tone, and the right one isn't always the longest.
- **`takeaway` is what people keep.** It's the first thing under the score, and the History page lists it. `say` is one
  principle of software or system design in a sentence that's true far beyond this puzzle, not the name of the trick.
  `why` says why it holds, starting from what just happened in the puzzle. `where` names real places it comes up at work.
  One idea only. Sunday puzzles need it too, and a `more` link if there's a great page.
- **`recall` comes back later.** Two days after a puzzle, then 7, 21 and 60 days after each right answer, people get this one
  question again. It has to make sense to someone who has forgotten the story, and ask for the idea, not a detail. Three
  choices, the right one first.
- **The tip is one habit** to use with an agent the same day.
- `healthy(e)` compares the code with a simple, slow, right version on many small inputs. `GOOD` is needed when the
  agent's code has a bug. `slow(n)` and `fast(n)` count the work for the race.
- Four to six minutes in all. Plain Python that someone who writes another language can read. Spread the right cost
  answer over all four places.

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

`healthy(e)` runs a version of the code against small stand-ins for the database, clock and so on, and returns whether it
does everything it should. `work(e, n)` runs it and counts something real, for the race. `GOOD` is a healthy version, needed
when the agent's second version isn't one. The tool insists that the first version fails, `GOOD` passes, and the second
version matches `ok`.

Write short, plain and a little funny. Use ’ in prose, no em dashes, and no real companies or people. Once a puzzle's day
has started, don't change it, unless it has a mistake.
