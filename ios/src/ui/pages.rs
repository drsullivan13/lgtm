//! Home, the library, history and the lesson.

use super::*;
use crate::dates::{self, no};
use crate::game::{Got, Play};
use crate::lessons;
use crate::puzzle::{Frame, Kind};

pub fn home(s: &Game, k: &Look) -> El {
    let (day, run) = (s.today(), s.streak());
    let small = |t: String| k.bold(t).color(k.on_sun);
    let head = |t: &str| k.title(t, (k.vw * 0.09).clamp(34.0, 52.0)).color(k.on_sun);
    let line = |t: String| k.words(t, 18.0, 400.0, 1.5).color(k.on_sun).mt(8.0);
    let full = |label: &str, to| k.button(label, to, k.on_sun, k.white);
    let done = s.entry(day);
    let going = s.daily.as_ref().filter(|m| done.is_none() && m.day == day && m.started());
    let shown = done.map_or_else(|| going.map_or(0, |m| (m.stage + 1).min(4)), |e| lit(e.score.into()));

    // On short phones, the gaps and the sun make room for the words.
    let gap = if k.vh < 700.0 { 0.5 } else { 1.0 };
    let mut talk = col().pt(20.0 * gap);
    let mut go: Vec<El> = vec![];
    match (done, s.got, s.puzzle(day)) {
        (Some(e), ..) => {
            let left = dates::minutes_left();
            talk = talk.child(head(&format!("{} out of 100", e.score))).child(line(format!(
                "{}. Puzzle {} arrives in {} h {} min.", s.past(day).map_or(crate::game::verdict(e.score.into()), |c| c.verdict()), no(day) + 1, left / 60, left % 60)));
            if s.past(day).is_some() { go.push(full("See and share your result", Act::Result(day)).key("go")) }
        }
        (None, Got::Ready, Some(p)) => {
            talk = talk.child(head(&p.title)).child(line(p.hook.clone()));
            let (start, read) = if going.is_some() { ("Continue", "Read the lesson") } else {
                (match p.kind { Kind::Case(..) => "Look into it", Kind::Review(..) => "Start the review", Kind::Build(_) => "Start building" }, "Read the lesson first")
            };
            go = vec![full(start, Act::PlayDaily).key("go"), k.outline(read, Act::ReadDaily, k.on_sun).key("read")];
        }
        (None, got, _) => {
            let (title, words) = match got {
                Got::Update => ("Time to update", format!("Today’s puzzle needs a newer {APP_NAME}. Update it, then come back.")),
                Got::Offline => ("No puzzle yet", "Today’s puzzle didn’t load. Check your connection and try again. The library works offline.".into()),
                Got::Loading | Got::Ready => ("One moment", "Getting today’s puzzle.".into()),
            };
            talk = talk.child(head(title)).child(line(words));
            if got == Got::Offline { go.push(full("Try again", Act::Again).key("again")) }
        }
    }
    let pattern = s.puzzle(day).filter(|p| done.is_none() && s.got == Got::Ready && matches!(p.kind, Kind::Case(..)))
        .map(|p| format!("This week’s pattern: {}", p.topic));
    let pattern = if s.newcomer() && s.got == Got::Ready { Some("New here? It takes about five minutes, and you get one go a day.".into()) } else { pattern }
        .map(|t| k.words(t, 16.0, 400.0, 1.5).color(k.on_sun).mt(14.0 * gap));
    if !go.is_empty() { talk = talk.child(col().gap(10.0).mt(20.0 * gap).children(go)) }
    let top = row().justify_between().gap(12.0).py(16.0 * gap).child(small(format!("{APP_NAME} #{}", no(day))))
        .child(small(if run > 0 { format!("{} in a row", days(run)) } else { dates::long(day) }).shrink());
    let wide = (k.vw * 0.74).min(330.0).min(((k.vh - 512.0) * 1.8).max(60.0));
    let hero = k.sides(col()).fill(k.sun).clip_rounded(0.0).grow(1.0).child(top)
        .child(col().grow(1.0).justify_center().pt(4.0).pb(20.0 * gap)
            .child(sun(k, shown, wide, k.turn != 0))
            .child(talk.children(pattern)));

    let (cards, lessons) = (s.deck().len(), lessons::all().lessons.len());
    let kept = match cards { 0 => format!("{lessons} lessons"), 1 => format!("1 card and {lessons} lessons"), n => format!("{n} cards and {lessons} lessons") };
    let played = match s.log.iter().filter(|e| e.day >= dates::FIRST).count() { 0 => "Starts today".into(), 1 => "1 puzzle played".into(), n => format!("{n} puzzles played") };
    let door = |key: &'static str, name: &str, words: String, to| press(col(), to).key(key).label(format!("{name}, {words}"))
        .grow(1.0).flex_basis(0.0).min_w(0.0).min_h(64.0).px(16.0).py(12.0).gap(1.0).radius(16.0).fill(k.boxed)
        .child(k.words(name, 19.0, 700.0, 1.3)).child(k.words(words, 15.0, 400.0, 1.4).color(k.soft));
    let doors = k.sides(row()).pt(14.0).pb(14.0 + k.safe[2]).gap(10.0)
        .child(door("library", "Library", kept, Act::Library)).child(door("history", "History", played, Act::History));
    // It fills the screen, and is taller when the text needs it. The strip keeps the clock and battery on yellow then.
    screen(el().h(k.safe[0]).fill(k.sun), col().min_h(k.vh - k.safe[0]).child(hero).child(doors), None)
}

pub fn library(s: &Game, k: &Look) -> El {
    let deck = s.deck();
    let cards = (!deck.is_empty()).then(|| k.sides(col()).pt(30.0)
        .child(k.title("Pattern cards", 24.0))
        .child(k.soft("Fill the five lines of each sun: one for every day at 90 or more, and one for every puzzle you still remember later.").mt(4.0).mb(14.0))
        .child(col().gap(10.0).children(deck.iter().map(|x| {
            front(k, &x.p.topic, &x.card().say, s.filled(&x.p.topic), x.day).key(format!("card-{}", x.day))
        }))));

    let all = lessons::all();
    let next = s.next_id();
    let learned = (0..all.lessons.len()).filter(|i| s.best(*i).is_some()).count();
    let mut library = k.sides(col()).pt(30.0)
        .child(k.title("Lessons", 24.0))
        .child(k.soft(format!("{learned} of {} lessons done. Play these as often as you like. They don’t change your daily score.", all.lessons.len())).mt(4.0));
    for (u, unit) in all.units.iter().enumerate() {
        library = library.child(k.bold(unit).role("heading").mt(22.0).mb(8.0));
        library = library.children(all.lessons.iter().enumerate().filter(|(_, x)| x.unit == u).map(|(j, x)| {
            let best = s.best(j);
            let on = best.map_or(0, |b| lit(b.into()));
            let bars = col().w(26.0).gap(2.0).children((1..=5).rev().map(|i| el().h(3.0).radius(2.0).fill(if i <= on { k.disc } else { k.line })));
            let side = match best {
                Some(b) if j == next => format!("Try again, best {b}"),
                None if j == next => "Next for you".into(),
                Some(b) => format!("Best {b}"),
                None => if x.system { "System design".into() } else { String::new() },
            };
            let title = &x.title;
            press(row(), Act::Practice(j)).key(format!("lesson-{j}"))
                .label(if side.is_empty() { title.clone() } else { format!("{title}, {side}") })
                .min_h(50.0).py(8.0).gap(12.0).items_center().border_sides([1.0, 0.0, 0.0, 0.0], k.line)
                .child(bars)
                .child(k.body(title).color(if best.is_some() { k.ink } else { k.soft }).grow(1.0).min_w(0.0))
                .child(k.soft(side))
        }));
    }
    let tips = s.habits();
    let habits = k.sides(col()).pt(36.0)
        .child(k.title("Working with your agent", 24.0))
        .child(k.soft(if tips.is_empty() { "Each puzzle you finish adds one habit here." } else { "One habit from each puzzle you finish." }).mt(4.0).mb(14.0))
        .children(tips.into_iter().map(|t| el().py(12.0).border_sides([1.0, 0.0, 0.0, 0.0], k.line).child(k.body(t).grow(1.0).min_w(0.0))));
    let saved = if s.saved_ok() { "Your scores are saved on this device only." } else { "Your scores couldn’t be saved on this device." };
    let foot = k.sides(col()).pt(28.0).pb(28.0 + k.safe[2]).child(k.words(saved, 15.0, 400.0, 1.5).color(k.soft)).child(k.link("Settings and privacy", Act::Settings, k.ink).key("settings"));
    screen(bar(k, "Library", None), k.slide(col()).children(cards).child(library).child(habits).child(foot), None)
}

pub fn card(s: &Game, k: &Look) -> El {
    let Some(kept) = &s.card else { return el() };
    let x = kept.card();
    let lines = s.filled(&kept.p.topic);
    let part = |name: &str, words: &str| col().child(k.bold(name)).child(k.body(words));
    let body = page(k)
        .child(col().gap(4.0).radius(16.0).fill(k.sun).border_sides([0.0, 0.0, 10.0, 0.0], k.disc).px(18.0).pt(22.0).pb(32.0)
            .child(row().mb(6.0).child(sun(k, lines, 180.0, k.turn != 0)))
            .child(k.h1(&kept.p.topic).color(k.on_sun)).child(k.body(&x.say).color(k.on_sun)).child(k.bold(fullness(lines)).color(k.on_sun)))
        .child(col().gap(6.0).child(k.title("Reach for it when", 20.0)).children(x.when.iter().map(|t| {
            row().gap(10.0).child(k.body("•").a11y_hidden()).child(k.body(t).grow(1.0).min_w(0.0))
        })))
        .child(col().gap(8.0).child(k.title("Its shape", 20.0)).child(code(k, &x.code, None)))
        .child(col().gap(12.0).child(part("Time", &x.time)).child(part("Space", &x.space)).child(part("Watch out for", &x.trap)))
        .child(to_agent(s, k, &kept.p.tip))
        .children(x.more.as_ref().map(|m| deeper(k, m)))
        .pb(24.0 + k.safe[2]);
    screen(bar(k, "Pattern card", None), body, None)
}

const GAP: f32 = 5.0;

/// One day of the calendar. A day that was played opens its result.
fn cell(s: &Game, k: &Look, day: u32, label: String) -> El {
    let today = s.today();
    let base = col().key(format!("day-{day}")).w((k.width - 6.0 * GAP) / 7.0).min_h(54.0).radius(11.0).center().gap(1.0);
    let base = if day == today { base.border(2.5, k.ink) } else { base };
    let small = |ink| text(label.clone()).font(TextStyle::new(13.0, 400.0).lh(14.5)).color(ink);
    let name = dates::month_and_day(day);
    let Some(e) = s.entry(day) else {
        let e = base.role("image").label(format!("{name}, {}", if day > today { "not here yet" } else { "not played" })).child(small(k.soft));
        return if day > today { e } else { e.fill(k.boxed) };
    };
    let (fill, ink) = match e.score { 80.. => (k.hit, k.white), 40.. => (k.sun, k.on_sun), _ => (k.line, k.ink) };
    press(base, Act::Result(day)).label(format!("{name}, scored {}", e.score)).disabled(s.past(day).is_none()).fill(fill)
        .child(small(ink)).child(text(e.score.to_string()).font(TextStyle::new(17.0, 700.0).lh(18.7)).color(ink))
}

/// Two buttons with something between them.
fn turner(k: &Look, back: (&'static str, Act, bool), middle: El, on: (&'static str, Act, bool)) -> El {
    let button = |key: &'static str, (label, to, on): (&'static str, Act, bool), end: bool| {
        let e = press(row(), to).key(key).label(label).min_w(72.0).min_h(44.0).items_center().disabled(!on).opacity(if on { 1.0 } else { 0.3 });
        let e = if end { e.justify_end() } else { e };
        e.child(k.bold(label))
    };
    // The middle wraps when the text is large.
    let middle = middle.align(Align::Center).shrink().min_w(0.0);
    row().justify_between().items_center().gap(6.0).justify_between().items_center().child(button("back", back, false)).child(middle).child(button("forward", on, true))
}

pub fn history(s: &Game, k: &Look) -> El {
    let all: Vec<u32> = s.log.iter().filter(|e| e.day >= dates::FIRST).map(|e| e.score.into()).collect();
    let mean = if all.is_empty() { 0 } else { (f64::from(all.iter().sum::<u32>()) / all.len() as f64).round() as u32 };
    let title = match all.len() { 0 => "Nothing here yet".into(), 1 => "One puzzle played".into(), n => format!("{n} puzzles played") };
    let stat = |n: u32, name: &str| col().grow(1.0).flex_basis(0.0).min_w(0.0).items_center().role("image").label(format!("{name}, {n}"))
        .child(k.words(n.to_string(), 40.0, 900.0, 1.0).color(k.on_sun)).child(k.words(name, 17.0, 600.0, 1.5).color(k.on_sun).align(Align::Center));
    let stats = row().fill(k.sun).radius(18.0).py(16.0).px(8.0)
        .child(stat(mean, "Average")).child(stat(s.streak(), "Streak")).child(stat(s.best_streak(), "Best streak"));

    let (start, end) = (dates::month_start(s.month), dates::month_start(s.month + 1));
    let (can_back, can_on) = s.months();
    let w = (k.width - 6.0 * GAP) / 7.0;
    let mut squares: Vec<El> = (0..dates::weekday(start)).map(|_| el().w(w)).collect();
    squares.extend((start..end).map(|d| cell(s, k, d, (d - start + 1).to_string())));
    let calendar = col().gap(GAP)
        .child(turner(k, ("Earlier", Act::Month(-1), can_back), k.bold(dates::month_name(s.month)), ("Later", Act::Month(1), can_on)))
        .child(row().gap(GAP).a11y_hidden().children(["S", "M", "T", "W", "T", "F", "S"].map(|d| el().w(w).center().child(k.words(d, 14.0, 400.0, 1.5).color(k.soft)))))
        .child(row().flex_wrap().gap(GAP).children(squares));

    let steps = [(100, 100, "100"), (80, 99, "80s and 90s"), (60, 79, "60s and 70s"), (40, 59, "40s and 50s"), (0, 39, "Under 40")]
        .map(|(lo, hi, name)| (name, all.iter().filter(|x| (lo..=hi).contains(*x)).count()));
    let most = steps.iter().map(|x| x.1).max().unwrap_or(0).max(1) as f32;
    let label = 104.0 * k.zoom.max(1.0);
    let track = k.width - label - 20.0 - 24.0 * k.zoom.max(1.0);
    let spread = col().gap(7.0).children(steps.map(|(name, n)| row().items_center().gap(10.0).role("image").label(format!("{name}: {n}"))
        .child(k.body(name).w(label))
        .child(el().w(track).h(20.0).radius(6.0).fill(k.boxed).child(el().h(20.0).radius(6.0).w(track * n as f32 / most).fill(k.hit)))
        .child(k.bold(n.to_string()))));
    let learned = s.learned();
    let learned = (!learned.is_empty()).then(|| col().child(k.title("What you’ve learned", 24.0).mb(8.0)).children(learned.into_iter().filter_map(|(day, p)| {
        let say = &p.takeaway.as_ref()?.say;
        let from = format!("{}, {}", p.title, dates::month_and_day(day));
        Some(press(col(), Act::Result(day)).key(format!("learned-{day}")).label(format!("{say} {from}")).py(12.0).gap(2.0).border_sides([1.0, 0.0, 0.0, 0.0], k.line)
            .child(k.words(say, 18.0, 700.0, 1.3)).child(k.soft(from)))
    })));
    let body = page(k).child(k.ask(title)).child(stats).child(calendar).children(learned)
        .child(k.title("Your scores", 24.0)).child(spread)
        .child(k.soft("Tap a day to see its lesson, your result and the answers. Each puzzle can be played once, on its own day."))
        .pb(24.0 + k.safe[2]);
    screen(bar(k, "History", None), body, None)
}

pub fn lesson(s: &Game, c: &Play, k: &Look) -> El {
    let p = &c.p;
    let f = &p.viz[s.frame.min(p.viz.len() - 1)];
    let pointers = p.viz.iter().any(|v| v.pointers.iter().any(Option::is_some));
    let picture = col().fill(k.boxed).radius(18.0).pt(22.0).px(14.0).pb(12.0)
        .child(cells(f, pointers, k))
        .child(k.body(&f.text).align(Align::Center).mt(10.0).min_h(17.0 * 4.5 * k.zoom))
        .child(turner(k, ("Back", Act::Turn(-1), s.frame > 0), k.soft(format!("{} of {}", s.frame + 1, p.viz.len())), ("Next", Act::Turn(1), s.frame + 1 < p.viz.len())));
    let body = page(k)
        .child(k.h1(&p.title))
        .child(k.body(&p.idea[0]))
        .child(picture)
        .child(k.body(&p.idea[1]))
        .child(cue(k, p))
        .children(p.more.as_ref().map(|m| deeper(k, m)));
    let (label, to) = if s.again { ("Back to your result", Act::Close) } else if c.m.started() { ("Back to the puzzle", Act::Play) } else { ("Start the puzzle", Act::Play) };
    screen(bar(k, &p.topic, None), body, Some(dock(k, label, to, true)))
}

fn cells(f: &Frame, pointers: bool, k: &Look) -> El {
    let room = k.width - 28.0;
    let spoken: Vec<String> = f.cells.iter().zip(&f.marks).zip(&f.pointers).filter(|((_, m), _)| !(f.tree && **m == '#')).map(|((x, m), p)| {
        let state = match m { 'a' => " active", 'd' => " ruled out", 'g' => " found", '#' => "wall", _ => "" };
        let x = if x.is_empty() && *m != '#' { "blank" } else { x };
        format!("{x}{state}{}", p.as_ref().map(|p| format!(" ({p})")).unwrap_or_default())
    }).collect();
    let cell = |i: usize, w: f32| {
        let (fill, ink) = match f.marks[i] {
            'a' => (k.sun, k.on_sun),
            'g' => (k.hit, k.white),
            '#' => (k.ink, k.ink),
            _ => (k.key, k.ink),
        };
        let plain = matches!(f.marks[i], '.' | 'd');
        let size = (k.vw * 0.037).clamp(13.0, 17.0);
        let face = el().min_h(46.0).radius(if f.tree { 23.0 } else { 9.0 }).fill(fill).center().px(3.0)
            .opacity(if f.marks[i] == 'd' { 0.42 } else { 1.0 })
            .child(text(f.cells[i].clone()).font(TextStyle::new(size, 700.0).lh(size * 1.1)).color(ink).wrap().align(Align::Center).shrink());
        let face = if plain { face.border(1.5, k.line) } else { face };
        let face = if f.tree { face.w(46.0).self_center() } else { face };
        let under = pointers.then(|| text(f.pointers[i].clone().unwrap_or_default())
            .font(TextStyle::new(13.0, 400.0).lh(16.0)).color(k.soft).wrap().align(Align::Center).min_h(20.0).mt(4.0));
        col().w(w).opacity(if f.tree && f.marks[i] == '#' { 0.0 } else { 1.0 }).child(face).children(under)
    };
    let grid = if f.tree {
        // Level by level: 1, 2, then 4 circles, each centered over its children.
        let w = room.min(355.0);
        col().gap(14.0).children([0..1, 1..3, 3..7].into_iter().map(|level| {
            let each = w / level.len() as f32;
            row().justify_center().children(level.map(|i| cell(i, each)))
        }))
    } else {
        let n = f.grid.unwrap_or(f.cells.len());
        let most: f32 = if n > 4 { 62.0 } else if f.grid.is_some() { 58.0 } else { 96.0 };
        let w = most.min((room - 5.0 * (n as f32 - 1.0)) / n as f32);
        let all: Vec<usize> = (0..f.cells.len()).collect();
        col().gap(5.0).children(all.chunks(n).map(|line| row().justify_center().gap(5.0).children(line.iter().map(|i| cell(*i, w)))))
    };
    el().w_full().role("image").label(format!("Picture: {}", spoken.join(", "))).child(grid.grow(1.0).min_w(0.0).a11y_hidden())
}
