//! Objects span both verges. In their local frame +Y is the direction
//! of travel and the origin is midway between take-off and landing lips.
use crate::{
    canvas::*,
    launcher::{GOLD, INK, PAPER},
    racing::{
        race::{GAP_CENTER, GAP_END, GAP_START, Ramp, Track, WIDTH},
        scenery::{PENCIL, mm, pencil},
        tracks::Obstacle,
    },
};

const EDGE: f32 = (GAP_END - GAP_START) * 0.5;

fn frame(c: &mut Canvas, track: &Track, ramp: Ramp) {
    let (p, dir) = track.sample(ramp.s + GAP_CENTER);
    c.t =
        c.t.pre_translate(p.x, p.y)
            .pre_rotate(dir.to_angle().to_degrees() - 90.);
}

pub(super) fn underlay(c: &mut Canvas, track: &Track, f: &Fonts) {
    let t = c.t;
    // A curved boardwalk carries the track over the surf between the two jumps.
    if let [inlet, spade] = track.ramps.as_slice()
        && inlet.over == Obstacle::Inlet
        && spade.over == Obstacle::Spade
    {
        let start = inlet.s + GAP_END;
        let span = spade.s - start;
        let count = (span / 35.).ceil() as usize;
        let ends = |i| {
            let s = start + span * i as f32 / count as f32;
            let (p, axis) = track.sample(s);
            let across = axis.perp() * (WIDTH + 14.);
            [(p - across).into(), (p + across).into()]
        };
        let mut edge = ends(0);
        for i in 1..=count {
            let next = ends(i);
            let plank = path(&[edge[0], edge[1], next[1], next[0]], true);
            c.fill(&plank, [0xffdc99, 0xf3c58b, 0xf6cf93][i % 3], 255);
            c.stroke(&plank, 2., 0x824b36, 220);
            c.line(&edge, 1., PAPER, 200);
            edge = next;
        }
    }
    for &ramp in &track.ramps {
        if ramp.over == Obstacle::Books {
            frame(c, track, ramp);
            // Both pairs are on north/south straights. Keep the titles upright.
            let north = track.sample(ramp.s).1.y < 0.;
            if north {
                c.t = c.t.pre_rotate(180.);
            }
            book(c, f, -1., if north { 2 } else { 0 });
            book(c, f, 1., if north { 3 } else { 1 });
            c.t = t;
        }
    }
}

pub(super) fn crossing(c: &mut Canvas, track: &Track, ramp: Ramp, f: &Fonts) {
    frame(c, track, ramp);
    match ramp.over {
        Obstacle::Books => {
            // The stacked page edges drop away to the rug between the books.
            c.fill(&rounded(-160., -EDGE, 320., EDGE * 2., 0.), 0x312457, 255);
            c.fill(&rounded(-160., -3., 320., 20., 0.), 0x564695, 255);
            for i in 0..4 {
                let y = -EDGE + 2. + i as f32 * 2.8;
                c.line(
                    &[(-159., y), (159., y)],
                    2.6,
                    if i % 2 == 0 { 0xe8c194 } else { PAPER },
                    255,
                );
            }
            c.poly(
                &[
                    (97., -18.),
                    (119., -18.),
                    (119., 10.),
                    (108., 4.),
                    (97., 10.),
                ],
                0xff4e55,
            );
        }
        Obstacle::Fork => fork(c),
        Obstacle::Train => train(c),
        Obstacle::Bricks => bricks(c),
        Obstacle::Pencils => {
            for (i, col) in [0xff494c, 0xffc220, 0x38aeef].into_iter().enumerate() {
                let x = [-12., 10., -18.][i];
                pencil(
                    c,
                    x,
                    i as f32 * 12. - 12.,
                    if i == 1 { 180. } else { 0. },
                    col,
                    mm(PENCIL),
                );
            }
        }
        Obstacle::Belt => belt(c, f),
        Obstacle::Inlet => inlet(c),
        Obstacle::Spade => spade(c),
        Obstacle::Chocolate => chocolate(c),
    }
    let y = EDGE + 6.;
    c.line(&[(-75., y), (75., y)], 10., INK, 255);
    for j in -6..=6 {
        let x = j as f32 * 11.;
        c.line(&[(x - 2., y - 2.), (x + 2., y + 2.)], 5., GOLD, 255);
    }
}

// The orange arrow strip is taped onto whatever was handy. The inclined
// portion stays 44 × 108 in world units to match the solid VR wedge.
pub(super) fn takeoff(c: &mut Canvas, over: Obstacle) {
    use Obstacle::*;
    c.fill(&rounded(-45., -56., 51., 112., 3.), INK, 243);
    match over {
        Inlet | Spade => {
            // Three sun-bleached planks with nail heads and grain.
            for y in [-36., 0., 36.] {
                c.fill(&rounded(-44., y - 17., 46., 34., 3.), 0xf1b867, 255);
                c.line(
                    &[(-41., y - 12.), (-21., y - 9.), (0., y - 12.)],
                    2.,
                    0xa6643b,
                    180,
                );
                for x in [-39., -3.] {
                    c.dot(x, y + 11., 2.4, INK, 212);
                }
            }
        }
        Books | Train | Bricks | Pencils => {
            // A pair of wooden school rulers, complete with scale marks.
            for side in [-1., 1.] {
                let y = side * 27.;
                c.fill(&rounded(-44., y - 26., 45., 52., 2.), GOLD, 255);
                for j in 0..9 {
                    let x = -42. + j as f32 * 5.;
                    let tick = if j % 4 == 0 { 10. } else { 5. };
                    c.line(
                        &[(x, y + side * 25.), (x, y + side * (25. - tick))],
                        1.4,
                        INK,
                        215,
                    );
                }
            }
        }
        Fork | Belt | Chocolate => {
            // Folded carton, road map or foil wrapper.
            let paper = match over {
                Fork => 0xffe497,
                Belt => 0xacd79a,
                _ => 0xeac6f6,
            };
            c.fill(&rounded(-44., -54., 46., 108., 2.), paper, 255);
            for y in [-46., 46.] {
                c.line(
                    &[(-43., y), (-25., y + 3.), (0., y - 2.)],
                    4.,
                    0x297d9a,
                    230,
                );
                c.line(&[(-43., y + 5.), (0., y + 5.)], 2., PAPER, 237);
            }
            for j in -10..=10 {
                let y = j as f32 * 5.;
                c.line(&[(0., y), (3., y + 2.)], 2., PAPER, 210);
            }
        }
    }
    for y in [-22., 22.] {
        c.fill(&rounded(-44., y - 16., 44., 32., 2.), 0xef6216, 255);
        c.line(&[(-43., y - 14.), (-1., y - 14.)], 2., GOLD, 235);
        for x in [-37., -21.] {
            c.line(&[(x, y - 10.), (x + 10., y), (x, y + 10.)], 4., PAPER, 255);
        }
    }
}

// Hardbacks with stitched borders, page blocks and matching spine decorations.
fn book(c: &mut Canvas, f: &Fonts, side: f32, edition: usize) {
    let (title, cover, spine) = [
        ("MOON", 0x314c9c, 0x27316a),
        ("REEF", 0x168b99, 0x075970),
        ("NOVA", 0x814192, 0x512563),
        ("PINES", 0x268369, 0x115044),
    ][edition];
    let t = c.t;
    c.t = t.pre_translate(0., side * (EDGE + 103.));
    c.fill(&rounded(-154., -88., 328., 208., 10.), INK, 100);
    c.fill(&rounded(-163., -94., 326., 208., 7.), spine, 255);
    c.fill(&rounded(-159., -92., 318., 202., 5.), 0xf9dda7, 255);
    for y in [103., 107.] {
        c.line(&[(-153., y), (155., y)], 1.5, 0xb88359, 255);
    }
    c.fill(&rounded(-163., -103., 326., 205., 7.), cover, 255);
    c.fill(&rounded(-163., -103., 21., 205., 6.), spine, 255);
    c.line(&[(-140., -99.), (-140., 98.)], 3., INK, 130);
    c.stroke(&rounded(-133., -94., 286., 187., 5.), 2., GOLD, 240);
    for y in [-81., -72., 72., 81.] {
        c.line(&[(-160., y), (-144., y)], 3., GOLD, 245);
    }
    c.t = c.t.pre_translate(119., 0.).pre_rotate(-90.);
    c.text(&f.serif, title, 0., 0., 31., PAPER, 2.);
    for x in [-75., 75.] {
        c.star(x, 0., 9., GOLD);
    }
    c.t = t.pre_translate(-108., side * (EDGE + 103.));
    for y in [-68., 68.] {
        c.star(0., y, 11., GOLD);
    }
    if edition.is_multiple_of(2) {
        c.dot(0., 0., 19., GOLD, 255);
        if edition == 0 {
            c.dot(8., -6., 16., cover, 255);
        } else {
            c.line(&[(-22., 10.), (22., -10.)], 6., PAPER, 255);
        }
    } else if edition == 1 {
        c.poly(&[(-18., 8.), (18., 8.), (10., 19.), (-10., 19.)], GOLD);
        c.poly(&[(-13., 4.), (4., -22.), (4., 4.)], PAPER);
    } else {
        for y in [-12., 1., 14.] {
            c.poly(&[(-17., y), (0., y - 22.), (17., y)], GOLD);
        }
    }
    c.t = t;
}

fn fork(c: &mut Canvas) {
    let t = c.t;
    for (offset, metal, shine) in [(5., INK, INK), (0., 0xa3b7cb, 0xf3ffff)] {
        c.t = t.pre_translate(offset, offset);
        c.line(&[(-123., 0.), (-38., 0.), (104., 0.)], 14., metal, 255);
        c.fill(&rounded(-140., -14., 97., 28., 14.), metal, 255);
        c.line(
            &[(-125., -7.), (-61., -7.), (-32., -3.), (80., -3.)],
            4.,
            shine,
            230,
        );
        c.poly(
            &[
                (68., -7.),
                (91., -22.),
                (108., -22.),
                (108., 22.),
                (91., 22.),
                (68., 7.),
            ],
            metal,
        );
        for y in [-19., -6., 6., 19.] {
            c.line(&[(104., y), (166., y)], 7., metal, 255);
            c.line(&[(101., y - 2.), (164., y - 2.)], 2.5, shine, 255);
        }
        c.line(&[(72., -4.), (93., -17.), (105., -17.)], 3., shine, 255);
    }
    c.t = t;
}

fn train(c: &mut Canvas) {
    // A wooden train set viewed from above, with a brass chimney and
    // magnetic couplings. The sleepers continue onto the carpet.
    for i in -11..=11 {
        c.fill(
            &rounded(i as f32 * 18. - 5., -20., 10., 40., 2.),
            0xa46b45,
            255,
        );
    }
    for y in [-13., 13.] {
        c.line(&[(-206., y), (206., y)], 5., 0xd4e0ec, 255);
    }
    c.line(&[(-117., 0.), (117., 0.)], 9., 0x15132d, 255);
    for (i, col) in [0x288cdb, 0x48cd88, 0xffc538, 0xf14e44]
        .into_iter()
        .enumerate()
    {
        let x = i as f32 * 75. - 112.5;
        for axle in [x - 20., x + 20.] {
            for y in [-19., 19.] {
                c.fill(&rounded(axle - 8., y - 5., 16., 10., 3.), 0x101423, 255);
                c.line(&[(axle - 4., y), (axle + 4., y)], 2., 0x8394aa, 255);
            }
        }
        c.fill(&rounded(x - 30., -17., 64., 37., 6.), INK, 255);
        c.fill(&rounded(x - 32., -18., 64., 35., 5.), col, 255);
        if i < 3 {
            c.fill(&rounded(x - 28., -14., 56., 26., 4.), INK, 130);
            for dx in [-17., 0., 17.] {
                c.fill(&rounded(x + dx - 7., -11., 14., 20., 3.), PAPER, 235);
            }
        } else {
            c.poly(&[(x + 31., -17.), (x + 44., 0.), (x + 31., 17.)], 0xfd5556);
            c.line(&[(x + 31., -15.), (x + 31., 15.)], 4., INK, 255);
            c.fill(&rounded(x - 32., -20., 29., 37., 4.), 0x263a59, 255);
            c.fill(&rounded(x - 28., -16., 21., 28., 3.), 0xfc7861, 255);
            c.dot(x + 18., -2., 13., GOLD, 255);
            c.dot(x + 18., -2., 8., INK, 255);
        }
        c.line(&[(x - 29., -16.), (x + 29., -16.)], 2., PAPER, 200);
    }
}

fn bricks(c: &mut Canvas) {
    // Three studs wide, like the loose bricks on the floor.
    let stud = mm(8.);
    for (i, col) in [0xf64b49, 0xf7ba26, 0x328ef7, 0x58c845, 0xff6f38]
        .into_iter()
        .enumerate()
    {
        let x = (i as f32 - 2.) * 5. * stud;
        c.fill(&rounded(x - 2.5 * stud, -16., 5. * stud, 39., 3.), INK, 235);
        c.fill(
            &rounded(x - 2.5 * stud, -18., 5. * stud - 1., 34., 3.),
            col,
            255,
        );
        for j in -2..=2 {
            for k in -1..=1 {
                let u = x + j as f32 * stud;
                let v = k as f32 * stud - 1.;
                c.dot(u, v + 1.5, 4.6, INK, 115);
                c.dot(u, v, 4., col, 255);
                c.line(&[(u - 3., v - 1.), (u, v - 3.)], 1.6, PAPER, 210);
            }
        }
    }
}

fn belt(c: &mut Canvas, f: &Fonts) {
    // The loose strap twists edge-on across the road, then widens into
    // the tongue and red release button on the far side.
    c.poly(
        &[
            (-261., -35.),
            (-105., -19.),
            (149., -19.),
            (149., 20.),
            (-105., 20.),
            (-261., 35.),
        ],
        0x101827,
    );
    for i in -4..=4 {
        let y = i as f32 * 3.8;
        c.line(
            &[(-258., y * 1.8), (-105., y), (142., y)],
            1.7,
            0x4a5970,
            217,
        );
    }
    for i in -20..=10 {
        let x = i as f32 * 12.;
        let y = 14. + (-105. - x).max(0.) * 0.1;
        for side in [-1., 1.] {
            c.line(&[(x, y * side), (x + 5., y * side)], 1.6, 0xcad1d5, 191);
        }
    }
    c.fill(&rounded(99., -31., 68., 62., 8.), 0xcedaeb, 255);
    c.fill(&rounded(108., -23., 24., 46., 3.), 0x25364d, 255);
    c.fill(&rounded(140., -41., 91., 90., 13.), INK, 255);
    c.fill(&rounded(146., -36., 79., 74., 9.), 0x4c5972, 255);
    c.fill(&rounded(154., -26., 63., 56., 6.), 0xa42232, 255);
    c.fill(&rounded(154., -30., 63., 51., 6.), 0xff493a, 255);
    c.text(&f.sans, "PRESS", 185., -4., 16., PAPER, 0.4);
}

fn chocolate(c: &mut Canvas) {
    c.fill(&rounded(-142., -15., 282., 40., 5.), 0x582b36, 170);
    c.fill(&rounded(-137., -19., 272., 38., 3.), 0x55232b, 255);
    for i in 0..5 {
        let x = i as f32 * 35. - 134.;
        c.fill(&rounded(x, -17., 33., 33., 3.), 0x9a5032, 255);
        c.fill(&rounded(x + 4., -13., 24., 24., 3.), 0x763529, 255);
        c.line(
            &[(x + 2., 10.), (x + 2., -15.), (x + 29., -15.)],
            2.6,
            0xde9466,
            255,
        );
        c.star(x + 16., -1., 8., 0xb96439);
    }
    c.poly(
        &[
            (18., -22.),
            (84., -24.),
            (84., 22.),
            (21., 26.),
            (32., 9.),
            (17., 2.),
            (30., -9.),
        ],
        0xc7d5f1,
    );
    c.poly(&[(18., -22.), (52., -9.), (31., -8.)], PAPER);
    c.fill(&rounded(45., -24., 96., 48., 2.), 0xbd2150, 255);
    c.line(&[(49., -18.), (135., -18.)], 4., 0xff6681, 255);
    c.line(&[(55., -22.), (55., 22.)], 7., GOLD, 255);
    c.star(94., 0., 19., GOLD);
    for i in 0..5 {
        let y = i as f32 * 10. - 20.;
        c.line(&[(132., y), (151., y)], 6., 0xe95760, 255);
    }
}

fn inlet(c: &mut Canvas) {
    // Widen towards the sea along the lower edge of Beach Break.
    // The other end is a tide pool with rocks and a ring of wet sand.
    for (extra, col) in [
        (15., 0xbe8658),
        (10., 0xffebbc),
        (5., 0xe8ffff),
        (0., 0x62e5d8),
    ] {
        c.dot(-154., -13., 56. + extra, col, 255);
        let w = EDGE + extra * 0.18;
        c.poly(
            &[
                (-154., -47. - extra),
                (-81., -w),
                (82., -w),
                (82., w),
                (-81., w),
                (-154., 32. + extra),
            ],
            col,
        );
    }
    c.dot(-156., -15., 43., 0x1198be, 255);
    c.poly(
        &[
            (79., -EDGE),
            (96., -24.),
            (132., -22.),
            (119., 14.),
            (128., 51.),
            (99., 38.),
            (79., EDGE),
        ],
        0x62e5d8,
    );
    c.line(
        &[(115., -5.), (144., 6.), (167., 28.), (171., 57.)],
        36.,
        0x22bccc,
        255,
    );
    c.line(
        &[
            (-155., -15.),
            (-124., 0.),
            (107., 0.),
            (133., 7.),
            (151., 24.),
        ],
        26.,
        0x1198be,
        255,
    );
    for i in -9..=9 {
        let x = i as f32 * 17.;
        let y = (x * 0.26).sin() * 8.;
        c.line(
            &[(x - 6., y + 3.), (x, y), (x + 6., y + 3.)],
            2.4,
            PAPER,
            225,
        );
    }
    for (x, y, r) in [
        (-201., 8., 14.),
        (-187., 20., 8.),
        (-95., -31., 11.),
        (118., 53., 10.),
        (126., 61., 6.),
    ] {
        c.dot(x + 3., y + 4., r, INK, 90);
        c.dot(x, y, r, 0x6d6480, 255);
        c.dot(x - 2., y - 3., r * 0.65, 0xada1a2, 255);
    }
}

fn spade(c: &mut Canvas) {
    c.line(&[(-109., 6.), (139., 6.)], 31., INK, 78);
    c.line(&[(-109., 0.), (132., 0.)], 28., 0xcf6a1c, 255);
    c.line(&[(-109., -4.), (132., -4.)], 23., 0xffac26, 255);
    c.line(&[(-110., -10.), (132., -10.)], 4., 0xffee85, 255);
    let grip = path(
        &[
            (-181., -39.),
            (-152., -39.),
            (-108., 0.),
            (-152., 39.),
            (-181., 39.),
        ],
        true,
    );
    c.stroke(&grip, 18., 0x9f253b, 255);
    c.stroke(&grip, 12., 0xfa434a, 255);
    c.poly(
        &[
            (99., -13.),
            (137., -56.),
            (214., -50.),
            (226., 0.),
            (214., 50.),
            (137., 56.),
            (99., 13.),
        ],
        0x0b60a1,
    );
    c.poly(
        &[
            (103., -8.),
            (141., -50.),
            (211., -44.),
            (219., 0.),
            (211., 44.),
            (141., 50.),
            (103., 8.),
        ],
        0x26bdeb,
    );
    c.line(
        &[(133., -27.), (146., -42.), (199., -37.)],
        5.,
        0xacf4ff,
        255,
    );
    for y in [-17., 0., 17.] {
        c.line(&[(141., y), (200., y)], 5., 0x1985bc, 255);
    }
}
