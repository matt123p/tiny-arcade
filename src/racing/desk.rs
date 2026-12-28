//! The tabletop is painted once per race. The same sampled spline drives the physics.
use super::hazards::Kind;
use super::{
    TRACKS,
    race::{GAP_END, GAP_START, PAD_RADIUS, Power, RACERS, Track, WIDTH},
};
use crate::render::Scene;
use crate::{
    canvas::*,
    launcher::{INK, PAPER, checker},
};
use glam::vec2;
use tiny_skia::Pixmap;

// Reserve two strips for full-resolution markings shared by all cameras.
pub const BOARD_HEIGHT: f32 = 568.;
mod jumps;
mod spills;
const SPRITE_Y: f32 = 760.;
fn icon_x(kind: Kind) -> f32 {
    match kind {
        Kind::Hole => 176.,
        Kind::Bumper => 292.,
        Kind::Boost => 408.,
        Kind::Area(_) => unreachable!(),
    }
}

pub fn markings(scene: &mut Scene, track: &Track) {
    super::scenery::props::draw(scene, track.location, SPRITE_Y);
    for item in &track.hazards {
        if let Kind::Area(area) = item.kind {
            spills::draw(scene, track.location, area, item.pos, item.dir);
            continue;
        }
        scene.circuit_sprite(
            item.pos,
            item.dir,
            vec2(icon_x(item.kind), SPRITE_Y),
            vec2(108., 72.),
        );
    }
    // Two short approach arrows and a matching pool of colour show
    // which lane to commit to before each power gate.
    for pad in &track.pads {
        for step in [42., 63.] {
            let (p, dir) = track.sample(pad.s - step);
            scene.circuit_sprite_tinted(
                p + dir.perp() * pad.lane,
                dir * 0.75,
                vec2(720., SPRITE_Y),
                vec2(38., 32.),
                |_| crate::model::color(pad.power.color(), 0.85),
            );
        }
        scene.circuit_sprite(
            pad.center,
            if pad.power == Power::Turbo {
                pad.dir
            } else {
                glam::Vec2::X
            },
            vec2(496. + pad.power as u8 as f32 * 52., SPRITE_Y),
            vec2(48., 48.),
        );
    }
    let count = (track.length / 44.) as usize;
    for i in 0..count {
        let s = i as f32 * track.length / count as f32;
        let (p, dir) = track.sample(s);
        let (end, exit) = track.sample(s + 22.);
        let turn = track.sample(s - 40.).1.angle_to(track.sample(s + 62.).1);
        if turn.abs() < 0.105 {
            // Leave the grid, jumps and gate approaches clear of markings.
            if s < 65.
                || s > track.length - 185.
                || track.pads.iter().any(|pad| (pad.s - s).abs() < 95.)
                || track.hazards.iter().any(|h| (h.s - s).abs() < 52.)
                || track.ramps.iter().any(|r| (r.s - s).abs() < 80.)
            {
                continue;
            }
            crate::model::streak(
                scene,
                p,
                end,
                2.2,
                -660.,
                crate::model::color(0xf6f3df, 0.44),
            );
            if i % 6 == 2 {
                scene.circuit_sprite(p, dir * 0.80, vec2(720., SPRITE_Y), vec2(38., 32.));
            }
            continue;
        }
        if track
            .ramps
            .iter()
            .any(|r| s < r.s + GAP_END && s + 22. > r.s + GAP_START)
        {
            continue;
        }
        let inside = turn.signum();
        let a = p + dir.perp() * inside * WIDTH;
        let b = end + exit.perp() * inside * WIDTH;
        crate::model::streak(scene, a, b, 12., -660., crate::model::color(0xfa4939, 1.));
        // Outer chevrons follow the road. Leave gaps next to spilled drinks.
        if i % 2 == 0
            && !track
                .hazards
                .iter()
                .any(|h| matches!(h.kind, Kind::Area(_)) && (h.s - s).abs() < 72.)
        {
            scene.circuit_sprite(
                p - dir.perp() * inside * (WIDTH + 13.),
                dir,
                vec2(55., SPRITE_Y),
                vec2(66., 32.),
            );
        }
    }
}

pub fn draw(track: &Track, course: usize, f: &Fonts) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    let base = c.t;
    c.t = base.pre_scale(1., BOARD_HEIGHT / 800.);
    let info = &TRACKS[course];
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        0.,
        800.,
        &[(0., info.palette[0]), (1., info.palette[1])],
    );
    super::scenery::draw(&mut c, info.location, f);
    let scale = track.location.scale().recip();
    let t = c.t.pre_scale(scale, scale);
    c.t = t;
    jumps::underlay(&mut c, track, f);
    let curve = path(
        &track.path.iter().map(|p| (p.x, p.y)).collect::<Vec<_>>(),
        true,
    );
    // The cars run directly on the cloth, wood, felt or sand. A wash
    // quiets the pattern under them without hiding the material.
    use super::tracks::Location::*;
    let (wash, opacity) = match info.location {
        Desktop => (0x663627, 103),
        Dining => (0x61313e, 135),
        Bedroom => (0x342561, 126),
        Snooker => (0x053631, 96),
        Vinyl => (0x301e4e, 113),
        Backseat => (0x142941, 106),
        Beach => (0xb06729, 122),
        Blackboard => (0x143433, 105),
        Candy => (0x9d3763, 118),
        Space => (0x53539b, 133),
    };
    c.stroke(&curve, WIDTH * 2., wash, opacity);
    // Lay two narrow strips of tape along the collision boundaries.
    for side in [-1., 1.] {
        let count = (track.length / 10.).ceil() as usize;
        let edge = (0..count)
            .map(|i| {
                let s = track.length * i as f32 / count as f32;
                let (p, _) = track.sample(s);
                let tangent = track.sample(s + 6.).0 - track.sample(s - 6.).0;
                (p + tangent.normalize().perp() * (side * WIDTH)).into()
            })
            .collect::<Vec<_>>();
        let tape = path(&edge, true);
        c.t = t.pre_translate(3., 4.);
        c.stroke(&tape, 20., 0x24192f, 79);
        c.t = t;
        c.stroke(&tape, 18., 0x252a3a, 255);
        c.stroke(&tape, 11., 0xfff3cb, 255);
    }
    // Worn-in rubber on the approach and along the inside of each bend.
    for side in [-1., 1.] {
        let points = (0..(track.length / 12.) as usize)
            .map(|i| {
                let s = i as f32 * 12.;
                let (p, dir) = track.sample(s);
                let turn = track.sample(s - 78.).1.angle_to(track.sample(s + 78.).1);
                let line = 32. * turn.clamp(-1., 1.);
                (p + dir.perp() * (side * 12. + line)).into()
            })
            .collect::<Vec<_>>();
        let line = path(&points, true);
        c.stroke(&line, 23., 0x0b1526, 18);
        c.stroke(&line, 10., 0x0b1526, 16);
    }
    for pad in &track.pads {
        c.t = t
            .pre_translate(pad.center.x, pad.center.y)
            .pre_rotate(pad.dir.to_angle().to_degrees());
        let lane = rounded(-82., -22., 107., 44., 21.);
        c.fill(&lane, INK, 178);
        c.stroke(&lane, 2., pad.power.color(), 166);
    }
    for &ramp in &track.ramps {
        c.t = t;
        jumps::crossing(&mut c, track, ramp, f);
        let (v, dir) = track.sample(ramp.s);
        c.t = t
            .pre_translate(v.x, v.y)
            .pre_rotate(dir.to_angle().to_degrees());
        jumps::takeoff(&mut c, ramp.over);
    }
    c.t = t;
    let start = track.path[0];
    c.fill(
        &rounded(start.x - 10., start.y - 70., 20., 140., 0.),
        INK,
        255,
    );
    checker(&mut c, start.x - 10., start.y - 70., 2, 14, 10., PAPER);
    for i in 0..RACERS {
        let (p, d) = track.sample(-34. - (i / 2) as f32 * 62.);
        let p = p + d.perp() * if i % 2 == 0 { -23. } else { 23. };
        c.t = t
            .pre_translate(p.x, p.y)
            .pre_rotate(d.to_angle().to_degrees());
        c.line(
            &[(-12., -18.), (20., -18.), (20., 18.), (-12., 18.)],
            2.,
            PAPER,
            127,
        );
    }
    let offset = (BOARD_HEIGHT * 2.) as usize * c.img.width() as usize * 4;
    c.img.data_mut()[offset..].fill(0);
    for kind in [Kind::Hole, Kind::Bumper, Kind::Boost] {
        c.t = base.pre_translate(icon_x(kind), SPRITE_Y);
        hazard(&mut c, track.location, kind);
    }
    c.t = base;
    spills::paint(&mut c, track.location);
    for power in Power::ALL {
        badge(&mut c, 496. + power as u8 as f32 * 52., SPRITE_Y, power, 0.);
    }
    super::scenery::props::paint(&mut c, f, track.location, SPRITE_Y);
    c.t = base.pre_translate(55., SPRITE_Y);
    let sign = rounded(-30., -11., 60., 22., 4.);
    c.fill(&sign, 0x161e32, 255);
    c.stroke(&sign, 2., 0xffdc6e, 255);
    for x in [-22., -5., 12.] {
        c.poly(
            &[
                (x, -8.),
                (x + 6., -8.),
                (x + 13., 0.),
                (x + 6., 8.),
                (x, 8.),
                (x + 7., 0.),
            ],
            0xffdc6e,
        );
    }
    c.t = base.pre_translate(720., SPRITE_Y);
    c.line(&[(-6., -9.), (4., 0.), (-6., 9.)], 4.5, PAPER, 240);
    c.img
}

pub fn badge(c: &mut Canvas, x: f32, y: f32, power: Power, angle: f32) {
    let t = c.t;
    c.t = t.pre_translate(x, y);
    c.dot(0., 1., PAD_RADIUS + 3., INK, 224);
    c.dot(0., 0., PAD_RADIUS, power.color(), 255);
    match power {
        Power::Turbo => {
            c.t = c.t.pre_rotate(angle);
            for x in [-7., 1.] {
                c.line(&[(x, -7.), (x + 6., 0.), (x, 7.)], 3., INK, 255);
            }
        }
        Power::Shield => {
            c.poly(
                &[
                    (-9., -6.),
                    (0., -10.),
                    (9., -6.),
                    (7., 4.),
                    (0., 10.),
                    (-7., 4.),
                ],
                INK,
            );
            c.line(&[(0., -5.), (0., 4.)], 2., power.color(), 255);
        }
        Power::Ram => {
            c.poly(
                &[
                    (-9., -8.),
                    (9., -8.),
                    (9., 0.),
                    (2., 0.),
                    (2., 10.),
                    (-2., 10.),
                    (-2., 0.),
                    (-9., 0.),
                ],
                INK,
            );
        }
        Power::Grip => {
            for y in [-7., 0., 7.] {
                c.line(&[(-7., y - 1.), (0., y + 2.), (7., y - 1.)], 3., INK, 255);
            }
        }
    }
    c.t = t;
}

fn hazard(c: &mut Canvas, location: super::tracks::Location, kind: super::hazards::Kind) {
    use super::{hazards::Kind::*, tracks::Location::*};
    match kind {
        Area(_) => unreachable!(),
        Hole => {
            c.dot(0., 0., 26., INK, 255);
            for j in 0..10 {
                let a = glam::Vec2::from_angle(j as f32 * std::f32::consts::TAU / 10.);
                let b = a.rotate(glam::Vec2::from_angle(0.31));
                c.line(
                    &[(a.x * 23., a.y * 23.), (b.x * 23., b.y * 23.)],
                    4.,
                    0xffb731,
                    255,
                );
            }
            c.dot(0., 0., 20., 0x656379, 255);
            c.dot(1., 3., 17., 0x020519, 255);
        }
        Boost => {
            c.fill(&rounded(-30., -22., 60., 44., 7.), INK, 255);
            for x in [-23., -6., 11.] {
                c.line(&[(x, -14.), (x + 12., 0.), (x, 14.)], 7., 0x62ff9b, 255);
            }
        }
        Bumper => {
            c.dot(2., 4., 23., INK, 230);
            c.dot(0., 0., 22., 0xffd86b, 255);
            match location {
                Desktop => {
                    // Pushpin
                    c.dot(0., 0., 19., 0xbd252c, 255);
                    c.dot(-2., -3., 13., 0xff4e49, 255);
                    c.dot(-6., -8., 4., PAPER, 255);
                }
                Dining => {
                    c.dot(0., 0., 18., 0xfe86bb, 255);
                    c.dot(0., 0., 7., 0x7f3919, 255);
                    for (x, y) in [(-12., 3.), (-5., -12.), (11., -3.), (4., 12.)] {
                        c.line(&[(x - 2., y - 1.), (x + 2., y + 1.)], 3., PAPER, 255);
                    }
                }
                Bedroom => {
                    c.fill(&rounded(-17., -17., 34., 34., 4.), 0xff323a, 255);
                    for x in [-8., 8.] {
                        for y in [-8., 8.] {
                            c.dot(x, y, 6., 0x9f1c2a, 255);
                            c.dot(x, y - 2., 5., 0xff9879, 255);
                        }
                    }
                }
                Snooker => {
                    c.dot(0., 0., 19., 0xcc1835, 255);
                    c.dot(-3., -3., 14., 0xff3451, 255);
                    c.dot(-8., -8., 5., PAPER, 255);
                }
                Vinyl | Backseat => {
                    c.dot(0., 0., 19., 0x151d32, 255);
                    if location == Vinyl {
                        c.dot(0., 0., 10., 0xff489c, 255);
                        c.dot(0., 0., 3., PAPER, 255);
                    } else {
                        c.dot(0., 0., 13., 0x9aa5c4, 255);
                        for j in 0..5 {
                            let v = glam::Vec2::from_angle(j as f32 * 1.257) * 8.;
                            c.dot(v.x, v.y, 3., INK, 255);
                        }
                    }
                }
                Beach | Candy => {
                    c.dot(0., 0., 19., PAPER, 255);
                    for j in 0..6 {
                        let a = glam::Vec2::from_angle(j as f32 * 1.047) * 18.;
                        let b = a.rotate(glam::Vec2::from_angle(0.59));
                        c.poly(
                            &[(0., 0.), (a.x, a.y), (b.x, b.y)],
                            if location == Candy {
                                0xef3154
                            } else {
                                [0xff624e, 0x3696f7, 0xffb724][j % 3]
                            },
                        );
                    }
                    c.dot(0., 0., 5., PAPER, 255);
                }
                Blackboard => {
                    c.dot(0., 0., 19., 0x124436, 255);
                    for sign in [-1., 1.] {
                        c.line(&[(-10., sign * 10.), (10., -sign * 10.)], 5., PAPER, 255);
                    }
                }
                Space => {
                    c.dot(0., 0., 19., 0x874ac2, 255);
                    c.dot(-3., -4., 14., 0xbe82ff, 255);
                    c.line(&[(-24., 10.), (-4., 6.), (24., -9.)], 5., 0xffc77b, 255);
                }
            }
        }
    }
}
