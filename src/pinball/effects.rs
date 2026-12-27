//! Moving details of the nine illustrated tables. Particle positions are
//! indexed by simulation time, so redraws don't advance them or consume RNG.
use super::*;

pub(super) fn ball(g: &Game) -> Vec2 {
    g.balls
        .first()
        .filter(|b| b.gate)
        .map_or(vec2(200., 550.), |b| b.p)
}
pub(super) fn glow(c: &mut Canvas, x: f32, y: f32, r: f32, col: u32) {
    for i in 1..=4 {
        c.dot(x, y, r * i as f32 * 0.25, col, 38);
    }
}
fn line(c: &mut Canvas, p: Vec2, q: Vec2, w: f32, col: u32, a: u8) {
    c.line(&[(p.x, p.y), (q.x, q.y)], w, col, a);
}
pub(super) fn rival(c: &mut Canvas, x: f32, y: f32, d: f32) {
    let paint = if d < 0. { 0x57edff } else { 0xffaf4a };
    c.poly(
        &[
            (x - 30., y),
            (x - 25., y - 18.),
            (x - 15., y - 36.),
            (x + 15., y - 36.),
            (x + 25., y - 18.),
            (x + 30., y),
            (x + 25., y + 9.),
            (x - 25., y + 9.),
        ],
        paint,
    );
    c.poly(
        &[
            (x - 19., y - 19.),
            (x - 13., y - 32.),
            (x + 13., y - 32.),
            (x + 19., y - 19.),
        ],
        DARK,
    );
    c.line(&[(x - 24., y - 7.), (x + 24., y - 7.)], 11., DARK, 255);
    for dx in [-17., 17.] {
        c.line(
            &[(x + dx - 5., y - 7.), (x + dx + 5., y - 7.)],
            5.,
            0xff585a,
            255,
        );
    }
}

pub(super) fn bubbles(c: &mut Canvas, p: Vec2, t: f32, n: i32) {
    for i in 0..n {
        let u = (t * 0.54 + i as f32 * 0.618).fract();
        let x = p.x + u * 31. * (i as f32 * 15. + t * 2.).sin();
        let y = p.y - 180. * u;
        c.stroke(
            &PathBuilder::from_circle(x, y, 2. + 6. * u).unwrap(),
            1.7,
            0xa8f9ff,
            (232. * (1. - u)) as u8,
        );
    }
}
pub(super) fn jelly(c: &mut Canvas, x: f32, y: f32, t: f32) {
    glow(c, x, y, 32., 0x5affec);
    for j in -2..=2 {
        let u = x + j as f32 * 6.;
        let w = 7. * (t * 3. + j as f32).sin();
        c.line(
            &[(u, y), (u + w, y + 19.), (u - w, y + 32.), (u, y + 48.)],
            2.,
            0x89ffff,
            199,
        );
    }
    let mut dome = PathBuilder::new();
    dome.move_to(x - 21., y);
    dome.cubic_to(x - 20., y - 34., x + 20., y - 34., x + 21., y);
    dome.close();
    c.fill(&dome.finish().unwrap(), 0x95fafa, 219);
    c.line(&[(x - 19., y), (x + 19., y)], 4., 0xff94df, 240);
}

pub(super) fn canyon_action(c: &mut Canvas, g: &Game, t: f32) {
    let x = (t * 61.) % 460. - 30.;
    let y = 425. - 14. * (x * 0.036).sin().abs();
    for i in 0..6 {
        let d = Vec2::from_angle(t * 3.5 + i as f32 * 2.4);
        let p = vec2(x, y) + d * 6.;
        c.stroke(
            &PathBuilder::from_circle(p.x, p.y, 12.).unwrap(),
            2.,
            0xe29149,
            220,
        );
        line(c, p - d * 19., p + d * 18., 2., 0xffbb5e, 220);
    }
    if ball(g).y > 558. && g.phase == Phase::Live && g.balls.iter().any(|b| b.gate) {
        for i in 0..3 {
            let u = t * 3. + i as f32 * TAU / 3.;
            let (x, y) = (200. + 107. * u.cos(), 181. + 36. * u.sin());
            let lift = 8. + 6. * (7. * u).sin();
            c.line(
                &[
                    (x - 20., y - lift),
                    (x - 9., y - 7.),
                    (x, y),
                    (x + 9., y - 7.),
                    (x + 20., y - lift),
                ],
                5.,
                DARK,
                250,
            );
        }
    }
    if bonus(g) {
        let x = (t * 138.) % 765. - 87.;
        c.line(&[(0., 352.), (400., 352.)], 5., DARK, 255);
        for i in 0..4 {
            let x = x - 77. * i as f32;
            c.fill(&rounded(x - 35., 309., 73., 33., 4.), 0x291a36, 255);
            c.line(&[(x - 35., 340.), (x + 35., 340.)], 4., 0xed5b39, 255);
            if i == 0 {
                c.fill(&rounded(x - 30., 279., 37., 45., 2.), DARK, 255);
                c.fill(&rounded(x - 22., 287., 19., 19., 2.), 0xffb649, 255);
                c.line(&[(x + 20., 310.), (x + 20., 291.)], 12., DARK, 255);
                for j in 0..7 {
                    let u = (t * 0.9 + j as f32 / 7.).fract();
                    c.dot(
                        x + 20. - 94. * u,
                        284. - 74. * u,
                        9. + u * 15.,
                        0xffdfad,
                        (220. * (1. - u)) as u8,
                    );
                }
            } else {
                for j in -2..=2 {
                    c.fill(
                        &rounded(x + j as f32 * 13. - 4., 315., 8., 13., 1.),
                        0xffb649,
                        255,
                    );
                }
            }
            for d in [-20., 20.] {
                c.dot(x + d, 344., 10., DARK, 255);
                let hub = vec2(x + d, 344.);
                line(
                    c,
                    hub,
                    hub + Vec2::from_angle(t * 13.) * 7.,
                    3.,
                    0xffbf71,
                    255,
                );
            }
        }
    }
    if g.scenery.burst > 0. {
        let age = 2. - g.scenery.burst;
        if age < 0.5 {
            glow(c, 200., 347., 46. + 144. * age, 0xff8f20);
            for i in 0..12 {
                let d = Vec2::from_angle(i as f32 * TAU / 12.);
                let p = vec2(200., 347.);
                line(
                    c,
                    p + d * (165. * age),
                    p + d * (45. + 210. * age),
                    7.,
                    0xffea8a,
                    255,
                );
            }
        }
        for i in 0..44 {
            let u = (age - (i % 8) as f32 * 0.055).max(0.);
            let p = vec2(
                200. + (i as f32 * 2.4).cos() * u * 188.,
                348. - (293. + (i * 43 % 226) as f32) * u + 323. * u * u,
            );
            c.dot(p.x, p.y, 7., 0xea8233, 245);
            line(
                c,
                p - Vec2::Y * 3.,
                p + Vec2::Y * 3.,
                3. + 7. * (u * 10. + i as f32).cos().abs(),
                0xffeb63,
                255,
            );
        }
    }
}

pub(super) fn festival(c: &mut Canvas, g: &Game, t: f32) {
    for j in 0..32 {
        let i = j as f32;
        let p = vec2(
            (i * 119. + t * 20. + 15. * (i + t).sin()) % 440. - 20.,
            86. + (t * 44. + i * 77.) % 398.,
        );
        line(c, p, p + Vec2::from_angle(i + t) * 6., 4., 0xffbfda, 193);
    }
    if g.balls.iter().any(|b| b.gate && b.v.length() < 310.) {
        for j in 0..10 {
            let p = ball(g) + Vec2::from_angle(t * 1.7 + j as f32 * 2.4) * (26. + j as f32 * 3.);
            glow(c, p.x, p.y, 9., 0xfcff67);
            c.dot(p.x, p.y, 3., 0xe5ff89, 255);
        }
    }
    if !bonus(g) {
        return;
    }
    c.fill(&rounded(0., 88., 400., 384., 0.), 0x151640, 94);
    // Stagger the launches. More than 200 lanterns rise over a full bonus.
    for j in 0..68 {
        let x = (j * 127 % 397) as f32 + 6. * (t + j as f32).sin();
        let y = 484. - (t * 114. + (j * 71) as f32) % 416.;
        let r = 2. + (j % 5) as f32;
        c.dot(x, y, 2.4 * r, 0xff9532, 52);
        c.fill(
            &rounded(x - r, y - r * 1.6, 2. * r, 3. * r, r * 0.6),
            0xff8239,
            236,
        );
        c.line(&[(x, y - r * 0.6), (x, y + r * 0.65)], r, 0xffed92, 255);
    }
    for i in 0..3 {
        let u = (t * 0.73 + i as f32 * 0.36).fract();
        let p = vec2(68. + i as f32 * 128., 168. + (i % 2) as f32 * 64.);
        for j in 0..16 {
            let dir = Vec2::from_angle(j as f32 * TAU / 16.);
            let tip = p + dir * 74. * u.sqrt() + Vec2::Y * 45. * u * u;
            line(
                c,
                tip - dir * 11.,
                tip,
                3.,
                [0xff9fc4, 0xffe57a, 0x6affea][i],
                (255. * (1. - u)) as u8,
            );
        }
    }
}

pub(super) fn sky(c: &mut Canvas, g: &Game, t: f32) {
    if bonus(g) {
        for i in 0..80 {
            let x = i as f32 * 5.;
            let y = 156. + (x * 0.032 + t * 1.6).sin() * 26. + (x * 0.061 - t).cos() * 9.;
            for (dy, col) in [(0., 0x61ffdc), (39., 0x8c7fff), (68., 0xf787ff)] {
                c.line(&[(x, y - dy), (x + 10., y - 46. - dy)], 6., col, 140);
            }
        }
    }
    for j in 0..4 {
        let x = (t * 15. + j as f32 * 131.) % 546. - 70.;
        for k in -2..=2 {
            c.dot(
                x + k as f32 * 19.,
                208. + j as f32 * 40.,
                29. - (k as f32).abs() * 8.,
                0xedfaff,
                65,
            );
        }
    }
}
pub(super) fn snowfall(c: &mut Canvas, g: &Game, t: f32) {
    for j in 0..4 {
        if g.toys.mask & (1 << j) == 0 {
            continue;
        }
        let x = 161. + j as f32 * 15.;
        let dx = (j as f32 - 1.5) * 21.;
        c.line(
            &[
                (x, 178.),
                (x + dx, 232.),
                (x + dx - 18., 247.),
                (x + dx * 1.7, 313.),
            ],
            3.,
            0x1d3565,
            206,
        );
    }
    if g.scenery.burst > 0. {
        for j in 0..76 {
            let u = (2. - g.scenery.burst - j as f32 * 0.011).max(0.);
            let y = 168. + 260. * u * u;
            let x = 183. + (j as f32 * 2.4).sin() * (20. + 108. * u);
            c.dot(
                x,
                y,
                7. + u * 21.,
                if j % 3 == 0 { 0x97cdeb } else { 0xedffff },
                185,
            );
        }
    }
    for j in 0..67 {
        let x = (j * 167 % 400) as f32 + (t + j as f32).sin() * 12.;
        let y = 85. + (j as f32 * 49. + t * (36. + (j % 4) as f32 * 19.)) % 390.;
        c.dot(x, y, 1. + (j % 3) as f32 * 0.7, 0xe1faff, 202);
    }
}

pub(super) fn warp(c: &mut Canvas, g: &Game, t: f32) {
    let jump = (g.magic / 0.55).clamp(0., 1.);
    if jump == 0. && !bonus(g) {
        return;
    }
    let center = vec2(200., 280.);
    for i in 0..78 {
        let d = Vec2::from_angle(i as f32 * 2.4);
        let r = 25. + (i as f32 * 47. + t * 212.) % 252.;
        let p = center + d * r;
        let tip = p + d * (62. + jump * 30.) + d.perp() * jump * 75.;
        line(
            c,
            p,
            tip,
            1.5 + (i % 3) as f32,
            [0xb4faff, 0xff90d1, 0x9a95ff][i % 3],
            183,
        );
    }
}
pub(super) fn orbiting(c: &mut Canvas, g: &Game) {
    let center = vec2(200., 371.);
    let angle = g.scenery.travel * 1.4;
    for j in 0..6 {
        let y = j as f32 * 24. - 60.;
        let radius = (98. * 98. - y * y).sqrt();
        let a = g.time * 0.32 + j as f32 * 0.9;
        for k in 0..4 {
            let u = a + k as f32 * TAU / 4.;
            if u.cos() > 0. {
                let p = center + vec2(radius * u.sin(), y);
                line(c, p, p + vec2(15. * u.cos(), -3.), 6., 0xffa9d3, 108);
            }
        }
    }
    for i in 0..14 {
        let d = Vec2::from_angle(angle + i as f32 * TAU / 14.);
        let p = center + vec2(d.x * 174., d.y * 43.5 - d.x * 53.);
        if d.y < 0. && p.distance(center) < 110. {
            continue;
        }
        if i % 5 == 0 {
            c.dot(p.x, p.y, 12., 0x744ba1, 255);
            c.dot(p.x - 3., p.y - 3., 9., 0xffcf93, 255);
        } else {
            c.star(p.x, p.y, 6., 0x9cffff);
        }
    }
}

pub(super) fn moon(c: &mut Canvas, seconds: i64) {
    // Mean synodic phase from the 2000 Jan 6 18:14 UTC new moon.
    // https://eclipse.gsfc.nasa.gov/phase/phases1901.html
    let phase = ((seconds - 947182440) as f64 / (86400. * 29.53059)).rem_euclid(1.) as f32;
    let x = 112.;
    let y = 201.;
    let r = 75.;
    c.dot(x, y, r + 6., 0xd990ee, 65);
    c.dot(x, y, r, 0x382354, 255);
    let mut lit = Vec::with_capacity(130);
    for j in 0..=129 {
        let theta = j.min(129 - j) as f32 * TAU / 128.;
        let w = if j <= 64 { 1. } else { (phase * TAU).cos() };
        let side = if phase < 0.5 { 1. } else { -1. };
        lit.push((x + side * w * r * theta.sin(), y - r * theta.cos()));
    }
    c.poly(&lit, 0xffe5a0);
}
pub(super) fn dragon(c: &mut Canvas, t: f32) {
    let x = 98. + t.sin() * 27.;
    let y = 267. + (t * 2.).cos() * 13.;
    let dark = 0x173237;
    let green = 0x54d397;
    let wing = y - 99. - 27. * (4. * t).sin();
    c.poly(
        &[
            (x - 35., y + 78.),
            (x - 105., y - 45.),
            (x - 88., wing),
            (x - 28., wing + 23.),
            (x - 15., y + 29.),
        ],
        dark,
    );
    for i in 0..3 {
        let left = x - 99. + i as f32 * 23.;
        c.poly(
            &[
                (x - 35., y + 48.),
                (left, wing + 26.),
                (left + 18., wing + 36.),
            ],
            0x27a48a,
        );
    }
    let neck = [
        (x - 70., y + 126.),
        (x - 66., y + 69.),
        (x - 35., y + 54.),
        (x - 14., y + 9.),
        (x + 15., y),
    ];
    c.line(&neck, 40., dark, 255);
    c.line(&neck, 30., green, 255);
    for j in 0..4 {
        let u = j as f32 * 12.;
        c.poly(
            &[
                (x - u, y + u),
                (x - u - 28., y + u - 28.),
                (x - u - 15., y + u + 8.),
            ],
            green,
        );
    }
    c.poly(
        &[
            (x - 10., y),
            (x - 20., y - 43.),
            (x + 12., y - 19.),
            (x + 48., y - 9.),
            (x + 52., y + 6.),
            (x + 13., y + 14.),
        ],
        green,
    );
    c.poly(
        &[(x - 4., y - 20.), (x - 8., y - 49.), (x + 8., y - 17.)],
        0xffde82,
    );
    c.dot(x + 39., y - 6., 2.6, dark, 255);
    c.line(&[(x + 22., y + 4.), (x + 48., y)], 3., dark, 255);
    c.dot(x + 13., y - 9., 5., 0xffd049, 255);
    c.dot(x + 15., y - 9., 2., dark, 255);
    let reach = 110. + 80. * (t * 3.).sin();
    for j in 0..9 {
        let u = j as f32 / 8.;
        c.poly(
            &[
                (x + 46., y - 6.),
                (
                    x + 46. + reach * (1. + 0.2 * (t * 14. + u * 16.).sin()),
                    y + u * 74. - 52.,
                ),
                (x + 46., y + 6.),
            ],
            if (3..6).contains(&j) {
                0xffe85a
            } else {
                0xff642d
            },
        );
    }
}
pub(super) fn enchant(c: &mut Canvas, g: &Game, t: f32) {
    for i in 0..6 {
        let x = 200. + (t * 0.93 + i as f32 * 3.7).sin() * 178.;
        let y = 145. + i as f32 * 22. + (t * 3. + i as f32).cos() * 18.;
        let flap = 11. * (t * 15. + i as f32).sin();
        for d in [-1., 1.] {
            c.poly(
                &[
                    (x, y - 3.),
                    (x + d * 14., y - flap),
                    (x + d * 10., y + 4.),
                    (x + d * 6., y + 3.),
                    (x, y + 8.),
                ],
                DARK,
            );
        }
    }
    let flow = g.scenery.travel;
    for i in 0..70 {
        let p = vec2(
            (i * 157 % 401) as f32 + (t + i as f32).sin() * 12.,
            88. + (i as f32 * 73. + flow * 163.).rem_euclid(384.),
        );
        match i % 7 {
            0 => c.dot(p.x, p.y, 10., 0xfbd5ff, 38),
            1 => line(
                c,
                p,
                p + Vec2::from_angle(t * 2. + i as f32) * 7.,
                4.,
                0xf1a765,
                215,
            ),
            2 => c.star(p.x, p.y, 5., 0xaaffea),
            _ => line(c, p, p + vec2(-2., 10.), 1.6, 0xbbcdfc, 145),
        }
    }
}

fn arc(c: &mut Canvas, a: Vec2, b: Vec2, t: f32) {
    let mut prev = a;
    for i in 1..=10 {
        let u = i as f32 / 10.;
        let p = a.lerp(b, u)
            + (b - a).normalize_or_zero().perp()
                * (u * TAU * 0.5).sin()
                * 16.
                * (u * 57. + (t * 17.).floor() * 4.).sin();
        line(c, prev, p, 8., 0x419aff, 87);
        line(c, prev, p, 2.6, 0xbfffff, 244);
        prev = p;
    }
}
pub(super) fn electricity(c: &mut Canvas, g: &Game, t: f32) {
    let coils = [vec2(54., 229.), vec2(346., 197.)];
    arc(c, coils[0], coils[1], t);
    for (i, p) in coils.into_iter().enumerate() {
        glow(c, p.x, p.y, 36., 0x66ccff);
        if p.distance(ball(g)) < 163. {
            arc(c, p, ball(g), t);
        }
        if bonus(g) {
            let q = p + vec2((1. - 2. * i as f32) * 93., 126.);
            arc(c, p, q, t);
            for dx in [-80., 20., 99.] {
                arc(c, q, q + vec2(dx, 94. + 17. * t.cos()), t + dx);
            }
        }
    }
    let pulse = g.magnetic_pulse();
    for sign in [-1., 1.] {
        for j in 0..3 {
            let p = vec2(200. + sign * (73. + j as f32 * 35.), 349.);
            let w = sign * pulse * 21.;
            c.line(
                &[(p.x + w, p.y - 51.), (p.x - w, p.y), (p.x + w, p.y + 51.)],
                2.,
                0x6dffff,
                155,
            );
            let u = (j as f32 + 0.5 + 0.44 * (t * 5.).cos()) / 3.;
            c.dot(200. + sign * (50. + 119. * u), p.y, 4., 0xbfffff, 233);
        }
    }
}
pub(super) fn mirage(c: &mut Canvas, g: &Game, t: f32) {
    // Displace narrow strips of the dunes, leaving the hardware perfectly still.
    let stride = c.img.width() as usize * 4;
    let pixels = c.img.data_mut();
    for y in 130..270 {
        let row = &mut pixels[y * stride..(y + 1) * stride];
        let shift = (3. * (t * 4. + y as f32 * 0.18).sin()) as i32;
        let n = shift.unsigned_abs() as usize * 4;
        if shift > 0 {
            row.copy_within(..stride - n, n);
        } else {
            row.copy_within(n.., 0);
        }
    }
    if bonus(g) {
        let rise = if g.bonus > 0. {
            ((12. - g.bonus) * 0.9).clamp(0., 1.)
        } else {
            1.
        };
        let y = 341. - rise * 173.;
        c.poly(&[(46., 363.), (190., y), (314., 363.)], 0xf89b2c);
        c.poly(&[(46., 363.), (190., y), (169., 363.)], 0xffe378);
        c.star(190., y, 18. + 6. * (t * 6.).sin(), PAPER);
    }
}
pub(super) fn desert(c: &mut Canvas, g: &Game, t: f32) {
    let size = g.scenery.oasis;
    if size > 0.01 {
        for i in 0..12 {
            let y = 382. + i as f32 * 5.;
            let r = (113. - (i as f32 - 6.).powi(2) * 2.) * size;
            let x = 180. + (t * 4. + y).sin() * 6.;
            c.line(
                &[(x - r, y), (x + r, y)],
                6.,
                if i % 3 == 1 { 0x91f2e0 } else { 0x30bbce },
                220,
            );
        }
    }
    let storm = bonus(g);
    for i in 0..if storm { 147 } else { 28 } {
        let x = (i * 83 % 460) as f32
            + if storm {
                t * 311.
            } else {
                let pop = &g.pops[i as usize % g.pops.len()];
                pop.p.x - pop.home.x + t * 13.
            };
        let x = x.rem_euclid(460.) - 30.;
        let y = if storm { 130. } else { 290. }
            + (i * 53 % if storm { 330 } else { 170 }) as f32
            + 12. * (x * 0.05 + t).sin();
        c.line(
            &[(x, y), (x + if storm { 43. } else { 12. }, y - 4.)],
            2.,
            0xffdd8d,
            150,
        );
    }
}
