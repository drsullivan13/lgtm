# LGTM

**Play it: https://drsullivan13.github.io/lgtm/**

A daily coding puzzle to keep engineers sharp in the age of coding agents. Think Wordle, but for algorithms.

![The home, build, cost and result screens on an iPhone](docs/screens.png)

Every morning there is one new puzzle, the same for everyone, and you get one go at it. Your coding agent has opened a
pull request:

1. **Find it.** Tap the line that will hurt in production. Four tries, with hot and cold hints.
2. **Price it.** Say what it costs in time, memory or money, then watch the two versions race.
3. **Tell your agent.** Put together the comment that gets it fixed: what's wrong, what to change, what proof to bring.
4. **Merge it?** The agent tries again. Sometimes it's ready. Sometimes it broke something else.

Then share your score, keep your streak, and look back through your history. On Sundays you build it yourself instead:
five lines of code in five tries. The library has 14 more lessons to play whenever you like.

## How it's built

- `engine/` has the rules in [Blood](https://github.com/anomalyco/blood): marking, scoring, streaks, which lesson comes
  next and tile order. The web and iPhone apps both use it.
- `puzzles/` has the daily puzzles, one file per day. `tools/puzzles.py` checks them and writes `app/daily/`, which is
  what the apps download. New puzzles reach players without an app update. See [puzzles/README.md](puzzles/README.md).
- `app/` is the web app. It has no dependencies and no bundler. `lessons.js` is the library.
- `ios/` is the iPhone app, with screens in [Rune](https://github.com/anomalyco/rune).
- `tools/check_lessons.py` runs all 6,720 arrangements of each library lesson and checks that only one works.
- `tools/export_lessons.mjs` copies the curriculum into the iPhone app.

Blood and Rune are both early releases, so versions are pinned.

## The web app

Needs Blood 0.0.23, Clang and `wasm-ld`. On a Mac: `brew install llvm lld`.

```sh
./build.sh                      # test the engine and compile it into app/engine-wasm.js
python3 tools/check_lessons.py  # after any change to lessons.js
python3 tools/puzzles.py        # after any change to puzzles/
npx serve app                   # play it locally
```

Every push to `main` checks the puzzles and puts `app/` online. Add the page to a phone's home screen to play offline.
After changing files in `app/`, raise the number in `CACHE` in `sw.js`.

## The iPhone app

Needs Xcode, Blood 0.0.23 and Rust with the `aarch64-apple-ios-sim` target.

```sh
node tools/export_lessons.mjs        # after any change to lessons.js
cd ios
cargo test                           # plays the screens with pointer events
./run-sim.sh <simulator id>          # xcrun simctl list devices available
```

Debug builds can play themselves for screenshots: `SIMCTL_CHILD_LGTM_DEMO="daily try:01234 next" ./run-sim.sh <id>`.
The steps are in `ios/src/demo.rs`.

`./bundle.sh device` makes the optimized iPhone app, unsigned, in `ios/target/release-app/device`. It also needs the
`aarch64-apple-ios` Rust target.
