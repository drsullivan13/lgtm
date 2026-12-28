//! The rounds of a puzzle. Each kind has its own order of them.

use super::*;
use crate::game::{Choice, Just, Play, commas};
use crate::puzzle::{Bar, Build, Hands, Kind, Line, Pull, Question, Reply, Symptom};
use rune::{Drag, Phase};

pub fn round(s: &Game, c: &Play, k: &Look) -> El {
    match (&c.p.kind, c.m.stage) {
        (Kind::Build(b), 0) => build(s, c, b, k),
        (Kind::Build(b), 2) => steer(s, c, b, k),
        (Kind::Review(pr, _), 0) => find(s, c, pr, k),
        (Kind::Case(_, h, _), 1) => hands(s, c, h, k),
        (Kind::Review(_, r) | Kind::Case(_, _, r), 2) => comment(s, c, r, k),
        (Kind::Review(_, r) | Kind::Case(_, _, r), 3) => verdict(s, c, r, k),
        _ => cost(s, c, k),
    }
}

/// The page of a round, with a hint on the first daily puzzle someone ever plays.
fn sheet(s: &Game, c: &Play, k: &Look) -> El {
    let first = !c.practice && s.newcomer() && !c.over() && c.m.verdict.is_none() && s.motion.flip().is_none();
    page(k).children(first.then(|| {
        let start = "First time?";
        row().border_sides([0.0, 0.0, 0.0, 4.0], k.disc).pl(12.0).py(2.0).key("first")
            .child(k.body(format!("{start} {}", hint_for(c))).spans(vec![rune::Span::new(0, start.len()).weight(700.0)]).grow(1.0).min_w(0.0))
    }))
}
/// The website has the same words.
fn hint_for(c: &Play) -> String {
    let order = c.p.cost.options.iter().any(|o| o.starts_with("O("));
    match (&c.p.kind, c.m.stage) {
        (Kind::Case(..), 0) if order => "Compare the numbers from row to row. O(\u{a0}) is short for how the work grows with the data: with O(n), twice the data means twice the work.".into(),
        (Kind::Case(..), 0) => "Compare the numbers from row to row. How they grow tells you what the code is doing.".into(),
        (Kind::Case(..), 1) => "Do this step yourself, the way the better code would. Tap to choose, and tap again to undo.".into(),
        (Kind::Build(_), 0) => format!("Put the lines in order. After you check, {} is the right line in the right place, {} belongs in another slot, and {} is a trap.", MARKS[2], MARKS[1], MARKS[0]),
        (Kind::Build(_), 1) if order => "O(\u{a0}) is short for how time or memory grows with the data: O(1) stays the same, and O(n) doubles when the data doubles.".into(),
        (Kind::Build(_), 1) => "Think about how it grows when the data doubles.".into(),
        (Kind::Build(_), _) => "Agents write code that looks right. Your job is to know when it isn’t.".into(),
        (Kind::Review(..), 0) => "Read the code the way you’d read a teammate’s, and tap the line that worries you.".into(),
        (Kind::Review(..), 1) => "Think about what happens to that line when there’s a lot more data.".into(),
        (_, 2) => "This is the message your agent gets. Right choices stay, so you only fix the ones that were wrong.".into(),
        (Kind::Review(..), _) => format!("{APP_NAME} means “looks good to me”: ship it. “Not yet” means you think there’s a bug."),
        (Kind::Case(..), _) => format!("Read it like a teammate’s code. {APP_NAME} means “looks good to me”: ship it. “Not yet” means you think there’s a bug."),
    }
}

fn top(k: &Look, title: &str, c: &Play) -> El { bar(k, title, Some((c.m.stage + 1, c.p.rounds()))) }
fn right(s: &Game, i: u8) -> bool { s.just == Some(Just::Right(i)) }
fn wrong(s: &Game, i: u8) -> bool { s.just == Some(Just::Wrong(i)) }
/// Pops the right answer, or shakes a wrong one, once.
pub fn react(s: &Game, e: El, i: u8) -> El { play(play(e, POP, right(s, i)), SHAKE, wrong(s, i)) }

/// The finished code of a library lesson.
pub fn finished(b: &Build) -> Vec<String> {
    b.code.iter().map(|(depth, line)| {
        let words = match line { Line::Given(t) => t, Line::Slot(i) => &b.tiles[*i] };
        format!("{}{words}", "  ".repeat(*depth))
    }).collect()
}

fn build(s: &Game, c: &Play, l: &Build, k: &Look) -> El {
    // While the lines turn over, everything else stays as it was before the check.
    let flip = s.motion.flip();
    let mut before = c.clone();
    if let Some((guess, turned)) = flip {
        before.m.tries.pop();
        for (i, t) in turned.iter().enumerate() { before.m.slots[i] = Some(guess[i]).filter(|_| t.0.is_some() || !before.m.locked(i)) }
        before.m.next = None;
    }
    let c = &before;
    let (m, done, won, marks) = (&c.m, c.over(), c.won(), c.m.marks());
    let badge = |t: String, fill: Color, ink: Color| el().size(24.0, 24.0).radius(7.0).fill(fill).center()
        .child(text(t).font(TextStyle::new(14.0, 700.0)).color(ink));
    let slot = |i: usize| {
        let base = row().min_h(44.0).items_center().gap(9.0).pl(6.0).pr(10.0).py(5.0).radius(10.0);
        let base = play(base, POP, s.just == Some(Just::Solved));
        let words = |t: &str, ink| k.mono(t, 13.0).color(ink).grow(1.0).min_w(0.0);
        if m.locked(i) {
            return base.key(format!("slot-{i}")).label(format!("Slot {}, right: {}", i + 1, l.tiles[i])).fill(k.hit)
                .child(badge("✓".into(), k.white.alpha(0.2), k.white)).child(words(&l.tiles[i], k.white));
        }
        if done {
            return base.key(format!("slot-{i}")).label(format!("Slot {}, missed: {}", i + 1, l.tiles[i])).fill(k.key).border(2.0, k.miss)
                .child(badge((i + 1).to_string(), k.line, k.ink)).child(words(&l.tiles[i], k.ink));
        }
        let tile = m.slots[i].map(|x| l.tiles[usize::from(x)].as_str());
        if let Some((_, turned)) = flip {
            let (mark, angle) = turned[i];
            let base = base.key(format!("slot-{i}")).rotate_x(angle).rotate_x_motion(rune::Anim::INSTANT);
            let t = tile.unwrap_or("");
            return match mark {
                Some(mark) => {
                    let (fill, ink) = [(k.miss, k.white), (k.sun, k.on_sun), (k.hit, k.white)][usize::from(mark)];
                    base.fill(fill).child(badge(MARKS[usize::from(mark)].into(), k.white.alpha(0.2), ink)).child(words(t, ink))
                }
                None => base.fill(k.key).border(1.5, k.line).child(badge((i + 1).to_string(), k.line, k.ink)).child(words(t, k.ink)),
            };
        }
        let e = press(base, Act::Slot(i)).key(format!("slot-{i}")).label(format!("Slot {}, {}", i + 1, tile.unwrap_or("empty")));
        let e = if tile.is_some() { e.fill(k.key) } else { e };
        let e = if m.next == Some(i) { e.border(2.5, k.disc) } else { e.border(1.5, k.line) };
        e.child(badge((i + 1).to_string(), k.line, k.ink)).child(words(tile.unwrap_or(""), k.ink))
    };
    let code = col().fill(k.boxed).radius(16.0).padding(12.0).gap(5.0).children(l.code.iter().map(|(depth, line)| {
        let e = match line { Line::Given(t) => k.mono(t, 13.0).py(2.0), Line::Slot(i) => slot(*i) };
        e.ml(*depth as f32 * 14.0)
    }));
    let tries = if marks.is_empty() {
        k.soft("Tap lines to fill the five slots. Three of the eight are traps.").key("hint")
    } else {
        let last = marks.len() - 1;
        row().key("tries").flex_wrap().gaps(8.0, 16.0)
            .children(marks.iter().enumerate().map(|(r, m)| squares(m, s.just.is_some() && r == last, k).key(format!("try-{r}"))))
    };
    let below = if done {
        let title = match m.tries.len() {
            _ if !won => "Out of tries. Here’s how it goes".into(),
            1 => "First try".into(),
            n => format!("Solved in {n} tries"),
        };
        why(k, title, "Why the traps fail:", s.just == Some(Just::Solved)).children(l.no.iter().enumerate().map(|(i, why)| {
            col().mt(4.0).child(k.mono(&l.tiles[5 + i], 13.0)).child(k.body(why))
        }))
    } else {
        // What the tries so far say about a tile: a trap, or slots it doesn't go in.
        let out = |x: u8| m.tries.iter().zip(&marks).any(|(t, m)| (0..5).any(|i| t[i] == x && m[i] == 0));
        let not = |x: u8| (0..5).filter(|i| m.tries.iter().zip(&marks).any(|(t, m)| t[*i] == x && m[*i] == 1)).map(|i| (i + 1).to_string()).collect::<Vec<_>>();
        let left = m.bank.iter().copied().filter(|x| !m.slots.contains(&Some(*x)) && !((*x as usize) < 5 && m.locked(*x as usize)));
        row().key("tiles").flex_wrap().gap(8.0).children(left.map(|x| {
            let words = &l.tiles[usize::from(x)];
            let (trap, wrong) = (out(x), not(x));
            let hint = if trap { "Trap".into() } else if wrong.is_empty() { String::new() } else { format!("Not slot {}", wrong.join(" or ")) };
            let moved = !trap && !wrong.is_empty();
            let ink = if moved { k.on_sun } else { k.ink };
            let code = k.mono(words, 13.0).color(ink);
            let code = if trap { code.strike(0, words.len(), None) } else { code };
            let e = press(col(), Act::Tile(x)).key(format!("tile-{x}"))
                .label(if hint.is_empty() { words.clone() } else { format!("{words}. {hint}") })
                .max_w_full().min_h(44.0).justify_center().px(12.0).py(8.0).radius(11.0).child(code);
            let e = if moved { e.fill(k.sun).shadow(2.0, 0.0, Color::srgb(0xb98e00)) }
                else if trap { e.fill(k.key).border(1.5, k.line).opacity(0.62) }
                else { e.fill(k.key).border(1.5, k.line).shadow(2.0, 0.0, k.line) };
            e.children((!hint.is_empty()).then(|| k.words(hint, 13.0, 600.0, 1.2).color(ink).mt(3.0)))
        }))
    };
    let body = sheet(s, c, k).child(k.body(&l.task)).child(code).child(tries).child(below);
    let foot = if done { dock(k, "Next: what does it cost?", Act::Stage, true) } else {
        let left = if c.left() == 1 { "Last try".into() } else { format!("{} tries left", c.left()) };
        dock(k, format!("Check it. {left}"), Act::Check, m.ready() && flip.is_none())
    };
    screen(top(k, "Build it", c), body, Some(foot))
}

/// The look of one answer: open, picked, right or wrong.
#[derive(Clone, Copy, PartialEq)]
pub enum State { Open, On, Yes, No }

/// One answer to pick. `after` is what stands behind it.
pub fn option(k: &Look, words: El, label: String, state: State, after: &str, off: bool, to: Act) -> El {
    let ink = match state { State::Yes => k.white, State::No => k.soft, _ => k.ink };
    let e = press(row(), to).label(label).disabled(off).a11y_selected(state == State::On).items_center().gap(12.0).min_h(52.0).px(16.0).py(12.0).radius(14.0)
        .child(words.color(ink).grow(1.0).min_w(0.0))
        .children((!after.is_empty()).then(|| k.words(after, 17.0, if state == State::Yes { 700.0 } else { 400.0 }, 1.35).color(ink)));
    match state {
        State::Yes => e.fill(k.hit),
        State::No => e.fill(k.boxed).border(1.5, k.line),
        State::On => e.border(3.0, k.disc),
        State::Open => e.border(1.5, k.line),
    }
}

fn answer(s: &Game, k: &Look, q: &Question, i: u8, c: &Play, picks: &[u8], big: bool, hint: &str, to: Act) -> El {
    let (yes, no) = (c.over() && i == q.answer, picks.contains(&i) && i != q.answer);
    let words = &q.options[usize::from(i)];
    let (state, after, spoken) = if yes { (State::Yes, "✓", "right") } else if no { (State::No, hint, if hint == "×" { "not this one" } else { hint }) } else { (State::Open, "", "") };
    let shown = if big { k.words(words, 20.0, 600.0, 1.35) } else { k.words(words, 17.0, if yes { 600.0 } else { 400.0 }, 1.35) };
    react(s, option(k, shown, if spoken.is_empty() { words.clone() } else { format!("{words}, {spoken}") }, state, after, c.over() || no, to), i)
        .key(format!("option-{i}"))
}

/// The chart, in three columns: name, bar, number.
fn chart<'a>(k: &Look, bars: &'a [Bar], inset: f32, line: impl Fn(usize, &'a Bar, f32) -> (El, El, String)) -> El {
    let z = k.zoom.clamp(1.0, 1.25);
    let (name, number) = (112.0 * z, 60.0 * z);
    let track = k.width - inset - name - number - 20.0;
    col().gap(8.0).children(bars.iter().enumerate().map(|(i, b)| {
        let (bar, value, spoken) = line(i, b, track);
        row().items_center().gap(10.0).role("image").label(format!("{}: {spoken}", b.name))
            .child(k.words(&b.name, 17.0, 400.0, 1.3).w(name))
            .child(el().w(track).h(26.0).radius(7.0).child(bar))
            .child(value.w(number))
    }))
}
fn number(k: &Look, t: &str) -> El { k.words(t, 17.0, 700.0, 1.3).align(Align::End) }

fn cost(s: &Game, c: &Play, k: &Look) -> El {
    let (q, done, p) = (&c.p.cost, c.over(), &c.p);
    let (title, next) = match p.kind {
        Kind::Build(_) => ("Price it", "Next: check your agent"),
        Kind::Review(..) => ("Price it", "Next: tell your agent"),
        Kind::Case(..) => ("Read the signs", "Next: work out a better way"),
    };
    let body = match &p.kind {
        Kind::Build(b) => sheet(s, c, k).child(code(k, &finished(b), None).key("peek")),
        Kind::Review(pr, _) => sheet(s, c, k).child(code(k, &pr.code, Some(pr.answer.into())).key("peek")),
        Kind::Case(x, ..) => sheet(s, c, k).child(said(k, "Your app, this morning").child(k.body(&x.say))).child(chart(k, &x.bars, 0.0, |_, b, track| (
            el().w(track).h(26.0).radius(7.0).fill(k.boxed).child(el().w((track * b.part).max(2.0)).h(26.0).radius(7.0).fill(k.disc)),
            number(k, &b.before), b.before.clone(),
        ))),
    };
    let body = body.child(k.ask(&q.ask)).child(col().gap(9.0).children((0..q.options.len() as u8).map(|i| {
        let hint = if q.pick { "×" } else if i < q.answer { "More than this" } else { "Less than this" };
        answer(s, k, q, i, c, &c.m.cost, true, hint, Act::Cost(i))
    })));
    if !done {
        let left = k.soft(if c.m.cost.is_empty() { "Two tries." } else { "One try left." });
        return screen(top(k, title, c), body.child(left), None);
    }
    let head = if c.won() { "That’s it".into() } else { format!("It’s {}", q.options[usize::from(q.answer)]) };
    let body = body.child(why(k, head, &q.why, s.just.is_some()));
    let body = match p.kind {
        Kind::Build(_) => body.child(race(s, c, "Run it both ways", k)),
        Kind::Review(..) => body.child(race(s, c, "Watch them race", k)),
        Kind::Case(..) => body,
    };
    screen(top(k, title, c), body, Some(dock(k, next, Act::Stage, true)))
}

fn race(s: &Game, c: &Play, title: &str, k: &Look) -> El {
    let r = &c.p.race;
    let last = r.sizes.len() - 1;
    let at = s.size.min(last);
    let [slow, fast] = [r.work[0][at], r.work[1][at]];
    let most = slow.max(fast).max(1);
    let part = s.motion.race();
    let now = (most as f64 * part).round() as u64;
    let track = k.width - 32.0;
    let amount = |work: u64| format!("{} {}", commas(work), r.unit);
    // A long number goes under its name, for both lanes and for the whole race, so nothing jumps.
    let long = [(&r.slow, slow), (&r.fast, fast)].iter().any(|(name, work)| {
        let letters = name.chars().count() + 2 + amount(*work).chars().count();
        letters as f32 * 8.2 * k.zoom + 12.0 > track
    });
    let lane = |name: &str, work: u64, fill: Color| {
        let (work, over) = if part < 1.0 { (work.min(now), work <= now) } else { (work, false) };
        col().mt(8.0).gap(4.0)
            .child(if long { col() } else { row().justify_between().gap(12.0) }
                .child(k.words(if over { format!("{name} ✓") } else { name.to_owned() }, 17.0, 600.0, 1.5).min_w(0.0))
                .child(k.words(amount(work), 17.0, 600.0, 1.5)))
            .child(el().w(track).h(22.0).radius(6.0).fill(k.line).clip_rounded(6.0).a11y_hidden()
                .child(el().h(22.0).w((track as f64 * work as f64 / most as f64).max(2.0) as f32).fill(fill).instant_changes()))
    };
    let size = format!("{} {}", commas(r.sizes[at]), r.of);
    const KNOB: f32 = 28.0;
    let along = (track - KNOB) * at as f32 / last as f32;
    let slider = el().key("size").w(track).h(44.0)
        .role("slider").label("Size").a11y_value(size.clone()).range_value(at as f64, 0.0, last as f64).range_step(1.0).focusable(true)
        .on_step(move |s: &mut Game, by, tx| act(s, Act::Size(s.size.saturating_add_signed(by as isize).min(last)), tx))
        .on_set_value(move |s: &mut Game, v, tx| act(s, Act::Size((v.round().max(0.0) as usize).min(last)), tx))
        .touch_drag_axis(true)
        .on_drag(move |s: &mut Game, d: &mut Drag, tx| if d.phase != Phase::Up {
            let at = ((d.x - KNOB / 2.0) / (d.w - KNOB) * last as f32).round().clamp(0.0, last as f32);
            act(s, Act::Size(at as usize), tx);
        })
        .child(el().absolute(0.0, 19.0).size(track, 6.0).radius(3.0).fill(k.line))
        .child(el().absolute(0.0, 19.0).size(along + KNOB / 2.0, 6.0).radius(3.0).fill(k.disc))
        .child(el().absolute(along, 8.0).size(KNOB, KNOB).radius(KNOB / 2.0).fill(k.disc).border(3.0, k.white).shadow(1.0, 4.0, Color::srgba(0x00000055)));
    let lanes = col().key("lanes").on_visible(|s: &mut Game, on, tx| if on { s.seen(Show::Race, tx) })
        .child(k.body(size)).child(lane(&r.slow, slow, k.disc)).child(lane(&r.fast, fast, k.hit));
    note(k).key("race").child(k.title(title, 20.0)).child(lanes)
        .child(k.words("Drag to change the size", 17.0, 600.0, 1.5).mt(10.0)).child(slider)
        .child(row().child(k.link("Race again", Act::Race, k.ink).key("again")))
}

fn steer(s: &Game, c: &Play, b: &Build, k: &Look) -> El {
    let (q, done, picks) = (&b.steer, c.over(), &c.m.steer);
    let answers = if b.lines {
        col().fill(k.boxed).radius(16.0).padding(8.0).gap(3.0).children(q.options.iter().enumerate().map(|(i, words)| {
            let (i, t) = (i as u8, words.trim());
            let (yes, no) = (done && i == q.answer, picks.contains(&i) && i != q.answer);
            let ink = if yes { k.white } else if no { k.soft } else { k.ink };
            let line = code_line(k, words).color(ink);
            let line = if no { line.strike(0, t.len(), None) } else { line };
            let e = press(row(), Act::Steer(i)).label(format!("{t}{}", if yes { ", right" } else if no { ", not this one" } else { "" }))
                .disabled(done || no).items_center().gap(12.0).min_h(44.0).px(10.0).py(8.0).radius(9.0)
                .child(line.grow(1.0).min_w(0.0))
                .children((yes || no).then(|| k.bold(if yes { "✓" } else { "×" }).color(ink)));
            let e = if yes { e.fill(k.hit) } else if done || no { e } else { e.fill(k.key) };
            react(s, e, i).key(format!("option-{i}"))
        }))
    } else {
        col().gap(9.0).children(c.m.opts.iter().map(|i| answer(s, k, q, *i, c, picks, false, "×", Act::Steer(*i))))
    };
    let body = sheet(s, c, k).child(said(k, "Your agent says").child(k.body(&b.say))).child(k.ask(&q.ask)).child(answers);
    if !done {
        let left = k.soft(if picks.is_empty() { "Two tries." } else { "Not that one. One try left." });
        return screen(top(k, "Check your agent", c), body.child(left), None);
    }
    let body = body.child(why(k, if c.won() { "Good catch" } else { "Here’s the one" }, &q.why, s.just.is_some())).child(tip(k, "Habit to keep", &c.p.tip));
    screen(top(k, "Check your agent", c), body, Some(dock(k, "See your score", Act::Stage, true)))
}

/// Review, round 1: tap the line that will hurt.
fn find(s: &Game, c: &Play, pr: &Pull, k: &Look) -> El {
    let (done, m) = (c.over(), &c.m);
    let lines = pr.code.iter().enumerate().map(|(i, x)| {
        let n = i as u8;
        if x.trim().is_empty() { return el().h(10.0) }
        let heat = if m.find.contains(&n) { Some(crate::engine::near(n, pr.answer)) } else { None };
        let told = done && heat.is_none() && n == pr.answer;
        let (fill, ink) = match heat {
            Some(2) => (Some(k.hit), k.white),
            Some(1) => (Some(k.sun), k.on_sun),
            Some(_) => (Some(k.line), k.ink),
            None => ((!done).then_some(k.key), k.ink),
        };
        let after = match heat { Some(1) => "Close", Some(0) => "Cold", _ => "" };
        let spoken = match heat { Some(2) => ", found it", Some(1) => ", close", Some(_) => ", cold", None if told => ", this was the line", None => "" };
        let e = press(row(), Act::Line(n)).label(format!("Line {}: {}{spoken}", i + 1, x.trim())).disabled(done || heat.is_some())
            .items_center().gap(8.0).min_h(44.0).pl(4.0).pr(8.0).py(4.0).radius(9.0)
            .child(k.mono((i + 1).to_string(), 13.0).align(Align::End).color(if matches!(heat, Some(1 | 2)) { ink } else { k.soft }).w(20.0 * k.zoom))
            .child(code_line(k, x).color(ink).grow(1.0).min_w(0.0))
            .children((!after.is_empty()).then(|| k.words(after, 14.0, 700.0, 1.2).color(ink)));
        let e = if let Some(fill) = fill { e.fill(fill) } else { e };
        react(s, if told { e.border(2.5, k.disc) } else { e }, n).key(format!("line-{i}"))
    });
    let body = sheet(s, c, k).child(said(k, "Your agent opened a pull request").child(k.title(&pr.name, 24.0).mt(2.0).mb(4.0)).child(k.body(&pr.say)))
        .child(k.ask(&pr.ask)).child(col().fill(k.boxed).radius(16.0).padding(6.0).gap(2.0).children(lines));
    if !done {
        let left = if m.find.is_empty() { "Tap a line. You have four tries.".into() } else {
            format!("{}. “Close” means within two lines.", if c.left() == 1 { "Last try".into() } else { format!("{} tries left", c.left()) })
        };
        return screen(top(k, "Find it", c), body.child(k.soft(left)), None);
    }
    let title = if c.won() { ["Spotted it at first glance", "Got it on the second look", "Third time’s the charm", "Found it just in time"][m.find.len() - 1] } else { "It slipped past you" };
    screen(top(k, "Find it", c), body.child(why(k, title, &pr.why, s.just.is_some())), Some(dock(k, "Next: what does it cost?", Act::Stage, true)))
}

/// Case, round 2: do one step of the algorithm by hand.
fn hands(s: &Game, c: &Play, h: &Hands, k: &Look) -> El {
    let (done, m, n) = (c.over(), &c.m, h.things.len());
    let many = n > 6;
    let gap = if many { 4.0 } else { 7.0 };
    // Long words get three in a row.
    let across = if h.things.iter().any(|x| x.chars().count() > 6) { n.min(3) } else { n };
    let w = ((k.width - gap * (across as f32 - 1.0)) / across as f32).floor();
    let name = |i: usize| h.names.get(i).filter(|x| !x.is_empty());
    let big = if many { 17.0 } else { 19.0 } * k.zoom.min(1.15);
    let things = h.things.iter().enumerate().map(|(i, x)| {
        let t = i as u8;
        let (mine, on) = (h.answer.contains(&t), m.held.contains(&t));
        let base = col().w(w).min_h(84.0).center().gap(2.0).radius(if many { 10.0 } else { 14.0 });
        let words = |under: &str, ink: Color, soft: Color, cut: bool| {
            let name = text(x.clone()).font(TextStyle::new(big, 700.0).lh(big * 1.3)).color(ink).wrap().align(Align::Center);
            let small = 14.0 * k.zoom.min(1.15);
            [if cut { name.strike(0, x.len(), None) } else { name }, text(under.to_owned()).font(TextStyle::new(small, 400.0).lh(small * 1.4)).color(soft)]
        };
        if h.open == Some(i) { return base.key(format!("thing-{i}")).role("image").label(format!("{x}, {}", name(i).map_or("next", |x| x))).fill(k.sun).children(words(name(i).map_or("Next", |x| x), k.on_sun, k.on_sun, false)) }
        let under = if done { if mine { h.on.clone() } else { h.off.clone() } } else if on { h.on.clone() } else if h.row.is_some() { name(i).cloned().unwrap_or_default() } else { (i + 1).to_string() };
        let called = name(i).cloned().unwrap_or_else(|| format!("number {}", i + 1));
        let e = press(base, Act::Hold(t)).key(format!("thing-{i}")).a11y_selected(on).disabled(done)
            .label(if done || on { format!("{x}, {called}, {under}") } else { format!("{x}, {called}") });
        if !done {
            let e = if on { e.border(3.0, k.disc) } else { e.border(1.5, k.line) };
            return e.fill(k.key).children(words(&under, k.ink, k.soft, false));
        }
        if mine != h.drop { play(e.fill(k.hit), POP, right(s, 0)).children(words(&under, k.white, k.white, false)) }
            else { play(e.fill(k.line), POP, right(s, 0)).children(words(&under, k.ink, k.soft, h.drop)) }
    });
    let body = sheet(s, c, k).child(k.ask(&h.ask)).child(k.body(&h.say))
        .child(col().gap(8.0).children(h.row.as_ref().map(|x| k.soft(x))).child(play(row().flex_wrap().gap(gap), SHAKE, wrong(s, 0)).children(things)));
    if !done {
        let words = match m.hands.last() {
            None if h.hints.is_empty() => "You have three tries.".to_owned(),
            None => "You have three tries, with a hint after each miss.".to_owned(),
            Some(last) => {
                let how = if last.iter().all(|x| h.answer.contains(x)) { "Right so far, but there’s more." }
                    else if h.answer.iter().all(|x| last.contains(x)) { "You have them all, and some you don’t need." } else { "Not quite." };
                format!("{how} {}", if c.left() == 1 { "Last try." } else { "Two tries left." })
            }
        };
        let hint = m.hands.len().checked_sub(1).and_then(|i| h.hints.get(i)).map(|x| note(k).key("clue").child(k.title("Hint", 20.0)).child(k.body(x)));
        let body = body.child(k.soft(words)).children(hint).child(k.link("Not sure? See the lesson", Act::Review, k.ink).key("review").self_center());
        return screen(top(k, "Work it out", c), body, Some(dock(k, "Check it", Act::Try, m.can_try())));
    }
    let title = if c.won() { ["That’s the whole trick", "Now you see it", "Got there"][m.hands.len() - 1] } else { "Here’s how it goes" };
    let body = body.child(why(k, title, &h.why, s.just.is_some())).child(race(s, c, "Run it both ways", k));
    screen(top(k, "Work it out", c), body, Some(dock(k, "Next: brief your agent", Act::Stage, true)))
}

/// Review and case, round 3: put together what gets it fixed.
fn comment(s: &Game, c: &Play, r: &Reply, k: &Look) -> El {
    let (m, case) = (&c.m, matches!(c.p.kind, Kind::Case(..)));
    let title = if case { "Brief your agent" } else { "Tell your agent" };
    let marks = |sent: &[u8; 3]| sent.iter().zip(&r.parts).map(|(x, part)| if *x == part.answer { 2 } else { 0 }).collect::<Vec<u8>>();
    if c.over() {
        let head = [if case { "A brief it can’t misread" } else { "A perfect review comment" }, "Second draft, much clearer", "Third draft, but it lands"][m.sends.len() - 1];
        let mine = col().fill(k.sun).corners([18.0, 4.0, 18.0, 18.0]).px(16.0).py(14.0).gap(8.0)
            .child(k.words("You", 15.0, 700.0, 1.5).color(k.on_sun).mb(-8.0))
            .children(r.parts.iter().map(|x| k.body(&x.options[usize::from(x.answer)]).color(k.on_sun)));
        let body = sheet(s, c, k).child(k.ask(head)).child(mine)
            .child(row().flex_wrap().gaps(8.0, 16.0).children(m.sends.iter().map(|x| squares(&marks(x), k.turn != 0, k))))
            .child(note(k).child(k.title("Why it works", 20.0)).child(k.body(&r.why)));
        return screen(top(k, title, c), body, Some(dock(k, "Next: read the reply", Act::Stage, true)));
    }
    let names = if case { ["Give it the idea", "Set the budget", "Ask for proof"] } else { ["Say what’s wrong", "Say what to change", "Ask for proof"] };
    let head = if case { "Brief your agent" } else { "Write the comment that gets it fixed" };
    let words = m.sends.last().map_or("Pick one from each. You have three tries.".to_owned(), |last| {
        format!("{} of 3 right. {}", marks(last).iter().filter(|x| **x == 2).count(), if c.left() == 1 { "Last try." } else { "Two tries left." })
    });
    let parts = r.parts.iter().enumerate().map(|(i, part)| {
        col().gap(7.0).child(k.bold(names[i]).role("heading").mb(2.0)).children(part.options.iter().enumerate().map(|(j, o)| {
            let choice = c.choice(i, j as u8);
            let on = m.pick[i] == Some(j as u8);
            let fresh = s.just == Some(Just::Sent) && m.sends.last().is_some_and(|x| usize::from(x[i]) == j);
            let (state, after, spoken) = match choice {
                Choice::Right => (State::Yes, "✓", ", right"),
                Choice::Wrong => (State::No, "×", ", not this one"),
                Choice::Late => (State::No, "", ", not this one"),
                Choice::Open => (if on { State::On } else { State::Open }, "", ""),
            };
            let shown = k.words(o, 17.0, if matches!(state, State::Yes | State::On) { 600.0 } else { 400.0 }, 1.35);
            let shown = if state == State::No { shown.strike(0, o.len(), None) } else { shown };
            let e = option(k, shown, format!("{o}{spoken}"), state, after, choice != Choice::Open, Act::Pick(i, j as u8));
            play(play(e, POP, fresh && choice == Choice::Right), SHAKE, fresh && choice == Choice::Wrong).key(format!("pick-{i}-{j}"))
        }))
    });
    let body = sheet(s, c, k).child(k.ask(head)).child(k.soft(words)).children(parts);
    screen(top(k, title, c), body, Some(dock(k, "Send to your agent", Act::Post, m.pick.iter().all(Option::is_some))))
}

pub const SNEAKY: &str = "There’s one sneaky bug in here";
/// What to do about the bug, before and after the first try.
pub fn hint(tried: bool) -> &'static str { if tried { "That line is fine. One try left." } else { "Tap the line it’s on. You have two tries." } }

/// How the last round turned out.
pub fn judged(c: &Play) -> &'static str {
    let ok = c.p.reply().is_some_and(|r| r.ok);
    match (c.won(), ok) {
        (true, true) => "Good call. Ship it",
        (true, false) if c.found() || c.m.hunt.as_ref().is_none_or(Vec::is_empty) => "You caught it",
        (true, false) => "You blocked it, but the bug hid from you",
        (false, true) => "This one was ready to ship",
        (false, false) if c.found() => "You found it, but it had already shipped",
        (false, false) => "You shipped a bug",
    }
}

/// A word stamped on the code, a little crooked.
fn stamp(k: &Look, word: &'static str, good: bool, now: bool) -> El {
    let (fill, ink) = if good { (k.hit, k.white) } else { (k.disc, k.on_sun) };
    row().justify_end().px(4.0).pb(6.0).pt(6.0).child(play(row().key("stamp").transition(Transition::none()), SLAM, now).child(
        el().px(16.0).py(4.0).radius(12.0).fill(fill).rotate(-0.157).child(text(word).font(TextStyle::new(38.0, 900.0).lh(42.0)).color(ink))))
}

/// The agent's code with the bug crossed out and the corrected line under it.
fn patched(k: &Look, r: &Reply) -> El {
    let Some((bug, fixed)) = &r.bug else { return code(k, &r.code, None) };
    let line = |x: El, fill: Option<Color>| {
        let e = row().px(6.0).py(1.5).radius(6.0).child(x.shrink());
        if let Some(fill) = fill { e.fill(fill) } else { e }
    };
    col().fill(k.boxed).radius(16.0).padding(12.0).children(r.code.iter().enumerate().flat_map(|(i, x)| {
        if i != usize::from(*bug) { return vec![line(code_line(k, x), None)] }
        vec![
            line(code_line(k, x).strike(0, x.trim_start().len(), None), Some(k.minus)).label(format!("The bug: {}", x.trim())).role("image"),
            line(code_line(k, fixed), Some(k.plus)).label(format!("Fixed: {}", fixed.trim())).role("image").mt(3.0),
        ]
    }))
}

/// Review and case, round 4: the agent sends code. One tap decides. If there was a bug, the next job is to find it.
fn verdict(s: &Game, c: &Play, r: &Reply, k: &Look) -> El {
    let now = s.just == Some(Just::Judged);
    let reply = || said(k, "Your agent replied").key("reply").child(k.body(&r.say));
    let stamping = s.motion.stamping();
    if c.m.verdict.is_none() || stamping {
        let shown = code(k, &r.code, None).children(stamping.then(|| stamp(k, APP_NAME, true, true)));
        let body = sheet(s, c, k).child(reply()).child(shown.key("code"))
            .child(k.ask("Is it ready to merge?").key("ask")).child(k.soft("You get one shot. Agents can fix one thing and break another.").key("rule"));
        let buttons = row().gap(10.0)
            .child(k.outline("Not yet", Act::Judge(false), k.ink).key("no").grow(1.0).flex_basis(0.0))
            .child(k.button(format!("👍 {APP_NAME}"), Act::Judge(true), k.hit, k.white).label(format!("{APP_NAME}, merge it")).key("yes").grow(1.0).flex_basis(0.0));
        return screen(top(k, "Merge it?", c), body, Some(dock_with(k, buttons)));
    }
    if !c.over() { return hunt(s, c, r, k) }
    let won = c.won();
    let word = match (r.ok, won) { (true, true) => APP_NAME, (true, false) => "Too careful", (false, true) => "Bug caught", (false, false) => "Bug shipped" };
    let shown = play(patched(k, r).child(stamp(k, word, won, now)), SHAKE, now && !won);
    let head = format!("{} {}", if won { "✓" } else { "×" }, judged(c));
    let body = sheet(s, c, k).child(reply()).child(shown.key("code"))
        .child(why(k, head, &r.verdict, now).border(3.0, if won { k.hit } else { k.disc }));
    let body = if let Kind::Case(x, ..) = &c.p.kind { body.child(recovery(s, x, r.ok, k)) } else { body };
    screen(top(k, "Merge it?", c), body, Some(dock(k, "See your score", Act::Stage, true)))
}

fn hunt(s: &Game, c: &Play, r: &Reply, k: &Look) -> El {
    let blocked = c.m.verdict == Some(false);
    let now = s.just == Some(Just::Judged);
    let tapped = c.m.hunt.as_deref().unwrap_or_default();
    let (fill, ink) = if blocked { (k.hit, k.white) } else { (k.disc, k.on_sun) };
    let words = format!("{} {}", if blocked { "You were right to block it." } else { "It just went to production." }, hint(!tapped.is_empty()));
    let alarm = col().key("alarm").transition(Transition::none()).fill(fill).radius(16.0).padding(16.0)
        .child(k.bold(if blocked { "Good call" } else { "Not so fast" }).color(ink))
        .child(k.words(SNEAKY, 26.0, 800.0, 1.1).role("heading").color(ink).mt(2.0).mb(6.0))
        .child(k.body(words).color(ink));
    let lines = r.code.iter().enumerate().map(|(i, x)| {
        let n = i as u8;
        if x.trim().is_empty() { return el().h(10.0) }
        let cold = tapped.contains(&n);
        let e = press(row(), Act::Hunt(n)).label(format!("Line {}: {}{}", i + 1, x.trim(), if cold { ", this line is fine" } else { "" })).disabled(cold)
            .items_center().gap(8.0).min_h(44.0).pl(4.0).pr(8.0).py(4.0).radius(9.0).fill(if cold { k.line } else { k.key })
            .child(k.mono((i + 1).to_string(), 13.0).align(Align::End).color(k.soft).w(20.0 * k.zoom))
            .child(code_line(k, x).grow(1.0).min_w(0.0))
            .children(cold.then(|| k.words("Fine", 14.0, 700.0, 1.2)));
        play(e, SHAKE, wrong(s, n)).key(format!("hunt-{i}"))
    });
    let code = play(col().fill(k.boxed).radius(16.0).padding(6.0).gap(2.0), SHAKE, now && !blocked).children(lines);
    screen(top(k, "Merge it?", c), sheet(s, c, k).child(play(alarm, if blocked { POP } else { SLAM }, now)).child(code.key("lines")).pb(24.0 + k.safe[2]), None)
}

/// The payoff: the same chart as in round 1, after the fix.
fn recovery(s: &Game, x: &Symptom, ok: bool, k: &Look) -> El {
    let bars = chart(k, &x.bars, 32.0, |i, b, track| {
        let (part, old, new) = s.motion.recover(i);
        let from = track * b.part;
        let w = from + ((from * 0.01).max(5.0) - from) * part;
        let fill = if s.motion.better() { k.hit } else { k.disc };
        let value = el().h(17.0 * 1.3 * k.zoom)
            .child(number(k, &b.before).absolute(0.0, 0.0).w_full().opacity(old))
            .child(number(k, &b.after).absolute(0.0, 0.0).w_full().opacity(new));
        (el().w(track).h(26.0).radius(7.0).fill(k.line).child(el().w(w).h(26.0).radius(w.min(14.0) / 2.0).fill(fill).instant_changes()), value.instant_changes(), format!("was {}, now {}", b.before, b.after))
    });
    note(k).key("recovery").child(k.title(if ok { "Your app, an hour later" } else { "Your app, with that fixed" }, 20.0))
        .child(bars.mt(6.0).on_visible(|s: &mut Game, on, tx| if on { s.seen(Show::Recover, tx) }))
}
