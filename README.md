# LGTM

A daily coding puzzle to keep engineers sharp in the age of coding agents. Think Wordle, but for algorithms.

![The home, build, cost and result screens on an iPhone](docs/screens.png)

Every morning you get one puzzle. Read the short lesson first, or jump right in:

1. **Build it.** Put five lines of code in order in five tries. Three of the eight lines are traps.
2. **Price it.** Say how the code scales, then compare the work that the slow and fast ways do.
3. **Check your agent.** Catch the flaw in an agent's work, or pick the best instruction to give it.

There are 14 lessons so far, from binary search to charging a card only once. Weak spots come back for review.

## How it's built

- `engine/` has the rules in [Blood](https://github.com/anomalyco/blood): marking, scoring, streaks, which lesson comes
  next, tile order, and the work counters behind "Run it both ways". The web and iPhone apps both use it.
- `app/` is the web app. It has no dependencies and no bundler. `lessons.js` is the curriculum.
- `ios/` is the iPhone app, with screens in [Rune](https://github.com/anomalyco/rune).
- `tools/check_lessons.py` runs all 6,720 arrangements of each puzzle and checks that only one works.
- `tools/export_lessons.mjs` copies the curriculum into the iPhone app.

Blood and Rune are both early releases, so versions are pinned.

## The web app

Needs Blood 0.0.21, Clang and `wasm-ld`. On a Mac: `brew install llvm lld`.

```sh
./build.sh                      # test the engine and compile it into app/engine-wasm.js
python3 tools/check_lessons.py  # after any change to lessons.js
npx serve app                   # play it locally
```

Host `app/` on any static HTTPS site to add it to a phone's home screen and play offline.
After changing files in `app/`, raise the number in `CACHE` in `sw.js`.

## The iPhone app

Needs Xcode, Blood 0.0.21 and Rust with the `aarch64-apple-ios-sim` target.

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
