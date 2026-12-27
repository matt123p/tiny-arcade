//! Small objects in the unused end of the road-marking atlas.
use super::*;
use crate::racing::{
    race::{GAP_CENTER, Track, WIDTH},
    tracks::Obstacle,
};

const COUNT: usize = 5;
fn slot(index: usize) -> f32 {
    795. + index as f32 * 90.
}

pub struct Prop {
    pos: Vec2,
    angle: f32,
    scale: f32,
    radius: f32,
    index: usize,
}

// Physical width in mm, width of the artwork in atlas pixels and
// clearance around its centre in atlas pixels (including the shadow).
fn dimensions(location: Location, index: usize) -> (f32, f32) {
    use Location::*;
    let (width, pixels, radius) = match (location, index) {
        (Desktop, 0 | 1) | (Blackboard, 0) => (PENCIL, 80., 41.),
        (Desktop, 2) => (76., 52., 41.), // sticky note
        (Desktop, _) => (KEY, 46., 37.),
        (Dining, 0) => (COOKIE, 52., 31.),
        (Dining, 1) => (88., 52., 31.),
        (Dining, 2) => (100., 51., 40.),
        (Dining, _) => (MUG, 50., 39.), // cup excluding handle
        (Bedroom, 0..=2) => (STUD, 22., if index == 0 { 51. } else { 44. }),
        (Bedroom, _) => (16., 49., 38.),
        (Snooker, 4) => (24., 38., 31.),
        (Snooker, _) => (BALL, 48., 29.),
        (Vinyl, 0) => (178., 62., 36.), // 7 inch single
        (Vinyl, 1) => (38., 48., 29.),  // spindle adapter
        (Vinyl, 2) => (58., 39., 40.),
        (Vinyl, _) => (101., 69., 45.),
        (Backseat, 0 | 1) => (BUCKLE, 46., 42.),
        (Backseat, 2) => (SHADES, 68., 39.),
        (Backseat, _) => (24., 54., 32.),  // spare toy wheels
        (Beach, 0 | 1) => (90., 62., 37.), // cocktail umbrellas
        (Beach, 2 | 3) => (STARFISH, 68., 35.),
        (Beach, _) => (86., 74., 38.),
        (Blackboard, 1 | 2) => (52., 60., 34.),
        (Blackboard, 3) => (115., 64., 39.),
        (Blackboard, _) => (135., 64., 41.),
        (Candy, 0 | 1) => (SWEET, 76., 42.),
        (Candy, 2) => (78., 64., 43.),
        (Candy, _) => (84., 58., 33.),
        (Space, 0 | 1) => (85., 48., 39.), // model planets
        (Space, 2) => (43., 54., 32.),
        (Space, 3) => (70., 50., 41.),
        (Space, _) => (88., 74., 41.),
    };
    let scale = mm(width) / pixels;
    (scale, scale * radius)
}

impl Prop {
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    pub(in crate::racing) fn placement(&self) -> (usize, Vec2, Vec2) {
        (
            self.index,
            self.pos,
            Vec2::from_angle(self.angle) * self.scale,
        )
    }

    pub fn draw(&self, scene: &mut Scene, y: f32) {
        scene.circuit_sprite(
            self.pos,
            Vec2::from_angle(self.angle) * self.scale,
            vec2(slot(self.index), y),
            vec2(88., 76.),
        );
    }
}

// Keep loose objects off the fixed artwork, including the animated parts.
// Bounds use the same board coordinates as the landmark centres.
fn overlaps_landmark(location: Location, pos: Vec2, radius: f32) -> bool {
    use Location::*;
    let scale = location.scale();
    let p = pos / scale;
    let r = radius / scale;
    let near = |x, y, w, h| {
        let d = (p - vec2(x, y)).abs() - vec2(w, h);
        d.max(Vec2::ZERO).length_squared() < r * r
    };
    match location {
        Desktop => near(570., 400., 177., 145.) || near(1005., 640., 53., 56.),
        Dining => {
            near(486., 350., 107., 75.)
                || near(770., 344., 36., 28.)
                || near(590., 675., 77., 36.)
                || near(76., 143., 16., 16.)
                || near(1123., 686., 16., 16.)
        }
        Bedroom => {
            near(314., 395., 110., 137.)
                || near(900., 356., 72., 73.)
                || near(630., 650., 140., 154.)
        }
        Snooker => {
            near(622., 404., 302., 112.)
                || near(577., 263., 386., 34.)
                || POCKET_X
                    .iter()
                    .any(|&x| POCKET_Y.iter().any(|&y| near(x, y, 30., 30.)))
        }
        Vinyl => near(592., 471., 138., 98.) || SPEAKERS.iter().any(|&x| near(x, 446., 62., 102.)),
        Backseat => {
            near(614., 361., 112., 107.)
                || near(938., 216., 44., 30.)
                || near(449., 379., 42., 55.)
                || near(896., 464., 42., 55.)
        }
        Beach => near(650., 394., 208., 124.) || near(867., 384., 31., 25.),
        Blackboard => {
            near(579., 332., 247., 79.) || near(909., 413., 8., 45.) || near(580., 632., 75., 55.)
        }
        Candy => SWEETS.iter().any(|&(x, y)| near(x, y, 18., 18.)),
        Space => near(512., 333., 121., 94.) || near(346., 441., 43., 56.),
    }
}

// Seed independently of the opponents so the landmarks stay put on retries.
pub fn scatter(track: &Track) -> Vec<Prop> {
    let mut rng = fastrand::Rng::with_seed(410 + track.location as u64);
    let mut props: Vec<Prop> = Vec::new();
    let table = vec2(1200., 800.) * track.location.scale();
    // The jump scenery extends past the rails. Reserve each object's full
    // footprint in its own orientation, including the covers of both books.
    let jumps: Vec<_> = track
        .ramps
        .iter()
        .map(|ramp| {
            let (p, dir) = track.sample(ramp.s + GAP_CENTER);
            let half = match ramp.over {
                Obstacle::Books => vec2(244., 177.),
                Obstacle::Inlet => vec2(122., 230.),
                Obstacle::Belt => vec2(52., 265.),
                Obstacle::Spade => vec2(62., 228.),
                Obstacle::Train => vec2(28., 210.),
                _ => vec2(28., 170.),
            };
            (p, dir, half)
        })
        .collect();
    // Start beside the road. On crowded tables, make a second pass
    // through the remaining gaps with the two smallest objects.
    let mut compact = [0, 1, 2, 3, 4];
    compact.sort_by(|&a, &b| {
        dimensions(track.location, a)
            .1
            .total_cmp(&dimensions(track.location, b).1)
    });
    for band in 0..20 {
        let side = if band % 2 == 0 { -1. } else { 1. };
        let offset = 30. + ((band % 10) / 2) as f32 * 82.;
        if props.len() as f32 >= track.length / 60. {
            break;
        }
        let mut s = 0.;
        let mut choices = [0, 1, 2, 3, 4];
        while s < track.length {
            rng.shuffle(&mut choices);
            for index in choices {
                let (p, dir) = track.sample(s);
                s += if band < 10 {
                    74. + rng.f32() * 55.
                } else {
                    35. + rng.f32() * 22.
                };
                let index = if band < 10 { index } else { compact[index % 2] };
                let (scale, radius) = dimensions(track.location, index);
                let pos = p + dir.perp() * side * (WIDTH + radius + offset + rng.f32() * 54.);
                if pos.min(table - pos).min_element() < radius
                    || overlaps_landmark(track.location, pos, radius)
                    || jumps.iter().any(|&(p, dir, half)| {
                        let d = vec2(dir.dot(pos - p), dir.perp_dot(pos - p)).abs() - half;
                        d.max(Vec2::ZERO).length_squared() < radius * radius
                    })
                    || track
                        .path
                        .iter()
                        .any(|v| v.distance_squared(pos) < (WIDTH + radius + 26.).powi(2))
                    || track.hazards.iter().any(|h| {
                        matches!(h.kind, crate::racing::hazards::Kind::Area(_))
                            && (h.pos + h.dir * 128.).distance_squared(pos) < (radius + 76.).powi(2)
                    })
                    || props.iter().any(|other| {
                        other.pos.distance_squared(pos) < (radius + other.radius).powi(2)
                    })
                {
                    continue;
                }
                props.push(Prop {
                    pos,
                    index,
                    scale,
                    radius,
                    angle: rng.f32() * 1.7 - 0.85,
                });
            }
        }
    }
    props
}

pub fn paint(c: &mut Canvas, f: &Fonts, location: Location, y: f32) {
    let base = c.t;
    for i in 0..COUNT {
        c.t = base.pre_translate(slot(i), y);
        object(c, f, location, i);
    }
    c.t = base;
}

fn tile(c: &mut Canvas, w: f32, h: f32, color: u32) {
    c.fill(&rounded(3. - w / 2., 5. - h / 2., w, h, 5.), INK, 84);
    let face = rounded(-w / 2., -h / 2., w, h, 5.);
    c.fill(&face, color, 255);
    c.stroke(&face, 2., PAPER, 135);
}
fn disk(c: &mut Canvas, r: f32, color: u32) {
    c.dot(3., 5., r, INK, 88);
    c.dot(0., 0., r, color, 255);
    rim(c, 0., 0., r - 1., 2., PAPER, 118);
}

fn object(c: &mut Canvas, f: &Fonts, location: Location, i: usize) {
    use Location::*;
    let col = [0xff5756, 0x38afea, GOLD, 0x63d69d, 0xd689ff][i];
    match (location, i) {
        (Desktop, 0 | 1) | (Blackboard, 0) => {
            pencil(c, 0., 0., 0., col, 80.);
        }
        (Desktop, 2) => {
            tile(c, 52., 52., 0xffe874);
            for y in [-10., 0., 10.] {
                c.line(&[(-16., y), (12. - y, y - 2.)], 2., INK, 150);
            }
            c.poly(&[(9., 26.), (26., 9.), (9., 9.)], PAPER);
        }
        (Desktop, _) => {
            tile(c, 46., 46., 0x374665);
            c.fill(&rounded(-19., -21., 38., 36., 6.), 0x657395, 255);
            c.text(
                &f.sans,
                if i == 3 { "W" } else { "A" },
                0.,
                -3.,
                23.,
                PAPER,
                0.,
            );
        }
        (Dining, 0 | 1) => {
            disk(c, 26., if i == 0 { 0xe59b53 } else { PAPER });
            if i == 0 {
                for (x, y) in [
                    (-12., -9.),
                    (5., -13.),
                    (15., 2.),
                    (-3., 4.),
                    (-14., 9.),
                    (6., 15.),
                ] {
                    c.dot(x, y, 3.6, 0x753732, 255);
                }
            } else {
                c.dot(-3., 1., 14., 0xffa51a, 255);
                c.dot(-6., -4., 5., GOLD, 255);
            }
        }
        (Dining, 2) => {
            tile(c, 51., 51., 0xcf7536);
            c.fill(&rounded(-21., -21., 42., 42., 6.), 0xffd28a, 255);
            c.fill(&rounded(-11., -8., 22., 16., 4.), GOLD, 255);
        }
        (Dining, _) => {
            rim(c, 25., 0., 10., 6., col, 255);
            disk(c, 25., col);
            c.dot(0., 0., 20., 0x582830, 255);
            rim(c, 0., 0., 18., 2., 0xc67847, 255);
            c.dot(-9., -7., 3., PAPER, 125);
        }
        (Bedroom, 0..=2) => brick(c, 0., 0., 0., col, if i == 0 { 3 } else { 2 }),
        (Bedroom, _) => {
            tile(c, 49., 49., if i == 3 { PAPER } else { 0xfd5460 });
            for (x, y) in [(-13., -13.), (13., 13.), (-13., 13.), (13., -13.), (0., 0.)]
                .into_iter()
                .take(i + 1)
            {
                c.dot(x, y, 4.5, INK, 255);
            }
        }
        (Snooker, 4) => {
            tile(c, 38., 38., 0x2885d3);
            c.dot(0., 0., 13., 0x89bde5, 255);
            c.dot(0., 0., 9., 0x356096, 255);
        }
        (Snooker, _) => {
            disk(c, 24., if i == 3 { INK } else { col });
            c.dot(0., 0., 12., PAPER, 255);
            c.text(&f.sans, ["3", "2", "1", "8"][i], 0., 0., 16., INK, 0.);
            c.dot(-12., -13., 5., PAPER, 158);
        }
        (Vinyl, 0) => {
            disk(c, 31., 0x151426);
            for r in [16., 21., 26.] {
                rim(c, 0., 0., r, 1., PAPER, 64);
            }
            c.dot(0., 0., 12., col, 255);
            c.dot(0., 0., 3., PAPER, 255);
        }
        (Vinyl, 1) => {
            disk(c, 24., GOLD);
            for i in 0..3 {
                let p = Vec2::from_angle(i as f32 * TAU / 3.) * 14.;
                c.dot(p.x, p.y, 7., INK, 255);
            }
            c.dot(0., 0., 5., INK, 255);
        }
        (Vinyl, 2) => {
            tile(c, 39., 60., INK);
            for (y, r) in [(-15., 9.), (11., 15.)] {
                rim(c, 0., y, r, 2., GOLD, 255);
                c.dot(0., y, r / 2., 0x637291, 255);
            }
        }
        (Vinyl, _) => {
            tile(c, 69., 44., INK);
            c.fill(&rounded(-30., -17., 60., 27., 3.), col, 255);
            for x in [-15., 15.] {
                c.dot(x, 0., 8., INK, 255);
                c.dot(x, 0., 4., PAPER, 255);
            }
            c.line(&[(-19., 16.), (19., 16.)], 5., 0x64758c, 255);
        }
        (Backseat, 0 | 1) => {
            tile(c, 46., 58., INK);
            c.fill(&rounded(-18., -22., 36., 26., 3.), 0xf34939, 255);
            c.text(&f.sans, "PRESS", 0., -10., 10., PAPER, 0.);
            c.line(&[(-13., 15.), (13., 15.)], 5., 0x818ea0, 255);
        }
        (Backseat, 2) => {
            c.line(&[(-31., -10.), (31., -10.)], 6., GOLD, 255);
            for x in [-17., 17.] {
                c.dot(x, 1., 17., GOLD, 255);
                c.dot(x, 1., 14., INK, 255);
                c.line(&[(x - 8., 4.), (x, -6.)], 4., PAPER, 110);
            }
        }
        (Backseat, _) => {
            disk(c, 27., INK);
            c.dot(0., 0., 17., 0xb5c3d3, 255);
            for j in 0..5 {
                let v = Vec2::from_angle(TAU * j as f32 / 5.) * 10.;
                c.dot(v.x, v.y, 4., INK, 255);
            }
            c.dot(0., 0., 4., col, 255);
        }
        (Beach, 0 | 1) => {
            disk(c, 31., PAPER);
            for j in 0..8 {
                let a = Vec2::from_angle(j as f32 * TAU / 8.) * 31.;
                let b = a.rotate(Vec2::from_angle(TAU / 8.));
                c.poly(
                    &[(0., 0.), (a.x, a.y), (b.x, b.y)],
                    if j % 2 == 0 { col } else { PAPER },
                );
            }
            c.dot(0., 0., 5., GOLD, 255);
        }
        (Beach, 2 | 3) => {
            for j in 0..5 {
                let a = Vec2::from_angle(j as f32 * TAU / 5.);
                let b = a.perp() * 11.;
                c.poly(
                    &[(b.x, b.y), (a.x * 34., a.y * 34.), (-b.x, -b.y)],
                    0xf36e4d,
                );
                c.dot(a.x * 16., a.y * 16., 2., PAPER, 180);
            }
            c.dot(0., 0., 10., 0xff9757, 255);
        }
        (Beach, _) => {
            for j in 0..7 {
                let a = Vec2::from_angle(j as f32 * TAU / 7.);
                let b = a * 17. + a.perp() * 10.;
                c.poly(&[(0., 0.), (b.x, b.y), (a.x * 37., a.y * 37.)], 0x18935a);
                c.poly(
                    &[
                        (0., 0.),
                        (a.x * 37., a.y * 37.),
                        (a.x * 34. - b.x, a.y * 34. - b.y),
                    ],
                    0x63c64e,
                );
            }
            c.dot(0., 0., 6., 0xa86c42, 255);
        }
        (Blackboard, 1 | 2) => c.text(
            &f.serif,
            if i == 1 { "2 + 2" } else { "x²" },
            0.,
            0.,
            25.,
            PAPER,
            1.,
        ),
        (Blackboard, 3) => {
            tile(c, 64., 29., 0xdf975a);
            c.fill(&rounded(-27., -10., 54., 20., 3.), 0x845339, 255);
        }
        (Blackboard, _) => {
            c.line(
                &[(-28., -22.), (-28., 22.), (28., 22.), (-28., -22.)],
                8.,
                GOLD,
                245,
            );
            for j in 0..9 {
                let x = j as f32 * 5. - 22.;
                c.line(&[(x, 22.), (x, 26.)], 1., INK, 200);
            }
        }
        (Candy, 0 | 1) => {
            for side in [-1., 1.] {
                c.poly(&[(0., 0.), (side * 38., -17.), (side * 38., 17.)], col);
            }
            disk(c, 21., col);
            for x in [-9., 3.] {
                c.line(&[(x, -15.), (x + 6., 15.)], 6., PAPER, 215);
            }
        }
        (Candy, 2) => {
            tile(c, 64., 41., 0x793838);
            for x in [-20., 0., 20.] {
                for y in [-9., 9.] {
                    c.fill(&rounded(x - 9., y - 8., 17., 15., 3.), 0xb46445, 255);
                    c.line(&[(x - 6., y - 5.), (x + 5., y - 5.)], 2., GOLD, 115);
                }
            }
        }
        (Candy, _) => {
            rim(c, 2., 4., 19., 19., INK, 75);
            rim(c, 0., 0., 19., 20., 0xe0924c, 255);
            rim(c, 0., -2., 19., 16., col, 255);
            for j in 0..12 {
                let a = Vec2::from_angle(j as f32 * TAU / 12.) * 19.;
                c.line(
                    &[(a.x - 2., a.y), (a.x + 2., a.y - 4.)],
                    3.,
                    if j % 2 == 0 { GOLD } else { PAPER },
                    255,
                );
            }
        }
        (Space, 0 | 1) => {
            disk(c, 24., col);
            c.dot(-8., -6., 7., INK, 65);
            c.dot(9., 10., 5., INK, 70);
            c.line(&[(-36., 10.), (-10., 7.), (34., -10.)], 5., GOLD, 238);
        }
        (Space, 2) => {
            disk(c, 27., 0x727798);
            for (x, y, r) in [(-9., -8., 10.), (12., -3., 6.), (3., 13., 8.)] {
                c.dot(x, y + 2., r, PAPER, 80);
                c.dot(x, y, r, INK, 105);
            }
        }
        (Space, 3) => {
            c.poly(&[(-17., -8.), (-40., 0.), (-17., 8.)], GOLD);
            c.poly(&[(-22., -23.), (17., 0.), (-22., 23.)], 0xef5552);
            c.fill(&rounded(-21., -11., 49., 22., 11.), PAPER, 255);
            c.dot(10., 0., 8., INK, 255);
            c.dot(10., 0., 6., 0x59d6fa, 255);
        }
        (Space, _) => {
            for x in [-37., 13.] {
                c.fill(&rounded(x, -14., 24., 28., 2.), 0x3b73cf, 255);
                for j in 0..4 {
                    let a = x + 3. + 6. * j as f32;
                    c.line(&[(a, -14.), (a, 14.)], 1., PAPER, 185);
                }
                c.line(&[(x, 0.), (x + 24., 0.)], 1., PAPER, 185);
            }
            tile(c, 26., 36., GOLD);
            c.dot(0., 0., 9., PAPER, 255);
            c.dot(0., 0., 5., INK, 255);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::racing::{
        TRACKS,
        race::{RACERS, Race},
    };

    #[test]
    fn loose_and_fixed_stationery_use_the_same_toy_scale() {
        for location in [Location::Desktop, Location::Blackboard] {
            let (scale, _) = dimensions(location, 0);
            assert!((80. * scale / TOY_LENGTH - 175. / 30.).abs() < 0.001);
        }
        let (cap, _) = dimensions(Location::Desktop, 3);
        let key = landmark(Location::Desktop, KEY, 17.);
        assert!((cap * 46. - key * 17. * Location::Desktop.scale()).abs() < 0.001);
    }

    #[test]
    fn scenery_fits_beside_the_road_at_full_size() {
        for id in 0..TRACKS.len() {
            let track = Race::new(id, 1, [0; RACERS], 0).track;
            let table = vec2(1200., 800.) * track.location.scale();
            for (i, prop) in track.props.iter().enumerate() {
                assert!(prop.pos.min(table - prop.pos).min_element() >= prop.radius);
                assert!(
                    track
                        .path
                        .iter()
                        .all(|&v| v.distance(prop.pos) >= WIDTH + prop.radius)
                );
                assert!(
                    track.props[..i]
                        .iter()
                        .all(|other| other.pos.distance(prop.pos) >= other.radius + prop.radius)
                );
            }
        }
    }
}
