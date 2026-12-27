# LGTM

**Play it: https://drsullivan13.github.io/lgtm/**

A daily coding puzzle to keep engineers sharp in the age of coding agents. Think Wordle, but for algorithms.

![The home, build, cost and result screens on an iPhone](docs/screens.png)

Every morning there is one new puzzle, the same for everyone, and you get one go at it. An app is struggling, and you have
a coding agent to help:

1. **Read the signs.** From a few measurements, work out how the code scales in time or memory.
2. **Work it out.** Do the key step of a better algorithm by hand, then watch the slow and fast ways race.
3. **Brief your agent.** Give it the idea, a time and space budget, and the proof you want to see.
4. **Merge it?** The agent sends code. Sometimes it's ready. Sometimes there's a bug, and you get two tries
   to tap the line it's on. Then watch your app recover.

Each week is about one pattern, such as sliding window, with an optional lesson every day. Monday is gentle and Saturday
isn't. You collect a card for each pattern and fill it with
strong days, older puzzles come back as a quick recall question, and every puzzle ends
with a prompt to try the idea on your own code with any agent. Then share your score, keep your streak, and look back through your history. On Sundays you build it yourself instead:
five lines of code in five tries. The library has 14 more lessons to play whenever you like.

## How it's built

- `engine/` has the rules in [Blood](https://github.com/anomalyco/blood): marking, scoring, streaks, which lesson comes
  next and tile order. The web and iPhone apps both use it.
- `puzzles/` has the daily puzzles, one file per day. `tools/puzzles.py` checks them and writes `app/daily/`, which is
  what the apps download. New puzzles reach players without an app update. See [puzzles/README.md](puzzles/README.md).
- `app/` is the web app. It has no dependencies and no bundler. `lessons.js` is the library.
- `supabase/` is the database behind optional accounts.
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

### Accounts

Logging in is optional and keeps people's results in sync between their devices. `app/account.js` talks to
[Supabase](https://supabase.com), and `supabase/migrations/` has the tables and the rules for who can see what. While `HOST` in
`account.js` is empty, the app doesn't mention accounts. Only the logins that are switched on in Supabase are offered.

Google's screen names the site it goes back to, so its login goes straight back to the game with a signed token, and the server
checks that. GitHub's goes through the server.

The iPhone app does the same in `ios/src/account.rs`, which has its own `HOST`. `account.m` opens the system's login sheets. When
someone deletes an account that uses Apple, the app asks Apple for a fresh code, and `supabase/functions/revoke-apple` uses it to
take LGTM off their Apple Account. That function needs three secrets, listed at its top. A build with Sign in with Apple has to be
signed with `ios/LGTM.entitlements`.

## The iPhone app

Needs Xcode, Blood 0.0.23 and Rust with the `aarch64-apple-ios-sim` target.

```sh
node tools/export_lessons.mjs        # after any change to lessons.js
cd ios
cargo test                           # plays the screens with pointer events
./run-sim.sh <simulator id>          # xcrun simctl list devices available
```

The app downloads today's puzzle and the next three mornings, and keeps them on the phone. `net.m` does the downloading, and
`puzzle.rs` checks each file before anything is shown.

Debug builds can play themselves for screenshots: `SIMCTL_CHILD_LGTM_DEMO="daily try:01234 next" ./run-sim.sh <id>`.
`LGTM_DAY=2026-12-27` plays another day, and `LGTM_SITE` downloads from another copy of the site. The steps are in
`ios/src/demo.rs`.

`./bundle.sh device` makes the optimized iPhone app, unsigned, in `ios/target/release-app/device`. It also needs the
`aarch64-apple-ios` Rust target.
