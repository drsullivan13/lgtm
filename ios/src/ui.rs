//! The screens. `app/app.js` and `app/style.css` are the reference for wording, colors and sizes.

use crate::game::{APP_NAME, Game, Play, Screen, TRIES, commas};
use crate::lessons::{self, Frame, Line, Question};
use rune::{
    Align, Color, Cx, Drag, El, Haptic, HapticOutcome, ImpactStrength, LiveRegion, Phase, ScrollSpec, Shape, Share, Span,
    TextStyle, Transition, Tx, col, el, row, text,
};

/// Everything a tap can do. Every button goes through `act`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Home,
    ReadDaily,
    PlayDaily,
    Practice(usize),
    Play,
    TodaysResult,
    Turn(isize),
    Slot(usize),
    Tile(u8),
    Check,
    Cost(u8),
    Steer(u8),
    Stage,
    Size(usize),
    Share,
}

pub fn act(s: &mut Game, act: Act, tx: &mut Tx) {
    let tap = Haptic::Impact(ImpactStrength::Light);
    match act {
        Act::Home => s.home(),
        Act::ReadDaily => s.read_daily(),
        Act::PlayDaily => s.play_daily(),
        Act::Practice(id) => s.practice(id),
        Act::Play => s.play(),
        Act::TodaysResult => s.todays_result(),
        Act::Turn(by) => {
            let Some(l) = s.cur.as_ref().map(Play::lesson) else { return };
            s.frame = s.frame.saturating_add_signed(by).min(l.viz.len() - 1);
            tx.haptic(Haptic::Selection);
            say(tx, &l.viz[s.frame].text);
        }
        Act::Slot(slot) => {
            s.clear_slot(slot);
            tx.haptic(Haptic::Selection);
        }
        Act::Tile(tile) => if s.place(tile) { tx.haptic(tap) },
        Act::Check => {
            let Some(marks) = s.check() else { return };
            let count = |k| marks.iter().filter(|m| **m == k).count();
            let c = s.cur.as_ref().expect("a puzzle was just checked");
            if c.build_try() > 0 {
                tx.haptic(Haptic::Notify(HapticOutcome::Success));
                say(tx, "Solved.");
            } else if c.build_over() {
                tx.haptic(Haptic::Notify(HapticOutcome::Error));
                say(tx, "Out of tries.");
            } else {
                tx.haptic(Haptic::Notify(HapticOutcome::Warning));
                say(tx, &format!("{} right, {} in another slot, {} not used.", count(2), count(1), count(0)));
            }
            tx.scroll_into_view("tries");
        }
        Act::Cost(option) => {
            let right = s.pick_cost(option);
            picked(right, tx);
        }
        Act::Steer(option) => {
            let right = s.pick_steer(option);
            picked(right, tx);
        }
        Act::Stage => s.next_stage(),
        Act::Size(size) => if s.size != size {
            s.size = size;
            tx.haptic(Haptic::Selection);
        },
        Act::Share => if let Some(t) = s.share_text() {
            tx.share(Share::new().text(t), "share", |s: &mut Game, result, tx| {
                s.shared = match result {
                    Ok(Some(_)) => Some("Shared"),
                    Ok(None) => None,
                    Err(_) => Some("Sharing didn’t work. Try again."),
                };
                if let Some(t) = s.shared { say(tx, t) }
            });
        },
    }
}

fn say(tx: &mut Tx, what: &str) {
    tx.announce(what, LiveRegion::Polite);
}

fn picked(right: Option<bool>, tx: &mut Tx) {
    let Some(right) = right else { return };
    tx.haptic(Haptic::Notify(if right { HapticOutcome::Success } else { HapticOutcome::Error }));
    say(tx, if right { "Right." } else { "Not that one." });
}

/// Colors and sizes for one build of the view.
struct Look {
    bg: Color,
    ink: Color,
    soft: Color,
    boxed: Color,
    line: Color,
    key: Color,
    hit: Color,
    miss: Color,
    sun: Color,
    on_sun: Color,
    disc: Color,
    white: Color,
    /// The user's text size.
    zoom: f32,
    /// Safe areas: top, right, bottom, left.
    safe: [f32; 4],
    /// Room for content between the side margins.
    width: f32,
    vw: f32,
}

const SIDE: f32 = 18.0;

impl Look {
    fn new(cx: &Cx<Game>) -> Look {
        let pick = |light, dark| Color::srgb(if cx.system_dark() { dark } else { light });
        let (safe, vw) = (cx.safe_area(), cx.window_size().0);
        Look {
            bg: pick(0xffffff, 0x17161c),
            ink: pick(0x17161c, 0xf6f4ef),
            soft: pick(0x5d5a68, 0xb3afbf),
            boxed: pick(0xf3f2f6, 0x24222c),
            line: pick(0xd5d2de, 0x423f4e),
            key: pick(0xffffff, 0x302e3a),
            // A little darker than the web's dark green, so white text on it is easy to read.
            hit: pick(0x0f7a55, 0x157f5a),
            miss: pick(0x777482, 0x5e5b69),
            sun: Color::srgb(0xffd23f),
            on_sun: Color::srgb(0x17161c),
            disc: Color::srgb(0xff5a36),
            white: Color::srgb(0xffffff),
            zoom: cx.system_text_scale().clamp(0.85, 1.6),
            safe,
            width: vw - safe[1].max(SIDE) - safe[3].max(SIDE),
            vw,
        }
    }
    fn style(&self, size: f32, weight: f32, lines: f32) -> TextStyle {
        let size = size * self.zoom;
        TextStyle::new(size, weight).lh(size * lines)
    }
    fn body(&self, t: impl Into<String>) -> El { self.words(t, 17.0, 400.0, 1.5) }
    fn soft(&self, t: impl Into<String>) -> El { self.body(t).color(self.soft) }
    fn words(&self, t: impl Into<String>, size: f32, weight: f32, lines: f32) -> El {
        text(t.into()).font(self.style(size, weight, lines)).color(self.ink).wrap()
    }
    fn title(&self, t: impl Into<String>, size: f32) -> El {
        self.words(t, size, 800.0, 1.1).role("heading")
    }
    fn mono(&self, t: impl Into<String>, size: f32) -> El {
        let style = self.style(size, 500.0, 1.4).mono().features("'liga' 0, 'calt' 0");
        text(t.into()).font(style).color(self.ink).wrap_anywhere()
    }
    /// The page heading: `clamp(28px, 7.4vw, 38px)`.
    fn h1(&self, t: impl Into<String>) -> El { self.title(t, (self.vw * 0.074).clamp(28.0, 38.0)) }
    fn sides(&self, e: El) -> El {
        e.pl(self.safe[3].max(SIDE)).pr(self.safe[1].max(SIDE))
    }
    fn button(&self, label: impl Into<String>, to: Act, fill: Color, ink: Color) -> El {
        let label = label.into();
        press(row(), to)
            .label(label.clone())
            .min_h(52.0).px(22.0).py(10.0).radius(14.0).center().fill(fill)
            .child(text(label).font(self.style(18.0, 700.0, 1.25)).color(ink).wrap().align(Align::Center).shrink())
    }
    fn outline(&self, label: &str, to: Act, ink: Color) -> El {
        self.button(label, to, Color::srgba(0), ink).border(2.0, ink)
    }
}

/// Makes any element a button.
fn press(e: El, to: Act) -> El {
    e.role("button").focusable(true).press_scale(0.98).on_press(move |s: &mut Game, tx: &mut Tx| act(s, to, tx))
}

pub fn view(s: &Game, cx: &mut Cx<Game>) -> El {
    let k = Look::new(cx);
    let (name, page) = match (&s.cur, s.screen) {
        (Some(c), Screen::Lesson) => (format!("lesson-{}", c.id), lesson(s, c, &k)),
        (Some(c), Screen::Play) => (format!("play-{}-{}", c.id, c.stage), match c.stage {
            0 => build(s, c, &k),
            1 => cost(s, c, &k),
            _ => steer(c, &k),
        }),
        (Some(c), Screen::Result) => (format!("result-{}", c.id), result(s, c, &k)),
        _ => ("home".to_owned(), home(s, &k)),
    };
    // A screen has its own key, so each one opens at the top.
    el().w_full().h_full().fill(k.bg).child(page.key(name).w_full().h_full().transition(Transition::none()))
}

fn screen(bar: El, body: El, dock: Option<El>) -> El {
    col().child(bar).child(col().key("scroll").grow(1.0).min_h(0.0).scroll(ScrollSpec::default()).child(body)).children(dock)
}

fn bar(k: &Look, title: &str, step: usize) -> El {
    let cross = Shape::new()
        .stroke([[3.0, 3.0], [17.0, 17.0]], 3.0, k.on_sun)
        .stroke([[17.0, 3.0], [3.0, 17.0]], 3.0, k.on_sun);
    let close = press(el(), Act::Home).key("close").label("Close").size(44.0, 44.0).ml(-12.0).center()
        .child(el().size(20.0, 20.0).shape(cross));
    let steps = (step > 0).then(|| {
        row().gap(5.0).a11y_hidden().children((1..=3).map(|i| {
            el().size(22.0, 6.0).radius(3.0).fill(if i <= step { k.on_sun } else { k.on_sun.alpha(0.2) })
        }))
    });
    k.sides(row()).pt(k.safe[0]).fill(k.sun).min_h(54.0 + k.safe[0]).items_center().gap(12.0)
        .child(close)
        .child(k.words(title, 17.0, 700.0, 1.3).color(k.on_sun).grow(1.0).min_w(0.0))
        .children(steps)
}

fn dock(k: &Look, label: impl Into<String>, to: Act, on: bool) -> El {
    let (fill, ink) = if on { (k.ink, k.bg) } else { (k.line, k.soft) };
    k.sides(col()).fill(k.bg).pt(10.0).pb(10.0 + k.safe[2]).border_sides([1.0, 0.0, 0.0, 0.0], k.line)
        .child(k.button(label, to, fill, ink).key("next").disabled(!on))
}

fn page(k: &Look) -> El { k.sides(col()).pt(22.0).pb(24.0).gap(18.0) }
fn note(k: &Look) -> El { col().fill(k.boxed).radius(16.0).padding(16.0).gap(6.0) }
fn tip(k: &Look, title: &str, words: &str) -> El {
    note(k).fill(k.sun).child(k.title(title, 20.0).color(k.on_sun)).child(k.body(words).color(k.on_sun))
}

fn days(n: u32) -> String { if n == 1 { "1 day".into() } else { format!("{n} days") } }

// Home

/// A disc cut into five lines. `lit` of them are filled, from the bottom.
fn sun(k: &Look, lit: usize) -> El {
    let w = (k.vw * 0.74).min(330.0);
    let h = w * 132.0 / 260.0;
    let disc = k.disc;
    let bands = [(0.0, 30.0), (36.0, 26.0), (68.0, 22.0), (96.0, 17.0), (119.0, 11.0)];
    el().size(w, h).self_center().mt(4.0).a11y_hidden().shape_with(move |[w, _], _| {
        let scale = w / 260.0;
        bands.iter().enumerate().fold(Shape::new(), |shape, (i, (top, tall))| {
            // Walk the circle's edge down the right side of the band and back up the left.
            let edge = |j: usize| {
                let y: f32 = top + tall * j as f32 / 24.0;
                (y, (130.0_f32.powi(2) - (130.0 - y).powi(2)).max(0.0).sqrt())
            };
            let right = (0..=24).map(edge).map(|(y, x)| [(130.0 + x) * scale, y * scale]);
            let left = (0..=24).rev().map(edge).map(|(y, x)| [(130.0 - x) * scale, y * scale]);
            shape.fill(right.chain(left).collect::<Vec<_>>(), disc.alpha(if 5 - i <= lit { 1.0 } else { 0.28 }))
        })
    })
}

fn home(s: &Game, k: &Look) -> El {
    let all = lessons::all();
    let done = s.played_today();
    let id = done.map_or_else(|| s.next_id(), |e| e.play.id);
    let l = &all.lessons[id];
    let today = s.today();
    let going = s.daily.as_ref().filter(|c| {
        done.is_none() && c.id == id && c.day == today && (!c.tries.is_empty() || c.slots.iter().any(Option::is_some))
    });
    let run = s.streak();
    let when = if done.is_some() { "Done for today" } else if s.best(id).is_some() { "Today’s review" } else { "Today’s puzzle" };
    let line = done.map_or_else(|| l.hook.clone(), |e| {
        let next = s.next_id();
        let title = &all.lessons[next].title;
        let lead = if s.best(next).is_some() { "Tomorrow you review" } else { "Next up tomorrow:" };
        format!("You scored {}. {lead} {title}{}", e.score, if title.ends_with('?') { "" } else { "." })
    });
    let lit = if done.is_some() { 5 } else { going.map_or(0, |c| (c.stage as usize + 1).min(4)) };
    let full = |label, to| k.button(label, to, k.on_sun, k.white);
    let go = if done.is_some() {
        vec![full("See your result", Act::TodaysResult).key("go")]
    } else if going.is_some() {
        vec![full("Continue the puzzle", Act::PlayDaily).key("go"), k.outline("Read the lesson", Act::ReadDaily, k.on_sun).key("read")]
    } else {
        vec![full("Read the lesson first", Act::ReadDaily).key("read"), k.outline("Jump right in", Act::PlayDaily, k.on_sun).key("go")]
    };
    let small = |t: &str| k.words(t, 17.0, 700.0, 1.5).color(k.on_sun);
    let hero = k.sides(col()).fill(k.sun)
        .child(row().justify_between().py(16.0).child(small(APP_NAME)).child(small(&if run > 0 { format!("{} in a row", days(run)) } else { "Day one".into() })))
        .child(sun(k, lit))
        .child(k.words(when, 17.0, 600.0, 1.5).color(k.on_sun).mt(20.0))
        .child(k.title(&l.title, (k.vw * 0.09).clamp(34.0, 52.0)).color(k.on_sun))
        .child(k.words(line, 18.0, 400.0, 1.5).color(k.on_sun).mt(8.0))
        .child(col().gap(10.0).mt(20.0).mb(28.0).children(go));

    let learned = (0..all.lessons.len()).filter(|i| s.best(*i).is_some()).count();
    let mut path = k.sides(col()).pt(30.0)
        .child(k.title("Your path", 24.0))
        .child(k.soft(format!("{learned} of {} learned. Open any of them to practice. Practice doesn’t change your streak or score.", all.lessons.len())).mt(4.0));
    for (u, unit) in all.units.iter().enumerate() {
        path = path.child(k.words(unit, 17.0, 700.0, 1.5).role("heading").mt(22.0).mb(8.0));
        path = path.children(all.lessons.iter().enumerate().filter(|(_, x)| x.unit == u).map(|(j, x)| {
            let best = s.best(j);
            let on = best.map_or(0, |b| (f32::from(b) / 20.0).round().max(1.0) as i32);
            let bars = col().w(26.0).gap(2.0).children((1..=5).rev().map(|i| {
                el().h(3.0).radius(2.0).fill(if i <= on { k.disc } else { k.line })
            }));
            let side = best.map_or_else(|| if x.system { "System design".into() } else { String::new() }, |b| format!("Best {b}"));
            press(row(), Act::Practice(j)).key(format!("lesson-{j}"))
                .label([x.title.as_str(), &side].iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>().join(", "))
                .min_h(50.0).py(8.0).gap(12.0).items_center().border_sides([1.0, 0.0, 0.0, 0.0], k.line)
                .child(bars)
                .child(k.body(&x.title).color(if best.is_some() { k.ink } else { k.soft }).grow(1.0).min_w(0.0))
                .child(k.soft(side))
        }));
    }
    let tips: Vec<_> = all.lessons.iter().enumerate().filter(|(i, _)| s.best(*i).is_some()).map(|(_, l)| &l.steer.tip).collect();
    let habits = k.sides(col()).pt(36.0)
        .child(k.title("Working with your agent", 24.0))
        .child(k.soft(if tips.is_empty() { "Each lesson you finish adds one habit here." } else { "One habit from each lesson you finish." }).mt(4.0).mb(14.0))
        .children(tips.into_iter().map(|t| el().py(12.0).border_sides([1.0, 0.0, 0.0, 0.0], k.line).child(k.body(t).grow(1.0).min_w(0.0))));
    let saved = if s.saved_ok() { "Your progress is saved on this device only." } else { "Your progress couldn’t be saved on this device." };
    let foot = k.sides(col()).pt(28.0).pb(28.0 + k.safe[2]).child(k.words(saved, 15.0, 400.0, 1.5).color(k.soft));
    // The strip keeps the clock and battery on yellow while the page scrolls.
    screen(el().h(k.safe[0]).fill(k.sun), col().child(hero).child(path).child(habits).child(foot), None)
}

// Lesson

fn lesson(s: &Game, c: &Play, k: &Look) -> El {
    let l = c.lesson();
    let f = &l.viz[s.frame.min(l.viz.len() - 1)];
    let turn = |key: &'static str, label: &'static str, by, on: bool| {
        press(row(), Act::Turn(by)).key(key).label(label).min_w(72.0).min_h(44.0).center().disabled(!on)
            .opacity(if on { 1.0 } else { 0.3 }).child(k.words(label, 17.0, 700.0, 1.5))
    };
    let steps = row().justify_between().items_center()
        .child(turn("back", "Back", -1, s.frame > 0))
        .child(k.soft(format!("{} of {}", s.frame + 1, l.viz.len())))
        .child(turn("forward", "Next", 1, s.frame + 1 < l.viz.len()));
    let pointers = l.viz.iter().any(|v| v.pointers.iter().any(Option::is_some));
    let picture = col().fill(k.boxed).radius(18.0).pt(22.0).px(14.0).pb(12.0)
        .child(cells(f, pointers, k))
        .child(k.body(&f.text).align(Align::Center).mt(10.0).min_h(17.0 * 4.5 * k.zoom))
        .child(steps);
    let cue = format!("Reach for it when {}.", l.cue);
    let body = page(k)
        .child(k.h1(&l.title))
        .child(k.body(&l.idea[0]))
        .child(picture)
        .child(k.body(&l.idea[1]))
        .child(k.body(cue).spans(vec![Span::new(0, "Reach for it when".len()).weight(700.0)]));
    let start = if c.tries.is_empty() { "Start the puzzle" } else { "Back to the puzzle" };
    screen(bar(k, &lessons::all().units[l.unit], 0), body, Some(dock(k, start, Act::Play, true)))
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

// Puzzle

const MARKS: [&str; 3] = ["×", "↕", "✓"];

fn squares(marks: &[u8], pop: bool, k: &Look) -> El {
    let label = marks.iter().map(|m| ["not used", "other slot", "right"][*m as usize]).collect::<Vec<_>>().join(", ");
    row().gap(4.0).role("image").label(label).children(marks.iter().enumerate().map(|(i, m)| {
        let (fill, ink) = [(k.miss, k.white), (k.sun, k.on_sun), (k.hit, k.white)][*m as usize];
        let square = el().key(format!("{i}")).size(26.0, 26.0).radius(6.0).center().fill(fill).a11y_hidden()
            .child(text(MARKS[*m as usize]).font(TextStyle::new(15.0, 800.0)).color(ink));
        if pop { square.transition(Transition::scale(0.8)) } else { square }
    }))
}

fn pick_marks(picks: &[u8], answer: u8) -> Vec<u8> {
    picks.iter().map(|p| if *p == answer { 2 } else { 0 }).collect()
}

/// The finished code, to look back at while pricing it.
fn finished(c: &Play, k: &Look) -> El {
    let l = c.lesson();
    let lines = l.code.iter().map(|(depth, line)| {
        let words = match line { Line::Given(t) => t, Line::Slot(i) => &l.tiles[*i] };
        k.mono(words, 12.0).ml(*depth as f32 * 12.0)
    });
    col().key("peek").gap(8.0)
        .child(k.words("Your finished code", 15.0, 600.0, 1.3).color(k.soft).role("heading"))
        .child(col().fill(k.boxed).radius(14.0).px(12.0).py(10.0).gap(2.0).children(lines))
}

fn build(s: &Game, c: &Play, k: &Look) -> El {
    let l = c.lesson();
    let (done, won, marks) = (c.build_over(), c.build_try() > 0, c.marks());
    let badge = |t: String, fill: Color, ink: Color| el().size(24.0, 24.0).radius(7.0).fill(fill).center()
        .child(text(t).font(TextStyle::new(14.0, 700.0)).color(ink));
    let slot = |i: usize| {
        let base = row().min_h(44.0).items_center().gap(9.0).pl(6.0).pr(10.0).py(5.0).radius(10.0);
        let words = |t: &str, ink| k.mono(t, 13.0).color(ink).grow(1.0).min_w(0.0);
        if c.locked(i) {
            return base.label(format!("Slot {}, right: {}", i + 1, l.tiles[i])).fill(k.hit)
                .child(badge("✓".into(), k.white.alpha(0.2), k.white)).child(words(&l.tiles[i], k.white));
        }
        if done {
            return base.label(format!("Slot {}, missed: {}", i + 1, l.tiles[i])).fill(k.key).border(2.0, k.miss)
                .child(badge((i + 1).to_string(), k.line, k.ink)).child(words(&l.tiles[i], k.ink));
        }
        let tile = c.slots[i].map(|x| l.tiles[x as usize].as_str());
        let e = press(base, Act::Slot(i)).key(format!("slot-{i}")).label(format!("Slot {}, {}", i + 1, tile.unwrap_or("empty")));
        let e = if tile.is_some() { e.fill(k.key) } else { e };
        let e = if c.next == Some(i) { e.border(2.5, k.disc) } else { e.border(1.5, k.line) };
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
            .children(marks.iter().enumerate().map(|(r, m)| squares(m, s.just && r == last, k).key(format!("try-{r}"))))
    };
    let below = if done {
        let title = match c.tries.len() {
            _ if !won => "Out of tries. Here’s how it goes".into(),
            1 => "First try".into(),
            n => format!("Solved in {n} tries"),
        };
        note(k).key("why").child(k.title(title, 20.0)).child(k.body("Why the traps fail:")).children(l.no.iter().enumerate().map(|(i, why)| {
            col().mt(4.0).child(k.mono(&l.tiles[5 + i], 13.0)).child(k.body(why))
        }))
    } else {
        // What the tries so far say about a tile: a trap, or slots it doesn't go in.
        let out = |x: u8| c.tries.iter().zip(&marks).any(|(t, m)| (0..5).any(|i| t[i] == x && m[i] == 0));
        let not = |x: u8| (0..5).filter(|i| c.tries.iter().zip(&marks).any(|(t, m)| t[*i] == x && m[*i] == 1)).map(|i| (i + 1).to_string()).collect::<Vec<_>>();
        let left = c.bank.iter().copied().filter(|x| !c.slots.contains(&Some(*x)) && !((*x as usize) < 5 && c.locked(*x as usize)));
        row().key("tiles").flex_wrap().gap(8.0).children(left.map(|x| {
            let words = &l.tiles[x as usize];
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
    let body = page(k).child(k.body(&l.task)).child(code).child(tries).child(below);
    let foot = if done { dock(k, "Next: what does it cost?", Act::Stage, true) } else {
        let left = TRIES - c.tries.len();
        let left = if left == 1 { "Last try".into() } else { format!("{left} tries left") };
        dock(k, format!("Check it. {left}"), Act::Check, c.ready())
    };
    screen(bar(k, "Build it", 1), body, Some(foot))
}

/// One answer to pick. `hint` says why a wrong one is wrong.
fn option(k: &Look, q: &Question, i: u8, picks: &[u8], hint: &str, code: bool, to: Act) -> El {
    let big = matches!(to, Act::Cost(_));
    // Two picks, or the right one, end the question.
    let done = picks.len() >= 2 || picks.contains(&q.answer);
    let (yes, no) = (done && i == q.answer, picks.contains(&i) && i != q.answer);
    let words = &q.options[i as usize];
    let ink = if yes { k.white } else if no { k.soft } else { k.ink };
    let line = if code {
        let trimmed = words.trim_start();
        let t = k.mono(trimmed, 13.0).ml((words.len() - trimmed.len()) as f32 * 7.8 * k.zoom);
        if no { t.strike(0, trimmed.len(), None) } else { t }
    } else if big { k.words(words, 20.0, 600.0, 1.35) } else { k.words(words, 17.0, if yes { 600.0 } else { 400.0 }, 1.35) };
    let after = if yes { "✓" } else if no { hint } else { "" };
    let spoken = if yes { "right" } else if no && hint == "×" { "not this one" } else { after };
    let e = press(row(), to).key(format!("option-{i}"))
        .label(if spoken.is_empty() { words.trim().to_owned() } else { format!("{}, {spoken}", words.trim()) })
        .disabled(done || no).items_center().gap(12.0)
        .child(line.color(ink).grow(1.0).min_w(0.0))
        .children((!after.is_empty()).then(|| k.words(after, 17.0, if yes { 700.0 } else { 400.0 }, 1.35).color(ink)));
    let e = if code { e.min_h(44.0).px(10.0).py(8.0).radius(9.0) } else { e.min_h(52.0).px(16.0).py(12.0).radius(14.0) };
    if yes { e.fill(k.hit) } else if code { if done || no { e } else { e.fill(k.key) } } else {
        let e = e.border(1.5, k.line);
        if no { e.fill(k.boxed) } else { e }
    }
}

fn cost(s: &Game, c: &Play, k: &Look) -> El {
    let l = c.lesson();
    let (q, done) = (&l.cost, c.cost_over());
    let mut body = page(k).child(finished(c, k)).child(k.h1(&q.ask)).child(col().gap(9.0).children((0..q.options.len() as u8).map(|i| {
        let hint = match (i < q.answer, l.system) {
            (true, false) => "Costs more than this",
            (false, false) => "Costs less than this",
            (true, true) => "More than this",
            (false, true) => "Less than this",
        };
        option(k, q, i, &c.cost, hint, false, Act::Cost(i))
    })));
    if !done {
        body = body.child(k.soft(if c.cost.is_empty() { "Two tries." } else { "One try left." }));
        return screen(bar(k, "Price it", 2), body, None);
    }
    let title = if c.cost_try() > 0 { "That’s it".into() } else { format!("It’s {}", q.options[q.answer as usize]) };
    let body = body.child(note(k).child(k.title(title, 20.0)).child(k.body(&q.why))).child(race(s, c, k));
    screen(bar(k, "Price it", 2), body, Some(dock(k, "Next: check your agent", Act::Stage, true)))
}

fn race(s: &Game, c: &Play, k: &Look) -> El {
    let r = &c.lesson().race;
    let last = r.sizes.len() - 1;
    let at = s.size.min(last);
    let n = r.sizes[at];
    let (slow, fast) = s.race(c.id, n);
    let most = slow.max(fast).max(1) as f32;
    let track = k.width - 32.0;
    let lane = |name: &str, work: u64, fill: Color| col().mt(8.0).gap(4.0)
        .child(row().justify_between().gap(12.0)
            .child(k.words(name, 17.0, 600.0, 1.5).grow(1.0).min_w(0.0))
            .child(k.words(format!("{} {}", commas(work), r.unit), 17.0, 600.0, 1.5)))
        .child(el().w(track).h(22.0).radius(6.0).fill(k.line).clip_rounded(6.0).a11y_hidden()
            .child(el().h(22.0).w((track * work as f32 / most).max(2.0)).fill(fill)));
    let size = format!("{} {}", commas(u64::from(n)), r.of);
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
    note(k).child(k.title("Run it both ways", 20.0)).child(k.body(size))
        .child(lane(&r.slow, slow, k.disc)).child(lane(&r.fast, fast, k.hit))
        .child(k.words("Drag to change the size", 17.0, 600.0, 1.5).mt(10.0)).child(slider)
}

fn steer(c: &Play, k: &Look) -> El {
    let l = c.lesson();
    let (q, done, code) = (&l.steer.question, c.steer_over(), l.steer.code.is_some());
    let says = col().fill(k.boxed).corners([4.0, 18.0, 18.0, 18.0]).px(16.0).py(14.0)
        .child(k.words("Your agent says", 15.0, 700.0, 1.5).color(k.soft)).child(k.body(&l.steer.say));
    let answers = if code {
        col().fill(k.boxed).radius(16.0).padding(8.0).gap(3.0)
            .children((0..q.options.len() as u8).map(|i| option(k, q, i, &c.steer, "×", true, Act::Steer(i))))
    } else {
        col().gap(9.0).children(c.opts.iter().map(|i| option(k, q, *i, &c.steer, "×", false, Act::Steer(*i))))
    };
    let body = page(k).child(says).child(k.h1(&q.ask)).child(answers);
    if !done {
        let left = k.soft(if c.steer.is_empty() { "Two tries." } else { "Not that one. One try left." });
        return screen(bar(k, "Check your agent", 3), body.child(left), None);
    }
    let title = if c.steer_try() > 0 { "Good catch" } else { "Here’s the one" };
    let body = body.child(note(k).child(k.title(title, 20.0)).child(k.body(&q.why))).child(tip(k, "Habit to keep", &l.steer.tip));
    screen(bar(k, "Check your agent", 3), body, Some(dock(k, "See your score", Act::Stage, true)))
}

// Result

fn result(s: &Game, c: &Play, k: &Look) -> El {
    let l = c.lesson();
    let run = s.streak();
    let after = if c.practice { ". Practice isn’t saved.".into() } else if run > 1 { format!(", and {} in a row", days(run)) } else { String::new() };
    let big = (k.vw * 0.27).clamp(88.0, 150.0);
    let total = k.sides(col()).fill(k.sun).pt(22.0).pb(30.0)
        .child(k.title(&l.title, (k.vw * 0.07).clamp(26.0, 36.0)).color(k.on_sun))
        .child(text(c.score().to_string()).font(TextStyle::new(big, 900.0).lh(big * 0.95)).color(k.on_sun))
        .child(k.body(format!("out of 100{after}")).color(k.on_sun));
    let part = |name: &str, marks: Vec<Vec<u8>>| row().gap(16.0)
        .child(k.words(name, 17.0, 600.0, 1.5).w(56.0 * k.zoom))
        .child(col().gap(4.0).children(marks.iter().map(|m| squares(m, false, k))));
    let card = col().gap(10.0)
        .child(part("Build", c.marks()))
        .child(part("Cost", vec![pick_marks(&c.cost, l.cost.answer)]))
        .child(part("Agent", vec![pick_marks(&c.steer, l.steer.question.answer)]));
    let bubble = row().child(col().key("bubble").shrink().max_w(k.width * 0.94).fill(k.boxed).corners([20.0, 20.0, 20.0, 5.0]).px(16.0).py(14.0)
        .child(k.words(s.share_text().unwrap_or_default(), 16.0, 500.0, 1.4)));
    let body = page(k).child(card).child(tip(k, "Take this to your agent", &l.steer.tip))
        .child(col().gap(10.0).child(k.title("Send it to a friend", 20.0)).child(bubble))
        .child(col().gap(10.0)
            .child(k.button("Share your result", Act::Share, k.ink, k.bg).key("share"))
            .children(s.shared.map(|t| k.soft(t).align(Align::Center)))
            .child(k.outline("Done", Act::Home, k.ink).key("done")))
        .pb(24.0 + k.safe[2]);
    screen(bar(k, if c.practice { "Practice result" } else { "Today’s result" }, 0), col().child(total).child(body), None)
}
