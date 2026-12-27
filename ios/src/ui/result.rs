//! The score, the text to share, and the answers.

use super::rounds::{State, finished, option, react};
use super::*;
use crate::dates::{self, no};
use crate::game::Play;
use crate::puzzle::{Kind, Puzzle, Reply};
use rune::{LoopSpec, Span};

pub fn result(s: &Game, c: &Play, k: &Look) -> El {
    let (p, day, total, run) = (&c.p, c.m.day, c.score(), s.streak());
    let today = !c.practice && day == s.today();
    let title = if c.practice { "Practice result".into() } else if day < dates::FIRST { "Before puzzle 1".into() } else { format!("{APP_NAME} #{}", no(day)) };
    let after = if c.practice { ". Practice doesn’t change your streak.".into() } else if today && run > 1 { format!(", and {} in a row", days(run)) } else { String::new() };
    let big = (k.vw * 0.27).clamp(88.0, 150.0);
    let head = k.sides(col()).fill(k.sun).clip_rounded(0.0).pb(26.0).items_center()
        .children(s.motion.glow.then(|| rays(k)))
        .child(sun(k, lit(total), (k.vw * 0.56).min(230.0), k.turn != 0).mt(18.0).key("sun"))
        .child(text(s.motion.count(total).to_string()).font(TextStyle::new(big, 900.0).lh(big * 0.95)).color(k.on_sun).label(format!("{total} out of 100")).key("score"))
        .child(k.title(c.verdict(), (k.vw * 0.07).clamp(26.0, 36.0)).color(k.on_sun).align(Align::Center).key("verdict"))
        .child(k.body(format!("{}{after}", p.title)).color(k.on_sun).align(Align::Center).mt(6.0).key("played"));
    let share = col().fill(k.boxed).corners([22.0, 22.0, 22.0, 6.0]).padding(18.0).gap(16.0)
        .child(k.words(s.share_text().unwrap_or_default(), 18.0, 400.0, 1.45).wrap_anywhere().key("bubble"))
        .child(row().gap(10.0)
            .child(k.button("Share", Act::Share(false), k.ink, k.bg).key("share").grow(1.0).flex_basis(0.0))
            .child(k.outline(if s.copied == Some(false) { "Copied. Go paste it" } else { "Copy" }, Act::Copy(false), k.ink).key("copy").grow(1.0).flex_basis(0.0)))
        .children(s.shared.filter(|x| !x.0).map(|x| k.soft(x.1).align(Align::Center)));
    let went = note(k).gap(8.0).child(k.title("How it went", 20.0)).children(c.went().into_iter().map(|(name, ok, words)| {
        let (sign, fill, ink) = if ok { ("✓", k.hit, k.white) } else { ("×", k.disc, k.on_sun) };
        row().items_center().gap(10.0).role("image").label(format!("{name}: {words}"))
            .child(el().size(24.0, 24.0).radius(7.0).center().fill(fill).child(text(sign).font(TextStyle::new(15.0, 800.0)).color(ink)))
            .child(k.bold(name).max_w(k.width * 0.45))
            .child(k.words(words, 17.0, if ok { 400.0 } else { 700.0 }, 1.5).align(Align::End).grow(1.0).min_w(0.0))
    }));
    let card = s.deck().into_iter().find(|x| !c.practice && x.p.topic == p.topic)
        .map(|x| {
            let lines = s.filled(&p.topic);
            let next = if lines == 5 { "" } else if total >= 90 { " Today added one." } else { " Score 90 or more to fill the next." };
            front(k, &p.topic, &format!("{}{next}", fullness(lines)), lines, x.day).key("card")
        });
    let details = col().fill(k.boxed).radius(16.0).padding(8.0)
        .child(opener(k, "See the answers", s.answers, Act::Answers, k.ink).key("answers").px(8.0)).children(s.answers.then(|| answers(c, k).px(8.0).pb(8.0)));
    let left = dates::minutes_left();
    let body = page(k).child(takeaway(p, k)).child(share).child(went).children(today.then(|| recall(s, k)).flatten()).child(to_agent(s, k, &p.tip)).children(card).child(details)
        .children(today.then(|| settings::offer(s, k)).flatten())
        .children(today.then(|| {
            let start = format!("Puzzle {} arrives in {} h {} min", no(day) + 1, left / 60, left % 60);
            match s.puzzle(day + 1) {
                Some(p) => {
                    let from = start.len() + 2;
                    k.soft(format!("{start}: {}. {}", p.title, p.hook)).spans(vec![Span::new(from, from + p.title.len()).weight(700.0)])
                }
                None => k.soft(format!("{start}.")),
            }.key("tomorrow")
        }))
        .child(k.outline("Done", Act::Done, k.ink).key("done"))
        .pb(24.0 + k.safe[2]);
    screen(bar(k, &title, None), col().child(head).child(body), None)
}

/// The principle to keep, before anything about the score. Lessons from the library have none, so they show their idea.
fn takeaway(p: &Puzzle, k: &Look) -> El {
    let top = col().gap(10.0).key("takeaway").child(k.words("What to take away", 17.0, 700.0, 1.4).color(k.soft).role("heading"));
    let words = match &p.takeaway {
        Some(t) => {
            let lead = "Where you’ll meet it:";
            top.child(k.words(&t.say, 26.0, 800.0, 1.2)).child(k.body(&t.why))
                .child(k.body(format!("{lead} {}", t.place)).spans(vec![Span::new(0, lead.len()).weight(700.0)]))
        }
        None => top.child(k.body(&p.idea[0])).child(cue(k, p)),
    };
    words.children(p.more.as_ref().map(|m| deeper(k, m))).child(k.link("See the lesson again", Act::Review, k.ink).key("review").self_start())
}

/// One quick question about an older puzzle.
fn recall(s: &Game, k: &Look) -> Option<El> {
    let (today, day) = (s.today(), s.due()?);
    let q = s.puzzle(day)?.recall.as_ref()?;
    let pick = s.asked.filter(|a| a.on == today).map(|a| a.pick);
    let ago = today.saturating_sub(day);
    let head = col().gap(2.0).child(k.soft(format!("Still got it? From {}", if ago == 1 { "yesterday".into() } else { format!("{} ago", days(ago)) }))).child(k.title(&q.ask, 20.0));
    let choices = col().gap(8.0).children((0..).zip(&q.options).map(|(i, words)| {
        let (state, after, spoken) = match pick {
            Some(_) if i == q.answer => (State::Yes, "✓", ", right"),
            Some(x) if i == x => (State::No, "×", ", not this one"),
            _ => (State::Open, "", ""),
        };
        let yes = state == State::Yes;
        let line = option(k, k.words(words, 17.0, if yes { 600.0 } else { 400.0 }, 1.35), format!("{words}{spoken}"), state, after, pick.is_some(), Act::Recall(i));
        react(s, if yes { line } else { line.fill(k.key) }, i).key(format!("recall-{i}"))
    }));
    let end = match pick {
        None => k.soft("One try. It doesn’t change today’s score."),
        Some(x) => {
            let right = x == q.answer;
            let start = if right { "Still got it." } else { "It slipped." };
            let wait = days(crate::engine::gap(s.recall.get(&day).map_or(0, |r| r.right)));
            k.body(format!("{start} {} You’ll see it again in {wait}.", q.why)).spans(vec![Span::new(0, start.len()).weight(700.0)])
        }
    };
    Some(note(k).gap(12.0).key("recall").child(head).child(choices).child(end))
}

/// Slow rays of light behind a high score.
fn rays(k: &Look) -> El {
    const R: f32 = 520.0;
    let (light, none) = (k.white.alpha(0.35), k.white.alpha(0.0));
    let (mut points, mut colors) = (vec![], vec![]);
    for i in 0..18 {
        let at = |deg: f32, r: f32| { let a = (i as f32 * 20.0 + deg).to_radians(); [R + a.sin() * r, R - a.cos() * r] };
        let (a, b, c, d) = (at(0.0, 90.0), at(7.0, 90.0), at(7.0, R), at(0.0, R));
        points.extend([a, b, c, a, c, d]);
        colors.extend([light, light, none, light, none, none]);
    }
    el().absolute(k.vw / 2.0 - R, 148.0 - R).size(2.0 * R, 2.0 * R).a11y_hidden().key("rays")
        .child(el().size(2.0 * R, 2.0 * R).shape(Shape::new().triangles(points, colors)).looping(LoopSpec::rotation(40.0)))
}

fn answers(c: &Play, k: &Look) -> El {
    let p = &c.p;
    let sub = |t: &str| k.words(t, 17.0, 700.0, 1.4).role("heading").mt(10.0);
    let lead = |bold: &str, words: &str| k.body(format!("{bold} {words}")).spans(vec![Span::new(0, bold.len()).weight(700.0)]);
    let shown = |lines: &[String], hot| code(k, lines, hot).fill(k.key);
    let cost = |e: El| e.child(sub(&p.cost.ask)).child(lead(&format!("{}.", p.cost.options[usize::from(p.cost.answer)]), &p.cost.why));
    let reply = |e: El, r: &Reply, name: &str| e.child(sub("What to tell your agent"))
        .child(k.body(r.parts.iter().map(|x| x.options[usize::from(x.answer)].as_str()).collect::<Vec<_>>().join(" ")))
        .child(sub(name)).child(shown(&r.code, None))
        .child(lead(if r.ok { "Merge it." } else { "Don’t merge it yet." }, &r.verdict));
    let top = col().gap(8.0);
    match &p.kind {
        Kind::Build(b) => {
            let right = b.steer.options[usize::from(b.steer.answer)].trim();
            cost(top.child(shown(&finished(b), None))).child(sub(&b.steer.ask))
                .child(if b.lines { k.mono(right, 13.0) } else { k.body(right) }).child(k.body(&b.steer.why))
        }
        Kind::Review(pr, r) => reply(cost(top.child(shown(&pr.code, Some(pr.answer.into()))).child(k.body(&pr.why))), r, "The second version"),
        Kind::Case(_, h, r) => reply(cost(top.child(k.body(&h.why))), r, "What your agent wrote"),
    }
}
