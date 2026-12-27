//! Static cabinet artwork. The live meter, action lights and hazards are in art.rs.
use super::art::{CYAN, FAST, GOLD, PALE, palette};
use super::*;
use crate::canvas::{Canvas, Fonts, rounded};
use crate::prompts::Prompts;
use std::f32::consts::TAU;

pub(super) const BUTTON: Vec2 = vec2(1076., 204.);
pub(super) const METER: Vec2 = vec2(124., 398.);
pub(in crate::cabinets) fn draw_button(p: Vec2) -> bool {
    let q = (p - BUTTON).abs();
    q.x <= 92. && q.y <= 33.
}

// A striped sunset behind two layers of towers, with the board sitting on
// the vanishing point. All scenery stays outside the live rails.
fn skyline(c: &mut Canvas, edge: u32) {
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        84.,
        750.,
        &[
            (0., 0x0c0c2b),
            (0.53, 0x28174d),
            (0.71, 0x764080),
            (0.81, 0xff7390),
            (1., 0x251b58),
        ],
    );
    let mut rng = fastrand::Rng::with_seed(471);
    for _ in 0..210 {
        let x = rng.f32() * 1200.;
        let y = 86. + rng.f32() * 460.;
        let radius = 0.5 + rng.f32() * 0.85;
        if !(970. ..=1180.).contains(&x) || !(120. ..472.).contains(&y) {
            c.dot(x, y, radius, 0xb4b9ff, 155);
        }
    }
    for (x, y) in [
        (34., 287.),
        (211., 135.),
        (77., 504.),
        (1015., 485.),
        (1166., 309.),
        (989., 123.),
    ] {
        c.line(&[(x - 4., y), (x + 4., y)], 1.2, PALE, 200);
        c.line(&[(x, y - 5.), (x, y + 5.)], 1.2, PALE, 200);
        c.dot(x, y, 2., 0xffbfde, 225);
    }
    for i in -77..=77 {
        let dx = (78.0_f32.powi(2) - (i * i) as f32).sqrt();
        let y = 579. + i as f32;
        if i < -30 || (i + 80) % 12 > (i + 30) / 12 {
            c.line(
                &[(104. - dx, y), (104. + dx, y)],
                1.25,
                0xff0000 + ((172 - i) as u32) * 256 + 100,
                255,
            );
        }
    }
    for layer in 0..2 {
        for side in [false, true] {
            let mut x = if side { 948. } else { -4. };
            while x < if side { 1200. } else { 252. } {
                let w = rng.f32() * 22. + 15.;
                let top = 622. - rng.f32() * if side { 137. } else { 75. } + layer as f32 * 29.;
                let ink = [0x502b74, 0x17143f][layer];
                c.fill(&rounded(x, top, w, 650. - top, 0.), ink, 255);
                if rng.bool() {
                    c.line(&[(x + 6., top), (x + 6., top - 22.)], 2., ink, 255);
                    c.dot(x + 6., top - 22., 1.7, 0xff8fbc, 255);
                }
                c.line(&[(x + 1., top), (x + 1., 645.)], 2., 0xff72ba, 95);
                for j in 0..((w - 4.) / 6.) as i32 {
                    for k in 0..((640. - top) / 8.) as i32 {
                        if rng.f32() < 0.32 {
                            let tint = if rng.bool() { edge } else { 0xffc3a1 };
                            c.fill(
                                &rounded(
                                    x + 4. + j as f32 * 6.,
                                    top + 6. + k as f32 * 8.,
                                    3.,
                                    4.,
                                    0.,
                                ),
                                tint,
                                160,
                            );
                        }
                    }
                }
                x += w + 1.;
            }
        }
    }
    c.gradient(
        &rounded(0., 645., 1200., 110., 0.),
        645.,
        750.,
        &[(0., 0x432266), (1., 0x110f35)],
    );
    for i in -28..=28 {
        let v = i as f32;
        c.line(
            &[(600. + v * 23., 645.), (600. + v * 99., 750.)],
            1.2,
            0xb465ec,
            158,
        );
    }
    for y in [645., 651., 661., 676., 699., 733.] {
        c.line(&[(0., y), (1200., y)], 1.5, 0xd692ff, 143);
    }
}

// Slanted two-line marquee with an inset tube and dark extrusion.
fn logo(c: &mut Canvas) {
    for (word, y, w, h, ink) in [
        ("FLUX", 158., 34., 48., CYAN),
        ("FENCE", 222., 26., 37., 0xff69bb),
    ] {
        for (dy, width, color) in [(5., 12., 0x100b32), (0., 10., ink), (0., 3., PALE)] {
            let advance = w + 13.;
            for (i, letter) in word.chars().enumerate() {
                let x = 124. - (word.len() as f32 * advance - 13.) * 0.5 + i as f32 * advance;
                let mut line = |points: &[(f32, f32)]| {
                    let ps = points
                        .iter()
                        .map(|&(u, v)| (x + w * u + (0.5 - v) * 10., y + v * h + dy))
                        .collect::<Vec<_>>();
                    c.line(&ps, width, color, 255);
                };
                match letter {
                    'F' | 'E' => {
                        line(&[(1., 0.), (0., 0.), (0., 1.)]);
                        line(&[(0., 0.5), (0.72, 0.5)]);
                        if letter == 'E' {
                            line(&[(0., 1.), (1., 1.)]);
                        }
                    }
                    'L' => line(&[(0., 0.), (0., 1.), (1., 1.)]),
                    'U' => line(&[
                        (0., 0.),
                        (0., 0.85),
                        (0.16, 1.),
                        (0.84, 1.),
                        (1., 0.85),
                        (1., 0.),
                    ]),
                    'X' => {
                        line(&[(0., 0.), (1., 1.)]);
                        line(&[(1., 0.), (0., 1.)]);
                    }
                    'N' => line(&[(0., 1.), (0., 0.), (1., 1.), (1., 0.)]),
                    'C' => line(&[
                        (1., 0.),
                        (0.16, 0.),
                        (0., 0.16),
                        (0., 0.84),
                        (0.16, 1.),
                        (1., 1.),
                    ]),
                    _ => unreachable!(),
                }
            }
        }
    }
}

pub(super) fn tick(i: usize) -> (Vec2, Vec2) {
    let d = Vec2::from_angle((0.375 + i as f32 / 48. * 0.75) * TAU);
    (METER + d * 73., METER + d * 86.)
}
pub(in crate::cabinets) fn backdrop(c: &mut Canvas, stage: u32, fonts: &Fonts, prompts: Prompts) {
    let (_, _, edge) = palette(stage);
    skyline(c, edge);
    logo(c);
    let font = &fonts.sans;
    c.dot(METER.x, METER.y, 94., 0x0d1231, 195);
    for i in 0..=48 {
        let (a, b) = tick(i);
        c.line(&[a.into(), b.into()], 4.3, 0x524d80, 255);
    }
    c.text(font, "CLAIM", 124., 373., 15., PALE, 3.);
    c.text(font, &format!("{GOAL}%"), 124., 410., 38., GOLD, -1.);
    c.text(font, "TO CLEAR", 124., 450., 13., CYAN, 1.8);

    let x = BUTTON.x;
    c.text(font, "HOLD + MOVE", x, 141., 16., GOLD, 2.2);
    for (dy, ink) in [(6., 0xac622f), (0., GOLD)] {
        c.fill(
            &rounded(x - 92., BUTTON.y - 33. + dy, 184., 66., 14.),
            ink,
            255,
        );
    }
    let shortcut = prompts.choose("Space", "A / RT", "");
    let label_x = if shortcut.is_empty() { x } else { x - 37. };
    c.text(font, "Draw", label_x, BUTTON.y, 25., 0x191637, 0.);
    if !shortcut.is_empty() {
        c.fill(
            &rounded(x + 4., BUTTON.y - 18., 76., 36., 8.),
            0x292049,
            255,
        );
        c.text(font, shortcut, x + 42., BUTTON.y, 17., PALE, 0.);
    }
    c.text(font, "Move off the rim", x, 275., 18., PALE, 0.);
    c.text(font, "to start a line.", x, 298., 18., PALE, 0.);
    for (y, caption, col) in [
        (346., "Hold for 2× points", GOLD),
        (384., "Release for speed", FAST),
    ] {
        c.line(&[(987., y), (1009., y)], 4., col, 255);
        c.label(font, caption, 1020., y, 16., PALE);
    }
    c.text(font, "Dodge the sparks!", x, 438., 18., GOLD, 0.);
    c.text(font, "Stopping lights a fuse.", x, 462., 15., PALE, 0.);

    // Recessed glass and a quiet grid. Never put scenery under a live line.
    let end = screen(ivec2(W, H));
    let w = end.x - ORIGIN.x;
    let h = end.y - ORIGIN.y;
    for (out, ink) in [
        (20., 0x06091d),
        (17., 0x413a75),
        (14., 0x161436),
        (7., 0x080c24),
    ] {
        c.fill(
            &rounded(
                ORIGIN.x - out,
                ORIGIN.y - out,
                w + out * 2.,
                h + out * 2.,
                out,
            ),
            ink,
            255,
        );
    }
    c.gradient(
        &rounded(ORIGIN.x, ORIGIN.y, w, h, 0.),
        ORIGIN.y,
        end.y,
        &[(0., 0x0a0d29), (0.58, 0x171339), (1., 0x111030)],
    );
    for i in (0..=W).step_by(2) {
        let x = screen(ivec2(i, 0)).x;
        c.line(
            &[(x, ORIGIN.y), (x, end.y)],
            1.,
            0x8074dc,
            if i % 8 == 0 { 66 } else { 29 },
        );
    }
    for i in (0..=H).step_by(2) {
        let y = screen(ivec2(0, i)).y;
        c.line(
            &[(ORIGIN.x, y), (end.x, y)],
            1.,
            0x8074dc,
            if i % 8 == 0 { 66 } else { 29 },
        );
        if i % 8 == 0 {
            for j in (0..=W).step_by(8) {
                c.dot(screen(ivec2(j, i)).x, y, 1.6, 0x9084ee, 110);
            }
        }
    }
    for x in [ORIGIN.x - 14., end.x + 14.] {
        for y in [ORIGIN.y - 12., end.y + 12.] {
            c.dot(x, y, 4., 0x0a0a22, 255);
            c.dot(x, y, 2., edge, 180);
        }
    }
}
