use super::*;
use std::f32::consts::TAU;

pub(in crate::cabinets) struct Landscape {
    pub name: &'static str,
    sky: u32,
    horizon: u32,
    far: u32,
    near: u32,
    pub accent: u32,
}
const fn palette(
    name: &'static str,
    sky: u32,
    horizon: u32,
    far: u32,
    near: u32,
    accent: u32,
) -> Landscape {
    Landscape {
        name,
        sky,
        horizon,
        far,
        near,
        accent,
    }
}
pub(super) const THEMES: [Landscape; LEVELS.len()] = [
    palette(
        "Dawn Peaks",
        0x13143e,
        0x99546d,
        0x563663,
        0x211c45,
        0xffd797,
    ),
    palette(
        "Jade Forest",
        0x052538,
        0x237c78,
        0x18535a,
        0x082b37,
        0x97ff98,
    ),
    palette(
        "Polar Lights",
        0x080e36,
        0x305785,
        0x2c4472,
        0x13274d,
        0x8bffe9,
    ),
    palette(
        "Storm Spires",
        0x241343,
        0x684385,
        0x442962,
        0x21163d,
        0xe6b7ff,
    ),
    palette(
        "Moon Orbit",
        0x050820,
        0x22184a,
        0x393463,
        0x191831,
        0xa8c4ff,
    ),
    palette(
        "Lava Rift",
        0x260e28,
        0xb13c36,
        0x612037,
        0x2a1126,
        0xffaf5b,
    ),
];

pub(in crate::cabinets) fn backdrop(c: &mut Canvas, stage: u32) {
    let id = level(stage);
    let theme = &THEMES[id as usize - 1];
    let Landscape {
        sky,
        horizon,
        far,
        near,
        accent,
        ..
    } = *theme;
    c.gradient(
        &crate::canvas::rounded(0., 0., 1200., 800., 0.),
        0.,
        800.,
        &[(0., sky), (0.62, horizon), (1., near)],
    );
    for i in 0..130 {
        c.dot(
            (i * 373 % 1200) as f32,
            (i * i * 47 % 510) as f32,
            0.7 + (i % 3) as f32 * 0.45,
            0xfffaff,
            155,
        );
    }
    match id {
        1 => {
            for (r, a) in [(132., 26), (104., 50), (82., 255)] {
                c.dot(943., 274., r, accent, a);
            }
            for i in 0..6 {
                let x = 130. + i as f32 * 40.;
                let y = 242. - (i as f32 * 0.72).sin() * 36.;
                c.line(
                    &[(x - 11., y - 5.), (x, y), (x + 9., y - 7.)],
                    2.5,
                    near,
                    230,
                );
            }
        }
        2 => {
            c.dot(206., 227., 64., 0xb4f7c3, 210);
            for i in 0..15 {
                let x = (i * 373 % 1200) as f32;
                let y = 320. + (i * 71 % 120) as f32;
                c.line(&[(x - 88., y), (x + 110., y)], 12., 0xbcffda, 22);
            }
        }
        3 => {
            for i in 0..300 {
                let x = i as f32 * 4.;
                let y = 252. + (x * 0.013).sin() * 36. + (x * 0.005).cos() * 60.;
                let length = 84. + (x * 0.08).cos() * 20.;
                for j in 0..10 {
                    let a = j as f32 * 0.1;
                    c.line(
                        &[
                            (x + a * 32., y - a * length),
                            (x + (a + 0.1) * 32., y - (a + 0.1) * length),
                        ],
                        4.,
                        if j < 6 { accent } else { 0xaf79ff },
                        (1. - a).mul_add(76., 4.) as u8,
                    );
                }
            }
        }
        4 => {
            for (x, y) in [(171., 186.), (991., 224.)] {
                let bolt = [
                    (x, y),
                    (x - 47., y + 84.),
                    (x - 8., y + 69.),
                    (x - 68., y + 175.),
                ];
                c.line(&bolt, 19., accent, 26);
                c.line(&bolt, 3., accent, 210);
            }
            for i in 0..45 {
                c.dot(
                    (i * 67 % 1200) as f32,
                    94. + (i * 53 % 75) as f32,
                    44. + (i % 4) as f32 * 9.,
                    far,
                    200,
                );
            }
        }
        5 => {
            let ring = |i: i32| {
                let a = i as f32 * TAU / 100.;
                let (x, y) = (162. * a.cos(), 33. * a.sin());
                (945. + x, 256. + y - x * 0.29)
            };
            let orbit = |start| (start..=start + 50).map(ring).collect::<Vec<_>>();
            c.line(&orbit(50), 12., accent, 180);
            c.dot(945., 256., 91., 0x7f74c6, 255);
            c.dot(921., 238., 70., 0xa49ee0, 255);
            c.line(&orbit(0), 12., accent, 225);
            c.dot(192., 323., 42., 0x65649e, 255);
            c.dot(203., 312., 39., horizon, 255);
        }
        _ => {
            for i in 0..13 {
                c.dot(
                    228. + i as f32 * 6.,
                    338. - i as f32 * 17.,
                    24. + i as f32 * 4.,
                    near,
                    78,
                );
            }
            for i in 0..5 {
                let x = 224. + i as f32 * 9.;
                c.line(
                    &[
                        (x, 340.),
                        (x + (i - 2) as f32 * 29., 255. + (i * 23 % 55) as f32),
                    ],
                    3.,
                    accent,
                    210,
                );
            }
        }
    }
    for layer in 0..3 {
        let col = [far, near, sky][layer];
        for i in 0..11 {
            let x = i as f32 * 133. - 58.;
            let y = 512. + layer as f32 * 117. - ((i * 73 + layer * 37) % 153) as f32;
            if id == 2 {
                for j in 0..5 {
                    let x = x + j as f32 * 27.;
                    let y = y + (j * 47 % 96) as f32;
                    c.poly(&[(x - 41., 800.), (x, y), (x + 41., 800.)], col);
                    for k in 0..4 {
                        let y = y + k as f32 * 46.;
                        let w = 31. + k as f32 * 9.;
                        c.poly(&[(x - w, y + 95.), (x, y), (x + w, y + 95.)], col);
                    }
                }
            } else if id == 4 {
                c.poly(
                    &[
                        (x - 58., 800.),
                        (x - 45., y),
                        (x, y - 48.),
                        (x + 45., y),
                        (x + 58., 800.),
                    ],
                    col,
                );
                c.line(&[(x - 45., y), (x, y - 48.), (x + 45., y)], 3., accent, 97);
            } else {
                c.poly(&[(x - 251., 800.), (x, y), (x + 251., 800.)], col);
                if id == 3 {
                    let w = 251. * 62. / (800. - y);
                    c.poly(
                        &[
                            (x - w, y + 62.),
                            (x, y),
                            (x + w, y + 62.),
                            (x + 4., y + 40.),
                            (x - w * 0.42, y + 58.),
                        ],
                        0x9bbadb,
                    );
                }
            }
        }
    }
    if id == 6 {
        c.poly(
            &[(-66., 800.), (194., 332.), (279., 332.), (554., 800.)],
            near,
        );
        let lava = [
            (197., 332.),
            (277., 332.),
            (303., 387.),
            (273., 466.),
            (319., 538.),
            (292., 637.),
            (354., 800.),
        ];
        c.line(&lava, 11., 0xff5032, 255);
        c.line(&lava, 4., accent, 255);
    }
}
