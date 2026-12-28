use super::pinball::{ANIMAL_POINTS, HIT_POINTS, LAMP_POINTS, PAD_POINTS, SPRING_POINTS};
use super::{Action, Device, Rally, Stage, TRACKS, desk, finish, race::*};
use crate::{
    canvas::*,
    launcher::*,
    pause::{self, Menu, QUIT, RESUME, WIDTH},
};
use Action::*;
use glam::Vec2;
use tiny_skia::Pixmap;

struct Button(Action, f32, f32, f32, String);

fn podium_visible(r: &Rally) -> bool {
    r.stage == Stage::Results || r.stage == Stage::Finish && r.time >= finish::PODIUM
}

fn button_height(r: &Rally, action: Action) -> f32 {
    if podium_visible(r) && matches!(action, Garage | NextRace) {
        58.
    } else if matches!(action, Back(_) | Ready(_)) && r.players > 1 {
        34.
    } else if matches!(action, Vehicle(..)) {
        36.
    } else {
        46.
    }
}

fn buttons(r: &Rally) -> Vec<Button> {
    let mut out = Vec::new();
    let mut add = |action, x, y, w, text: &str| out.push(Button(action, x, y, w, text.into()));
    let sound = if r.muted { "FX off" } else { "FX on" };
    match r.stage {
        Stage::Garage if r.browsing.is_some() => {
            add(Courses, 1060., 68., 136., "Back");
        }
        Stage::Garage => {
            let label = if r.touch_driver() {
                "All courses"
            } else if r.devices.pads[0].is_some() {
                "Courses · Select"
            } else {
                "Courses · C"
            };
            add(Courses, 178., 68., 178., label);
            add(Sound, 1060., 68., 136., sound);
            add(
                Rivals,
                969.,
                169.,
                218.,
                &format!(
                    "Rivals   ·   {:?}   ·   {}",
                    r.difficulty,
                    if r.devices.pads[0].is_some() {
                        "X"
                    } else {
                        "R"
                    }
                ),
            );
            if r.setups().len() > 1 {
                add(Devices, 161., 169., 194., "Switch devices");
            }
            for i in 0..r.capacity() {
                add(
                    Count(i + 1),
                    502. + 65. * i as f32,
                    169.,
                    54.,
                    &(i + 1).to_string(),
                );
            }
            add(Track(TRACKS.len() - 1), 120., 602., 52., "‹");
            add(Track(1), 414., 602., 52., "›");
            for (i, &ready) in r.ready[..r.players].iter().enumerate() {
                if !ready {
                    add(Vehicle(i, NAMES.len() - 1), car_x(i) - 65., 425., 37., "‹");
                    add(Vehicle(i, 1), car_x(i) + 65., 425., 37., "›");
                }
            }
            if r.players == 1 {
                add(Ready(0), 940., 602., 304., "Start race");
            } else {
                for i in 0..r.players {
                    if r.ready[i] {
                        add(Back(i), car_x(i), 491., 164., "Ready · Change");
                    } else {
                        let label = match r.seats[i] {
                            Device::Wasd => "W · Ready",
                            Device::Arrows => "↑ · Ready",
                            _ => "A · Ready",
                        };
                        add(Ready(i), car_x(i), 491., 164., label);
                    }
                }
            }
        }
        Stage::Driving => add(Pause, 1120., 39., 116., "Pause"),
        Stage::Pause => {
            if r.missing_pad().is_none() {
                add(Pause, RESUME.0, RESUME.1, WIDTH, "Resume");
                add(Start, 420., pause::EXTRA, 166., "Restart race");
            }
            add(Garage, 600., pause::EXTRA, 166., "Garage");
            add(Sound, 780., pause::EXTRA, 166., sound);
            add(Home, QUIT.0, QUIT.1, WIDTH, "Quit Game");
        }
        Stage::Finish if r.time < finish::PODIUM => add(Skip, 1120., 39., 116., "Skip"),
        Stage::Finish | Stage::Results => {
            add(Start, RESUME.0, RESUME.1, WIDTH, "Retry");
            add(Home, QUIT.0, QUIT.1, WIDTH, "Quit Game");
            add(Garage, RESUME.0, 739., WIDTH, "Garage");
            add(NextRace, QUIT.0, 739., WIDTH, "Next race");
        }
    }
    out
}
pub(super) fn pause_step(r: &Rally, direction: isize) -> Action {
    let items = buttons(r);
    let current = items.iter().position(|b| b.0 == r.pause_focus);
    let index = match current {
        Some(i) => (i as isize + direction).rem_euclid(items.len() as isize) as usize,
        None if direction < 0 => items.len() - 1,
        None => 0,
    };
    items[index].0
}

pub(super) fn at(r: &Rally, p: Vec2) -> Option<Action> {
    if HOME.hit(p) {
        return Some(Arcade);
    }
    if r.stage == Stage::Finish && r.time >= finish::PODIUM {
        return None;
    }
    if r.garage() {
        if r.browsing.is_some() {
            for i in 0..TRACKS.len() {
                let center = course_center(i);
                if hit(p, center.x, center.y, 216., 236.) {
                    return Some(Choose(i));
                }
            }
        } else if hit(p, 267., 596., 212., 126.) {
            return Some(Courses);
        }
    }
    buttons(r)
        .into_iter()
        .find(|b| hit(p, b.1, b.2, b.3, button_height(r, b.0)))
        .map(|b| b.0)
}

pub(super) fn car_x(i: usize) -> f32 {
    120. + 192. * i as f32
}

fn course_center(i: usize) -> Vec2 {
    Vec2::new(136. + (i % 5) as f32 * 232., 278. + (i / 5) as f32 * 257.)
}

fn route(c: &mut Canvas, course: &super::race::Track, center: Vec2, colour: u32) {
    let map = |p: Vec2| center + (p / course.location.scale() - Vec2::new(600., 410.)) * 0.178;
    let mini = path(
        &course
            .path
            .iter()
            .map(|p| map(*p).into())
            .collect::<Vec<_>>(),
        true,
    );
    c.stroke(&mini, 9., INK, 255);
    c.stroke(&mini, 4., colour, 255);
    let stripe = map(course.path[0]);
    c.line(
        &[(stripe.x, stripe.y - 6.), (stripe.x, stripe.y + 6.)],
        4.,
        GOLD,
        255,
    );
    for ramp in &course.ramps {
        let ramp = map(course.sample(ramp.s).0);
        c.dot(ramp.x, ramp.y, 4., 0xff8547, 255);
    }
}

fn courses(c: &mut Canvas, r: &Rally, f: &Fonts, focus: usize) {
    background(c);
    c.text(&f.serif, "Choose a course", 600., 68., 46., PAPER, -1.);
    c.text(
        &f.sans,
        "Three laps    ·    Gold marks the start    ·    Orange marks a jump ramp",
        600.,
        123.,
        16.,
        MUTED,
        0.,
    );
    let highlight = if let Some(Choose(i)) = r.hover {
        i
    } else {
        focus
    };
    for (i, info) in TRACKS.iter().enumerate() {
        let p = course_center(i);
        let selected = i == highlight;
        let frame = rounded(p.x - 108., p.y - 118., 216., 236., 18.);
        c.gradient(
            &frame,
            p.y - 118.,
            p.y + 118.,
            &[(0., 0x273e60), (1., 0x111e38)],
        );
        let accent = match info.location.road() {
            super::tracks::Road::Smooth => MINT,
            super::tracks::Road::Sticky => 0xff9ed3,
            super::tracks::Road::Loose => 0xffca86,
            super::tracks::Road::Damp => 0x84cbff,
        };
        if selected {
            c.fill(&frame, accent, 34);
        }
        c.stroke(
            &frame,
            if selected { 3. } else { 1.5 },
            if selected { GOLD } else { accent },
            if selected { 255 } else { 82 },
        );
        let course = super::race::Track::new(i);
        let lap = course.length / 247.;
        c.text(
            &f.sans,
            &format!("{:02}    ·    {}", i + 1, info.location.road().name()),
            p.x,
            p.y - 92.,
            14.,
            accent,
            1.1,
        );
        c.text(&f.sans, info.name, p.x, p.y - 63., 20., PAPER, 0.);
        route(c, &course, p + Vec2::Y * 14., accent);
        let stats = match course.ramps.len() {
            0 => format!("~{lap:.0} s per lap"),
            1 => format!("~{lap:.0} s   ·   1 ramp"),
            n => format!("~{lap:.0} s   ·   {n} ramps"),
        };
        c.text(&f.sans, &stats, p.x, p.y + 95., 15., PAPER, 0.);
    }
    c.text(&f.sans, TRACKS[highlight].tip, 600., 689., 22., GOLD, 0.);
    let hint = if r.touch_driver() {
        "Tap a circuit to select it"
    } else if r.devices.pads[0].is_some() {
        "D-pad to browse    ·    A to select    ·    B to go back"
    } else {
        "Arrow keys to browse    ·    Enter to select    ·    Esc to go back"
    };
    c.text(&f.sans, hint, 600., 741., 16., PAPER, 0.);
}

fn garage(c: &mut Canvas, r: &Rally, f: &Fonts) {
    background(c);
    for x in [316., 788.] {
        checker(c, x, 50., 8, 3, 12., GOLD);
    }
    c.text(&f.serif, "Pocket Rally", 600., 68., 48., PAPER, -1.2);
    c.text(&f.sans, "LOCAL PLAYERS", 367., 169., 15., MUTED, 1.6);
    if r.setups().len() > 1 {
        c.text(&f.sans, "Tab  /  Y", 161., 204., 12., MUTED, 0.7);
    }
    if r.devices.pads[0].is_some() {
        c.text(&f.sans, "↑ / ↓ on pad", 367., 196., 12., MUTED, 0.);
    }
    c.text(&f.sans, "6 cars · 3 laps", 774., 169., 17., GOLD, 0.);
    for (i, model) in r.grid_models().into_iter().enumerate() {
        let x = car_x(i);
        let color = PAINT[i];
        let frame = rounded(x - 90., 222., 180., 298., 21.);
        c.fill(&rounded(x - 90., 229., 180., 298., 21.), 0x071328, 143);
        c.gradient(&frame, 222., 383., &[(0., 0x354f70), (1., INK)]);
        c.fill(&frame, color, 24);
        c.stroke(&frame, 2., color, if i < r.players { 255 } else { 110 });
        c.fill(&rounded(x - 72., 240., 144., 33., 16.), color, 255);
        let player = if i < r.players {
            format!("PLAYER {}", i + 1)
        } else {
            format!("CPU {}", i + 1)
        };
        c.text(&f.sans, &player, x, 256., 15., INK, 1.2);
        c.text(&f.sans, CARS[model].tyres, x, 288., 14., PAPER, 0.);
        c.text(&f.sans, NAMES[model], x, 425., 18., PAPER, 0.);
        if i >= r.players {
            c.text(&f.sans, "Computer", x, 460., 15., MUTED, 0.);
            continue;
        }
        c.text(&f.sans, &r.label(i), x, 460., 13., MUTED, 0.);
        if r.players == 1 {
            let choose = match r.seats[i] {
                Device::Touch => "Tap ‹  › to choose",
                Device::Pad(_) => "← / →    ·    A ready",
                _ => "← / →    ·    Enter ready",
            };
            c.text(&f.sans, choose, x, 492., 14., color, 0.);
        }
    }
    let info = &TRACKS[r.course];
    let course = super::race::Track::new(r.course);
    route(
        c,
        &course,
        Vec2::new(267., 596.),
        if r.hover == Some(Courses) {
            PAPER
        } else {
            MINT
        },
    );
    let lap = course.length / 247.;
    c.text(
        &f.sans,
        &format!(
            "COURSE  {} / {}   ·   {}   ·   ~{lap:.0} s / lap",
            r.course + 1,
            TRACKS.len(),
            course.location.road().name()
        ),
        604.,
        554.,
        14.,
        MUTED,
        0.6,
    );
    c.text(&f.sans, info.name, 604., 588., 26., PAPER, 0.);
    c.text(&f.sans, info.tip, 604., 623., 17., MINT, 0.);
    let hint = match course.ramps.len() {
        0 => "MANUAL JUMPS".to_owned(),
        1 => "1 RAMP PER LAP".to_owned(),
        n => format!("{n} RAMPS PER LAP"),
    };
    c.text(&f.sans, &hint, 940., 554., 13., GOLD, 1.8);
    if r.players > 1 {
        let ready = r.ready.iter().filter(|&&b| b).count();
        c.text(
            &f.sans,
            &format!("{ready} / {} ready", r.players),
            940.,
            595.,
            25.,
            MINT,
            0.,
        );
        c.text(
            &f.sans,
            "Race starts when everyone is ready",
            940.,
            625.,
            15.,
            MUTED,
            0.,
        );
    }
    let (hint, controls) = if r.touch_driver() {
        (
            "Point to drive. Brake into a bend to drift. Release when the bar turns mint for a boost.",
            "Tap Jump to clear hazards",
        )
    } else {
        (
            "← → steer, ↑ gas, ↓ brake, Space or Enter jump. Brake into a bend and release on mint for a boost.",
            "Controller   ·   Left stick or D-pad to steer   ·   RT / RB gas   ·   LT / LB brake   ·   X or Y jump",
        )
    };
    c.text(&f.sans, hint, 600., 673., 16., PAPER, 0.);
    c.text(&f.sans, controls, 600., 702., 16., GOLD, 0.);
    for (i, power) in Power::ALL.into_iter().enumerate() {
        let x = 216. + i as f32 * 172.;
        desk::badge(c, x, 744., power, 0.);
        c.label(&f.sans, power.name(), x + 26., 744., 17., power.color());
    }
    c.text(
        &f.sans,
        "Choose one pad at each gate",
        936.,
        744.,
        16.,
        MUTED,
        0.,
    );
    crate::stage_ui::music_credit(c, f, r.music(), 600., 782.);
}

#[derive(PartialEq)]
pub(super) struct Hud {
    order: [usize; RACERS],
    laps: [usize; RACERS],
    final_lap: [bool; RACERS],
    seconds: i32,
    powers: [Option<Power>; RACERS],
    scores: [u32; RACERS],
    countdown: [u8; RACERS],
    wrong_way: [bool; RACERS],
    boosting: [bool; RACERS],
}
pub(super) fn hud(r: &Race) -> Hud {
    Hud {
        order: r.order(),
        final_lap: r.drivers.map(|d| d.show_final_lap(r.time)),
        laps: r.drivers.map(|d| {
            if d.finish.is_some() {
                0
            } else {
                d.lap(&r.track)
            }
        }),
        seconds: r.time.floor() as i32,
        powers: r.drivers.map(|d| d.power()),
        scores: r.drivers.map(|d| d.score),
        boosting: r.drivers.map(|d| d.boost > 0.),
        wrong_way: r.drivers.map(|d| {
            d.outside == 0.
                && d.finish.is_none()
                && d.velocity.dot(r.track.sample(d.progress).1) < -55.
        }),
        countdown: r.drivers.map(|d| {
            if d.outside > 0. {
                (5. - d.outside).ceil() as u8
            } else {
                0
            }
        }),
    }
}
pub(super) fn driver(i: usize, r: &Race) -> String {
    format!("{}{}", if i < r.players { "P" } else { "CPU " }, i + 1)
}
fn map_point(course: &super::race::Track, pos: Vec2) -> Vec2 {
    Vec2::new(1095., 143.) + (pos / course.location.scale() - Vec2::new(600., 415.)) * 0.15
}

// Reserve the top left for Home and share the remaining strip between six drivers.
fn rank_x(rank: usize) -> f32 {
    79. + 144. * rank as f32
}

// Draw moving HUD details as small meshes. The text and circuit outline
// stay on the cached overlay even while the pack is moving.
pub(super) fn instruments(scene: &mut crate::render::Scene, r: &Rally) {
    use super::models::pinball::disc;
    use crate::model::{color, streak};
    let race = &r.race;
    if r.players == 1 {
        for (i, d) in race.drivers.iter().enumerate().rev() {
            let p = map_point(&race.track, d.pos);
            let z = 1000. - i as f32 * 3.;
            let radius = if i == 0 { 5.5 } else { 4. };
            disc(
                scene,
                p.extend(z),
                radius + 1.5,
                if i == 0 { PAPER } else { INK },
                1.,
            );
            disc(scene, p.extend(z + 1.), radius, PAINT[i], 1.);
        }
    }
    for (rank, i) in race.order().into_iter().enumerate() {
        let d = &race.drivers[i];
        if d.finish.is_some() {
            continue;
        }
        if let Some(power) = d.power() {
            let start = Vec2::new(rank_x(rank) + 79., 69.);
            let end = start + Vec2::X * (52. * d.remaining / power.duration());
            streak(scene, start, end, 3., 950., color(power.color(), 1.));
        }
        if i < r.players {
            let (center, size) = super::views::panel(r.players, i);
            let start = center - size * 0.5 + Vec2::new(60., 51.);
            streak(
                scene,
                start,
                start + Vec2::X * 56.,
                6.,
                950.,
                color(INK, 0.9),
            );
            let drift = start + Vec2::Y * 20.;
            let fill = d.drift.abs() / DRIFT_TIME;
            streak(
                scene,
                drift,
                drift + Vec2::X * 56.,
                6.,
                950.,
                color(INK, 0.9),
            );
            let (fraction, tint) = if d.boost > 0. {
                (d.boost.min(0.85) / 0.85, 0x6fffe0)
            } else if fill >= 1. {
                (1., MINT)
            } else {
                (fill, GOLD)
            };
            streak(
                scene,
                drift,
                drift + Vec2::X * (56. * fraction),
                4.,
                951.,
                color(tint, 1.),
            );
            let ready = (1. - d.jump_delay / JUMP_DELAY).clamp(0., 1.);
            let bar = if d.height > 0. || d.outside > 0. || d.crash.is_some() {
                MUTED
            } else if ready < 1. {
                GOLD
            } else {
                MINT
            };
            streak(
                scene,
                start,
                start + Vec2::X * (56. * ready),
                4.,
                951.,
                color(bar, 1.),
            );
        }
    }
}

fn racing(c: &mut Canvas, r: &Rally, f: &Fonts) {
    let race = &r.race;
    let Hud {
        order,
        laps,
        final_lap,
        seconds,
        powers,
        scores,
        countdown,
        wrong_way,
        boosting,
    } = hud(race);
    c.fill(&rounded(0., 0., 1200., 79., 0.), INK, 255);
    for (rank, &i) in order.iter().enumerate() {
        let x = rank_x(rank);
        c.text(&f.sans, &(rank + 1).to_string(), x, 39., 19., MUTED, 0.);
        c.fill(&rounded(x + 11., 10., 60., 30., 10.), PAINT[i], 255);
        c.text(&f.sans, &driver(i, race), x + 41., 25., 16., INK, 0.);
        c.text(
            &f.sans,
            &format!("{} pts", scores[i]),
            x + 41.,
            58.,
            16.,
            GOLD,
            0.,
        );
        let label = if laps[i] == 0 {
            "Done".into()
        } else {
            format!("Lap {}/{}", laps[i], LAPS)
        };
        let active = powers[i].filter(|_| laps[i] > 0);
        c.text(
            &f.sans,
            &label,
            x + 105.,
            if active.is_some() { 27. } else { 39. },
            14.,
            PAPER,
            0.,
        );
        if let Some(power) = active {
            c.text(&f.sans, power.name(), x + 105., 52., 14., power.color(), 0.);
        }
    }
    // Keep the start signal in the timing strip, clear of every player's car.
    if r.driving() && seconds <= 0 {
        let label = if seconds < 0 {
            (-seconds).to_string()
        } else {
            "GO!".into()
        };
        let color = if seconds < 0 { GOLD } else { MINT };
        c.fill(&rounded(949., 10., 100., 58., 13.), color, 255);
        c.text(&f.sans, &label, 999., 39., 36., INK, 0.);
    } else {
        c.text(
            &f.sans,
            &timer(seconds.max(0) as u32),
            999.,
            39.,
            23.,
            GOLD,
            0.,
        );
    }
    c.fill(&rounded(0., 754., 1200., 46., 0.), INK, 255);
    c.label(&f.sans, TRACKS[r.course].name, 16., 777., 15., GOLD);
    for (i, &left) in countdown.iter().enumerate().take(r.players) {
        let x = 696. + (i as f32 - (r.players - 1) as f32 / 2.) * 241.;
        let hint = match r.seats[i] {
            Device::Wasd if r.setup == super::Setup::Keys(1) => "Jump   ·   Space / Enter",
            Device::Wasd => "Jump   ·   Space",
            Device::Arrows => "Jump   ·   Enter",
            Device::Pad(_) => "Jump   ·   X / Y",
            Device::Touch => "Tap Jump to leap",
            Device::Cpu => unreachable!(),
        };
        c.dot(x - 87., 777., 6., PAINT[i], 255);
        c.label(
            &f.sans,
            &format!("P{}    {hint}", i + 1),
            x - 73.,
            777.,
            14.,
            PAPER,
        );
        if r.stage != Stage::Driving {
            continue;
        }
        let (center, size) = super::views::panel(r.players, i);
        let corner = center - size * 0.5 + glam::vec2(11., 11.);
        let place = order.iter().position(|&id| id == i).unwrap() + 1;
        let tag = if laps[i] == 0 {
            format!("P{}   Finished", i + 1)
        } else {
            format!("P{}    {place} / 6", i + 1)
        };
        c.fill(&rounded(corner.x, corner.y, 114., 75., 10.), INK, 235);
        c.text(
            &f.sans,
            if boosting[i] { "BOOST" } else { "DRIFT" },
            corner.x + 26.,
            corner.y + 60.,
            11.,
            MUTED,
            0.4,
        );
        c.text(
            &f.sans,
            "JUMP",
            corner.x + 26.,
            corner.y + 40.,
            11.,
            MUTED,
            0.4,
        );
        c.fill(
            &rounded(corner.x + 6., corner.y + 6., 5., 19., 2.),
            PAINT[i],
            255,
        );
        c.text(
            &f.sans,
            &tag,
            corner.x + 62.,
            corner.y + 15.,
            15.,
            PAPER,
            0.,
        );
        if left > 0 || wrong_way[i] {
            let y = corner.y + 20.;
            c.fill(&rounded(center.x - 112., y - 19., 224., 38., 12.), INK, 248);
            c.text(
                &f.sans,
                &if left > 0 {
                    format!("Return to track!   {left}s")
                } else {
                    "Wrong way".to_string()
                },
                center.x,
                y,
                18.,
                GOLD,
                0.,
            );
        } else if final_lap[i] && laps[i] == LAPS {
            let x = center.x;
            let y = corner.y + 26.;
            let banner = rounded(x - 121., y - 23., 242., 46., 12.);
            c.fill(&banner, INK, 250);
            c.stroke(&banner, 2.5, GOLD, 255);
            for dx in [-108., 76.] {
                checker(c, x + dx, y - 12., 4, 3, 8., PAPER);
            }
            c.text(&f.sans, "FINAL LAP", x, y, 23., GOLD, 1.2);
        }
    }
    if r.players == 1 && r.driving() {
        let course = &race.track;
        let outline = path(
            &course
                .path
                .iter()
                .map(|p| map_point(course, *p).into())
                .collect::<Vec<_>>(),
            true,
        );
        let panel = rounded(1004., 91., 182., 104., 18.);
        c.fill(&panel, INK, 227);
        c.stroke(&panel, 1.5, PAPER, 92);
        c.stroke(&outline, 7., 0x637592, 255);
        c.stroke(&outline, 2., PAPER, 255);
        let start = map_point(course, course.path[0]);
        c.line(
            &[(start.x, start.y - 6.), (start.x, start.y + 6.)],
            3.,
            GOLD,
            255,
        );
    }
    if r.players == 3 && r.stage == Stage::Driving {
        let (center, size) = super::views::panel(3, 3);
        let y = center.y - size.y * 0.5 + 21.;
        c.fill(&rounded(center.x - 65., y - 14., 130., 28., 9.), INK, 236);
        c.text(&f.sans, "OVERVIEW", center.x, y, 13., MINT, 1.);
    }
    match r.stage {
        Stage::Finish => finish::banner(c, r, f),
        Stage::Pause => {
            let course = TRACKS[r.course].name;
            let summary = format!("{course}     ·     {}", timer(seconds.max(0) as u32));
            Menu::Paused.draw(c, f, "Pocket Rally", &summary);
            pause::table(
                c,
                f,
                "STANDINGS",
                [
                    (363., "RANK"),
                    (455., "DRIVER"),
                    (587., "TOY"),
                    (721., "LAP"),
                    (823., "POINTS"),
                ],
                order.into_iter().enumerate().map(|(rank, i)| {
                    [
                        format!("{:02}", rank + 1),
                        driver(i, race),
                        NAMES[race.drivers[i].model].into(),
                        if laps[i] == 0 {
                            "Done".into()
                        } else {
                            format!("{} / {LAPS}", laps[i])
                        },
                        scores[i].to_string(),
                    ]
                }),
                None,
                false,
            );
            if let Some(id) = r.missing_pad() {
                c.text(
                    &f.sans,
                    &format!("Reconnect controller {} to resume", id + 1),
                    600.,
                    520.,
                    19.,
                    GOLD,
                    0.,
                );
                c.text(
                    &f.sans,
                    "Or choose Garage to change devices",
                    600.,
                    545.,
                    16.,
                    PAPER,
                    0.,
                );
            } else {
                c.text(&f.sans, &format!("Lights +{LAMP_POINTS}  ·  Hits +{HIT_POINTS}  ·  Pads +{PAD_POINTS}  ·  Bumpers +{SPRING_POINTS}  ·  Animals +{ANIMAL_POINTS}"),
                     600., 530., 15., GOLD, 0.);
            }
        }
        _ => {}
    }
}

pub(super) fn draw(r: &Rally, f: &Fonts) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    if let Some(focus) = r.browsing {
        courses(&mut c, r, f, focus);
    } else if r.stage == Stage::Garage {
        garage(&mut c, r, f)
    } else if podium_visible(r) {
        finish::podium(&mut c, r, f);
    } else {
        racing(&mut c, r, f)
    }
    HOME.draw(&mut c, r.hover == Some(Arcade));
    for Button(action, x, y, w, text) in buttons(r) {
        let hot = r.hover == Some(action);
        let focused = r.paused() && r.pause_focus == action;
        if r.paused() && matches!(action, Pause | Home)
            || podium_visible(r) && matches!(action, Start | Home)
        {
            pause::action(&mut c, f, (x, y), &text, action == Home, hot);
            if focused {
                c.line(
                    &[(x - 48., y + 18.), (x + 48., y + 18.)],
                    3.,
                    if action == Home && !hot { GOLD } else { INK },
                    255,
                );
            }
            continue;
        }
        let selected = action == Count(r.players) || matches!(action, Back(_));
        let main = matches!(action, Ready(_) | NextRace) || focused;
        let h = button_height(r, action);
        let shape = rounded(x - w / 2., y - h / 2., w, h, 13.);
        c.fill(
            &shape,
            if main {
                GOLD
            } else if selected {
                MINT
            } else if hot {
                0x38577e
            } else {
                0x182944
            },
            255,
        );
        c.stroke(
            &shape,
            1.5,
            if hot { PAPER } else { 0x98b7d6 },
            if hot { 255 } else { 108 },
        );
        c.text(
            &f.sans,
            &text,
            x,
            if podium_visible(r) { y - 11. } else { y },
            if matches!(action, Vehicle(..) | Track(_)) {
                30.
            } else if matches!(action, Back(_) | Ready(_)) && r.players > 1 {
                15.
            } else if main {
                21.
            } else {
                17.
            },
            if main || selected { INK } else { PAPER },
            0.,
        );
        if podium_visible(r) {
            let hint = match action {
                Garage => "Esc".to_owned(),
                NextRace => TRACKS[r.next_course()].name.to_owned(),
                _ => unreachable!(),
            };
            c.text(
                &f.sans,
                &hint,
                x,
                y + 15.,
                15.,
                if main { INK } else { MUTED },
                0.3,
            );
        }
    }
    c.img
}
