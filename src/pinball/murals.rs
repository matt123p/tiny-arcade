//! Animated illustrations in playfield coordinates. The left panel doubles
//! as the texture source for the deck and the upright VR cabinet.
use super::*;
use crate::canvas::path;
use chrono::{Local, Timelike, Utc};
#[path = "effects.rs"]
mod effects;
use effects::*;

const PANEL: Vec2 = vec2(184., 409.);
const SOURCE: Vec2 = vec2(200., 192.);
pub(in crate::pinball) fn upload(gpu: &Gpu, g: &Game) {
    let img = frame(g);
    let corner = PANEL * 2. - SOURCE;
    gpu.upload_at(&gpu.circuit, &img, corner.x as u32, corner.y as u32);
}

pub(in crate::pinball) fn display(s: &mut Scene) {
    s.circuit_decal(PANEL, vec2(312., 200.), PANEL, SOURCE, 1.);
    // Leave the lower slings and return-lane markings on the printed apron.
    s.circuit_decal(
        vec2(580., 289.),
        vec2(400., 368.),
        PANEL - vec2(0., 4.),
        vec2(200., 184.),
        0.60,
    );
}

pub(super) fn clockwork(c: &mut Canvas, f: &Fonts, table: &game::Table) {
    background(c, table);
    gears(c);
    dial(c, f);
    c.fill(&rounded(0., 82., 402., 543., 0.), table.ink, 94);
}

pub(super) fn background(c: &mut Canvas, table: &game::Table) {
    use Special::*;
    let base = table.ink;
    let sky = match table.special {
        Multiball => 0xed5270,
        UpperFlipper => 0x1590a4,
        Vault => 0xe07945,
        Flower => 0x509d80,
        Ice => 0x7768c4,
        Portals => 0x6135b3,
        Gravity => 0xa64b97,
        Magnet => 0x405db1,
        Drift => 0xe18162,
        SlowMotion => 0xb25b39,
    };
    let deck = rounded(0., 82., 402., 543., 0.);
    c.gradient(
        &deck,
        82.,
        625.,
        &[(0., base), (0.38, sky), (0.78, base), (1., base)],
    );
}

fn frame(g: &Game) -> Pixmap {
    use Special::*;
    let mut canvas = Canvas::new(400, 384, 1);
    canvas.t = canvas.t.pre_translate(0., -88.);
    let c = &mut canvas;
    background(c, &TABLES[g.id]);
    match g.special() {
        Multiball => speedway(c, g),
        UpperFlipper => reef(c, g),
        Vault => canyon(c, g),
        Flower => grove(c, g),
        Ice => summit(c, g),
        Portals => space(c, g),
        Gravity => castle(c, g),
        Magnet => storm(c, g),
        Drift => dunes(c, g),
        SlowMotion => unreachable!("Clockwork uses separate moving hands"),
    }
    canvas.img
}

fn bonus(g: &Game) -> bool {
    g.phase == Phase::Live && (g.bonus > 0. || g.jackpot > 0. || g.switches.collected > 0.)
}
fn stars(c: &mut Canvas, col: u32) {
    for i in 0..100 {
        let x = 10. + (i * 97 % 380) as f32;
        let y = 92. + (i * i * 31 % 327) as f32;
        if i % 11 == 0 {
            c.star(x, y, 7., col);
        } else {
            c.dot(x, y, 1.4, col, 170);
        }
    }
}
fn sun(c: &mut Canvas, x: f32, y: f32, radius: f32, bottom: u32) {
    c.gradient(
        &PathBuilder::from_circle(x, y, radius).unwrap(),
        y - radius,
        y + radius,
        &[(0., 0xffdf97), (1., bottom)],
    );
}
fn skyline(c: &mut Canvas, floor: f32, lights: u32, scroll: f32) {
    for j in 0..21 {
        let x = (j as f32 * 20. - scroll).rem_euclid(420.) - 20.;
        let h = 20. + (j * 71 % 93) as f32;
        c.fill(&rounded(x, floor - h, 20., h, 0.), DARK, 255);
        for i in 0..(h / 9.) as usize {
            if (j + i) % 3 != 1 {
                c.line(
                    &[
                        (x + 4., floor - h + 5. + i as f32 * 9.),
                        (x + 12., floor - h + 5. + i as f32 * 9.),
                    ],
                    3.,
                    lights,
                    152,
                );
            }
        }
    }
}
fn speedway(c: &mut Canvas, g: &Game) {
    let t = g.time;
    sun(c, 200., 255., 96., 0xff4263);
    for j in 0..6 {
        let y = 233. + 14. * j as f32;
        c.line(&[(103., y), (297., y)], 2. + j as f32, 0xc94b72, 255);
    }
    let turbo = g.balls.len() > 1;
    let travel = g.scenery.travel;
    skyline(c, 332., 0xff87b4, travel * 0.24);
    let braking = g.balls.iter().any(|ball| {
        ball.v.length() < 105.
            && g.bats
                .iter()
                .any(|bat| bat.lift > 0.85 && bat.rail().closest(ball.p).distance(ball.p) < 29.)
    });
    // The highway vanishes behind the windscreen.
    c.poly(
        &[
            (0., 492.),
            (166., 326.),
            (234., 326.),
            (400., 492.),
            (200., 540.),
        ],
        DARK,
    );
    for d in [-1., 1.] {
        let x = |u: f32| 200. + d * u;
        for j in 0..6 {
            let u = ((j as f32 + travel * 0.025) / 6.).fract();
            let y = 333. + 147. * u * u;
            c.line(
                &[(x(20. + 41. * u), y), (x(21. + 44. * u), y + 4. + 14. * u)],
                2. + 4. * u,
                PAPER,
                220,
            );
        }
        if turbo {
            for j in 0..10 {
                let y = 260. + ((t * 170. + j as f32 * 23.) % 146.);
                c.line(&[(x(125.), y), (x(200.), y + 16.)], 2., 0xffda98, 146);
            }
            rival(c, x(155.), 365. + 24. * (t * 3. + d).sin(), d);
        }
        for k in [0., 12.] {
            c.line(
                &[(x(32. + k), 328.), (x(174. + k), 488.)],
                4.,
                0xff734a,
                210,
            );
        }
        c.fill(&rounded(x(85.) - 13., 406., 26., 45., 6.), DARK, 255);
        c.poly(
            &[
                (200., 342.),
                (x(54.), 342.),
                (x(79.), 377.),
                (x(105.), 389.),
                (x(99.), 432.),
                (200., 432.),
            ],
            0xf54172,
        );
        c.poly(
            &[(200., 349.), (x(51.), 349.), (x(68.), 375.), (200., 375.)],
            0x321746,
        );
        c.poly(
            &[(200., 378.), (x(68.), 378.), (x(89.), 389.), (200., 389.)],
            0xff897d,
        );
        c.poly(
            &[(200., 397.), (x(104.), 391.), (x(99.), 419.), (200., 419.)],
            DARK,
        );
        for i in [54., 80.] {
            c.line(
                &[(x(i), 405.), (x(i + 15.), 404.)],
                9.,
                if braking { 0xff2842 } else { 0xffdf93 },
                255,
            );
            if braking {
                c.dot(x(i + 7.), 405., 20., 0xff2842, 89);
            }
        }
        if turbo {
            let flame = 450. + 16. * (t * 25. + d).sin();
            c.poly(
                &[(x(46.), 428.), (x(56.), flame + 14.), (x(68.), 428.)],
                0xff592e,
            );
            c.poly(&[(x(51.), 428.), (x(56.), flame), (x(62.), 428.)], 0xffed73);
        }
        c.line(&[(x(5.), 427.), (x(93.), 427.)], 3., 0xffbf73, 230);
    }
    c.poly(
        &[(173., 351.), (190., 351.), (171., 373.), (151., 373.)],
        0x8156aa,
    );
}
fn reef(c: &mut Canvas, g: &Game) {
    let t = g.time;
    for x in [91., 121., 246., 297.] {
        c.fill(
            &path(&[(x, 89.), (x + 20., 89.), (x + 91., 435.)], true),
            0x99fff5,
            55,
        );
    }
    for i in 0..25 {
        let x = 20. + (i * 113 % 355) as f32;
        let y = 117. + (i * 29 % 320) as f32;
        c.stroke(
            &PathBuilder::from_circle(x, y, 4. + (i % 4) as f32 * 2.).unwrap(),
            1.5,
            0xa7ffed,
            133,
        );
    }
    let base = c.t;
    c.t = base
        .pre_translate(12. * (t * 0.58).sin(), 10. * (t * 1.3).sin())
        .pre_translate(140., 265.)
        .pre_rotate(3. * t.sin())
        .pre_translate(-140., -265.);
    whale(c);
    c.t = base;
    if bonus(g) {
        for j in 0..3 {
            let x = 400. - (t * 74. + j as f32 * 180.) % 560.;
            c.t = base
                .pre_translate(x, 98. + j as f32 * 67. + t.sin() * 12.)
                .pre_scale(0.42, 0.42);
            whale(c);
        }
        c.t = base;
        for i in 0..5 {
            jelly(
                c,
                40. + i as f32 * 79.,
                455. - (t * 54. + i as f32 * 133.) % 337.,
                t + i as f32,
            );
        }
    }
    bubbles(c, vec2(103., 252.), t, 7);
    if g.switches.flash > 0. || g.balls.iter().any(|b| b.transit.is_some()) {
        bubbles(c, game::shots::SHOTS[g.id].1.mouth(), t * 2., 22);
    }
    for i in 0..10 {
        let p = vec2(
            (t * 32. + i as f32 * 41.) % 448. - 24.,
            if i % 2 == 0 { 185. } else { 404. },
        ) + Vec2::Y * 19. * (2. * t + i as f32).sin();
        let delta = p - ball(g);
        let p = p + delta.normalize_or_zero() * (110. - delta.length()).max(0.) * 0.85;
        let (x, y) = (p.x, p.y);
        c.poly(
            &[
                (x - 17., y - 10.),
                (x + 3., y + 7.),
                (x + 18., y),
                (x + 3., y - 7.),
                (x - 17., y + 10.),
            ],
            0xff9871,
        );
        c.dot(x + 8., y - 1., 1.6, DARK, 255);
    }
    for j in 0..14 {
        let x = 14. + j as f32 * 28.;
        let y = 466. - (j * 41 % 80) as f32;
        c.line(&[(x, 498.), (x - 6., y + 30.), (x, y)], 8., 0x042a42, 225);
        c.line(
            &[(x - 5., y + 37.), (x + 10., y + 23.), (x + 12., y + 10.)],
            6.,
            0x042a42,
            225,
        );
    }
}
fn whale(c: &mut Canvas) {
    let mut whale = PathBuilder::new();
    whale.move_to(45., 319.);
    whale.cubic_to(83., 181., 250., 313., 310., 164.);
    whale.quad_to(257., 175., 246., 122.);
    whale.quad_to(292., 124., 314., 149.);
    whale.quad_to(312., 106., 360., 93.);
    whale.quad_to(363., 144., 327., 164.);
    whale.cubic_to(297., 323., 170., 367., 77., 347.);
    whale.close();
    c.fill(&whale.finish().unwrap(), 0x063359, 255);
    let mut belly = PathBuilder::new();
    belly.move_to(45., 319.);
    belly.quad_to(113., 342., 224., 302.);
    belly.quad_to(130., 399., 45., 319.);
    c.fill(&belly.finish().unwrap(), 0x76d8c8, 255);
    c.poly(
        &[(135., 302.), (190., 313.), (212., 365.), (159., 341.)],
        0x12547d,
    );
    c.dot(89., 302., 6., 0x63ddd0, 255);
    c.dot(88., 303., 3., DARK, 255);
}
fn canyon(c: &mut Canvas, g: &Game) {
    let t = g.time;
    let hours = Local::now().num_seconds_from_midnight() as f32 / 3600.;
    let day = ((hours - 6.) / 12.).clamp(0., 1.);
    if (6. ..18.).contains(&hours) {
        sun(
            c,
            73. + 254. * day,
            286. - 107. * (day * TAU * 0.5).sin(),
            71.,
            0xff8e50,
        );
    } else {
        c.fill(&rounded(0., 84., 400., 340., 0.), 0x201840, 190);
        stars(c, PAPER);
        sun(
            c,
            89. + 222. * ((hours + 6.) % 24.) / 12.,
            179.,
            42.,
            0xb1cdff,
        );
    }
    for d in [-1., 1.] {
        let x = |u: f32| 200. + u * d;
        c.poly(
            &[
                (200., 336.),
                (x(48.), 264.),
                (x(64.), 181.),
                (x(82.), 181.),
                (x(89.), 156.),
                (x(126.), 156.),
                (x(131.), 246.),
                (x(200.), 212.),
                (x(200.), 402.),
                (200., 389.),
            ],
            0x8b3542,
        );
        c.poly(
            &[
                (x(82.), 181.),
                (x(89.), 156.),
                (x(126.), 156.),
                (x(118.), 237.),
                (x(140.), 291.),
                (x(91.), 261.),
            ],
            0x482136,
        );
        c.poly(
            &[
                (x(200.), 309.),
                (x(89.), 346.),
                (200., 442.),
                (x(200.), 488.),
            ],
            0x321a36,
        );
        let y = if d < 0. { 253. } else { 318. };
        let trunk = x(145.);
        c.line(&[(trunk, 442.), (trunk, y)], 16., DARK, 255);
        for dir in [-1., 1.] {
            let k = trunk + dir * 29.;
            c.line(
                &[(trunk, y + 72.), (k, y + 56.), (k, y + 31. + dir * 13.)],
                12.,
                DARK,
                255,
            );
        }
    }
    canyon_action(c, g, t);
}
fn grove(c: &mut Canvas, g: &Game) {
    let t = g.time;
    sun(c, 220., 196., 92., 0xfb8878);
    for (x, y, w) in [(107., 260., 50.), (222., 172., 76.), (323., 271., 48.)] {
        c.line(&[(x, y - 38.), (x, 391.)], 5., DARK, 255);
        for i in 0..3 {
            let r = w + 10. * i as f32;
            let y = y + 45. * i as f32;
            c.fill(
                &rounded(x - r * 0.53, y + 20., r * 1.06, 46., 0.),
                DARK,
                255,
            );
            for j in -2..=2 {
                c.line(
                    &[(x + j as f32 * 13., y + 28.), (x + j as f32 * 13., y + 40.)],
                    6.,
                    0xff9870,
                    255,
                );
            }
            c.poly(
                &[
                    (x - r, y + 10.),
                    (x - r * 0.59, y + 12.),
                    (x, y - 18.),
                    (x + r * 0.59, y + 12.),
                    (x + r, y + 10.),
                    (x + r * 0.66, y + 25.),
                    (x - r * 0.66, y + 25.),
                ],
                0x0b2632,
            );
        }
    }
    for (i, (x, y)) in [(40., 171.), (111., 258.), (277., 255.), (350., 178.)]
        .into_iter()
        .enumerate()
    {
        let base = c.t;
        c.t = base
            .pre_translate(x, 84.)
            .pre_rotate(4. * (t * 1.6 + i as f32).sin())
            .pre_translate(-x, -84.);
        let lit = bonus(g) || g.pops.get(i).is_some_and(|p| p.lit);
        if lit {
            glow(c, x, y, 43., 0xffbb36);
        }
        c.line(&[(x, 84.), (x, y + 50.)], 3., DARK, 190);
        c.fill(
            &rounded(x - 19., y - 24., 38., 53., 16.),
            if lit { 0xff9e2d } else { 0xbd394b },
            255,
        );
        for i in -1..=1 {
            c.line(
                &[
                    (x - 16., y + 2. + i as f32 * 11.),
                    (x + 16., y + 2. + i as f32 * 11.),
                ],
                5.,
                if lit { 0xfffa96 } else { 0xff8564 },
                255,
            );
        }
        c.t = base;
    }
    festival(c, g, t);
}
fn summit(c: &mut Canvas, g: &Game) {
    let t = g.time;
    stars(c, 0xcedeef);
    sun(c, 281., 169., 58., 0xf3a4ce);
    sky(c, g, t);
    for (x, y, r) in [(77., 218., 74.), (327., 238., 72.), (183., 126., 165.)] {
        let h = 398. - y;
        c.poly(&[(x - r, 398.), (x, y), (x + r, 398.)], 0x548cc4);
        c.poly(
            &[
                (x, y),
                (x + r, 398.),
                (x - 20., 398.),
                (x + 15., y + h * 0.55),
            ],
            0x233874,
        );
        c.poly(
            &[
                (x - r * 0.42, y + h * 0.42),
                (x, y),
                (x + r * 0.51, y + h * 0.51),
                (x + 15., y + h * 0.26),
                (x - 12., y + h * 0.45),
                (x - 20., y + h * 0.29),
            ],
            0xb0def5,
        );
    }
    for i in 0..30 {
        let x = 10. + i as f32 * 13.;
        let y = 336. + (i * 37 % 57) as f32;
        for j in 0..3 {
            let r = 10. + j as f32 * 4.;
            let y = y + j as f32 * 20.;
            c.poly(&[(x - r, y + 39.), (x, y), (x + r, y + 39.)], 0x0d234e);
        }
    }
    snowfall(c, g, t);
}
fn space(c: &mut Canvas, g: &Game) {
    let t = g.time;
    stars(c, 0xcab5ff);
    warp(c, g, t);
    // A tilted ring passes behind the planet on the far side.
    let orbit = |c: &mut Canvas, sign: f32| {
        for (r, w, col) in [(174., 9., 0xab85ff), (157., 4., 0xffb799)] {
            let pts: Vec<_> = (0..=48)
                .map(|i| {
                    let dir = Vec2::from_angle(i as f32 * TAU / 96.);
                    (
                        200. + dir.x * r,
                        371. - dir.x * 53. + dir.y * sign * r * 0.25,
                    )
                })
                .collect();
            c.line(&pts, w, col, 255);
        }
    };
    orbit(c, -1.);
    c.gradient(
        &PathBuilder::from_circle(200., 371., 101.).unwrap(),
        270.,
        472.,
        &[(0., 0xff90c2), (0.42, 0x995cda), (1., 0x231046)],
    );
    c.dot(219., 386., 80., 0x311660, 122);
    orbiting(c, g);
    orbit(c, 1.);
    // A little rocket climbing out of orbit.
    let old = c.t;
    let target = ball(g);
    let ship = vec2(174., 163.)
        + (target - vec2(200., 300.)) * 0.19
        + vec2(31. * t.sin(), 12. * (t * 2.).sin());
    let angle = (target - ship).to_angle().to_degrees() + 90.;
    c.t = old
        .pre_translate(ship.x, ship.y)
        .pre_rotate(angle)
        .pre_scale(0.61, 0.61);
    c.poly(&[(-10., 24.), (0., 109.), (10., 24.)], 0xff826a);
    c.poly(
        &[
            (-27., 35.),
            (-21., 8.),
            (0., -14.),
            (21., 8.),
            (27., 35.),
            (0., 22.),
        ],
        0xf363a7,
    );
    c.poly(
        &[(-11., 30.), (-16., -8.), (0., -47.), (16., -8.), (11., 30.)],
        0xc5c7ff,
    );
    c.dot(0., -4., 10., 0x382468, 255);
    c.dot(-2., -7., 4., 0x65d4df, 255);
    c.t = old;
}
fn castle(c: &mut Canvas, g: &Game) {
    let t = g.time;
    stars(c, 0xffb7dd);
    moon(c, Utc::now().timestamp());
    for (tower, (x, y, r)) in [
        (80., 302., 26.),
        (320., 284., 28.),
        (147., 250., 31.),
        (253., 221., 32.),
        (202., 177., 33.),
    ]
    .into_iter()
    .enumerate()
    {
        c.fill(&rounded(x - r, y, r * 2., 418. - y, 0.), 0x201136, 255);
        c.poly(
            &[(x - r - 11., y + 8.), (x, y - 67.), (x + r + 11., y + 8.)],
            0x411b5b,
        );
        c.line(&[(x, y - 65.), (x, y - 89.)], 3., 0x251641, 255);
        c.poly(&[(x, y - 89.), (x + 34., y - 81.), (x, y - 74.)], 0xff609e);
        for i in -1..=1 {
            c.line(
                &[(x + 14. * i as f32, y + 25.), (x + 14. * i as f32, y + 47.)],
                6.,
                if bonus(g) || g.pops[tower].lit {
                    0xffdf69
                } else {
                    0xfa7359
                },
                if bonus(g) || g.pops[tower].lit {
                    245
                } else {
                    (115. + 64. * (t * 12. + x + i as f32).sin()) as u8
                },
            );
        }
    }
    if bonus(g) {
        let rise = if g.bonus > 0. {
            ((12. - g.bonus) * 1.5).clamp(0., 1.)
        } else {
            1.
        };
        let base = c.t;
        c.t = base.pre_translate(0., (1. - rise) * 300.);
        dragon(c, t);
        c.t = base;
    }
    c.poly(
        &[
            (0., 336.),
            (141., 398.),
            (239., 409.),
            (400., 344.),
            (400., 466.),
            (0., 455.),
        ],
        0x17102f,
    );
    c.fill(&rounded(173., 337., 54., 95., 27.), 0x934689, 255);
    c.poly(
        &[(174., 399.), (226., 399.), (278., 489.), (114., 489.)],
        0x934689,
    );
    for i in 0..6 {
        let w = 27. + i as f32 * 9.;
        let y = 404. + i as f32 * 15.;
        c.line(&[(201. - w, y), (199. + w, y)], 5., 0x3b1b50, 225);
    }
    enchant(c, g, t);
}
fn storm(c: &mut Canvas, g: &Game) {
    let t = g.time;
    stars(c, 0x86baf5);
    let overload = bonus(g);
    skyline(
        c,
        460.,
        if overload && (t % 2.5) < 1.2 {
            DARK
        } else {
            0xffcf5d
        },
        0.,
    );
    for (x, y) in [(54., 248.), (346., 216.)] {
        c.poly(&[(x - 29., 432.), (x, y), (x + 29., 432.)], DARK);
        for i in 0..6 {
            let y = y + 17. * i as f32;
            c.line(&[(x - 21., y), (x + 21., y)], 8., 0x60a8e1, 204);
        }
        c.dot(x, y - 19., 24., 0x6b91f2, 225);
    }
    electricity(c, g, t);
    c.gradient(
        &path(
            &[
                (230., 128.),
                (133., 306.),
                (194., 290.),
                (142., 453.),
                (277., 238.),
                (218., 255.),
            ],
            true,
        ),
        125.,
        455.,
        &[(0., 0xff9d46), (0.55, 0xffdf72), (1., 0xff8643)],
    );
}
fn dunes(c: &mut Canvas, g: &Game) {
    let t = g.time;
    sun(c, 144., 220., 112., 0xff8c69);
    for (x, y, r) in [(270., 182., 128.), (132., 233., 113.)] {
        c.poly(&[(x - r, 365.), (x, y), (x + r, 365.)], 0xd47455);
        c.poly(&[(x - r, 365.), (x, y), (x - 25., 365.)], 0x612b4a);
    }
    mirage(c, g, t);
    for (j, col) in [0xb74d53, 0x82314c, 0x401c3c].into_iter().enumerate() {
        let mut dune: Vec<_> = (0..=40)
            .map(|i| {
                let x = i as f32 * 10.;
                (
                    x,
                    349. + j as f32 * 50. + (x * 0.017 + j as f32 * 2.).sin() * 31.,
                )
            })
            .collect();
        dune.extend([(400., 499.), (0., 499.)]);
        c.poly(&dune, col);
    }
    desert(c, g, t);
    for (x, y) in [(70., 336.), (220., 310.), (335., 368.)] {
        let base = c.t;
        c.t = base
            .pre_translate(x, y + 105.)
            .pre_rotate(5. * (t * 1.7 + x).sin())
            .pre_translate(-x, -y - 105.);
        let mut trunk = vec![];
        for i in 0..=10 {
            let t = i as f32 / 10.;
            trunk.push((x + 19. * t * t, y + t * 105.));
        }
        c.line(&trunk, 8., DARK, 255);
        for sign in [-1., 1.] {
            for (len, rise) in [(58., 13.), (48., -7.), (31., -28.)] {
                c.poly(
                    &[
                        (x, y),
                        (x + sign * len * 0.55, y - rise - 15.),
                        (x + sign * len, y - rise + 8.),
                        (x + sign * len * 0.55, y - rise - 2.),
                    ],
                    DARK,
                );
            }
        }
        c.t = base;
    }
}
pub(super) fn gears(c: &mut Canvas) {
    for (x, y, r) in [
        (107., 164., 56.),
        (269., 171., 74.),
        (65., 365., 47.),
        (326., 339., 51.),
    ] {
        for i in 0..16 {
            let d = Vec2::from_angle(i as f32 * TAU / 16.);
            c.line(
                &[
                    (x + d.x * r * 0.73, y + d.y * r * 0.73),
                    (x + d.x * r, y + d.y * r),
                ],
                14.,
                0x411d2b,
                255,
            );
        }
        circle(c, x, y, r * 0.71, 17., 0x411d2b);
        circle(c, x, y, r * 0.71, 2., 0xd67343);
    }
}

pub(super) fn dial(c: &mut Canvas, f: &Fonts) {
    let center = clock::DIAL;
    c.dot(200., 346., 126., 0x351d33, 255);
    circle(c, 200., 346., 119., 6., 0xe49351);
    circle(c, 200., 346., 80., 2., 0xe49351);
    for (i, label) in [
        "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "I", "II",
    ]
    .into_iter()
    .enumerate()
    {
        let p = center + Vec2::from_angle(i as f32 * TAU / 12.) * 99.;
        c.text(&f.serif, label, p.x, p.y, 19., 0xffbf78, 0.);
    }
}
