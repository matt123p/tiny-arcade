//! Each entry occupies one sprite in the road-marking atlas. Coordinates are
//! on the 1200 × 800 board, dimensions are relative to the 30 mm cars.
use super::*;
use Item::*;

#[derive(Clone, Copy, Debug)]
pub(in crate::racing) enum Item {
    Pencil(u32),
    Note(Sketch),
    Cookie,
    Toast,
    Egg,
    Brick(u32, usize),
    Die,
    CueChalk,
    Single,
    Adapter,
    Tape(u32),
    Ticket,
    Starfish,
    Grass,
    Eraser,
    Square,
    Sweet(u32),
    Chocolate,
    Doughnut(u32),
    Rock,
    Satellite,
}

#[derive(Clone, Copy, Debug)]
pub(in crate::racing) enum Sketch {
    Start,
    Turn,
    Jump,
    Trophy,
}

type Group = (Item, &'static [(f32, f32, f32)]);

fn groups(location: Location) -> &'static [Group] {
    use Location::*;
    use Sketch::*;
    match location {
        Desktop => &[
            (Note(Start), &[(542., 85., -6.)]),
            (Note(Turn), &[(971., 266., 9.)]),
            (Note(Trophy), &[(235., 432., -12.)]),
            (Sweet(0xff5c65), &[(825., 713., -20.), (858., 740., 18.)]),
            (Pencil(0x38afea), &[(1115., 648., 77.)]),
        ],
        // Egg and toast share a plate. The biscuits sit by the ants.
        Dining => &[
            (Note(Jump), &[(812., 476., -12.)]),
            (Toast, &[(123., 180., -13.)]),
            (Egg, &[(190., 156., 10.)]),
            (
                Cookie,
                &[(561., 669., 9.), (597., 688., -8.), (600., 646., 34.)],
            ),
        ],
        Bedroom => &[
            (Note(Jump), &[(611., 411., 9.)]),
            (
                Brick(0xff5756, 3),
                &[(840., 517., 10.), (884., 546., -8.), (363., 530., -19.)],
            ),
            (
                Brick(0x38afea, 2),
                &[(866., 524., 32.), (848., 553., 0.), (384., 550., 8.)],
            ),
            (Brick(GOLD, 2), &[(890., 512., -15.), (355., 557., 23.)]),
            (Die, &[(951., 391., 24.), (970., 402., -5.)]),
        ],
        // The rack and seven other balls already make a complete set.
        Snooker => &[(CueChalk, &[(231., 323., -12.)])],
        Vinyl => &[
            (Note(Turn), &[(695., 225., -6.)]),
            (Single, &[(1008., 157., 0.), (230., 254., 0.)]),
            (Adapter, &[(689., 289., 14.)]),
            (Tape(0x63d69d), &[(730., 526., 12.)]),
            (Tape(0xd689ff), &[(706., 449., -8.)]),
        ],
        Backseat => &[
            (Ticket, &[(251., 457., -17.), (321., 477., 7.)]),
            (Sweet(0xff796a), &[(995., 556., -15.), (1017., 526., 40.)]),
            (Sweet(0x58deda), &[(1031., 565., 14.)]),
        ],
        Beach => &[
            (
                Starfish,
                &[(104., 407., 23.), (188., 450., -12.), (474., 754., 19.)],
            ),
            (
                Grass,
                &[
                    (1021., 85., 14.),
                    (1068., 109., -14.),
                    (1110., 74., 35.),
                    (1121., 665., 8.),
                ],
            ),
        ],
        Blackboard => &[
            (Eraser, &[(735., 679., -9.)]),
            (Square, &[(403., 583., 7.)]),
        ],
        Candy => &[
            (
                Sweet(0xff5756),
                &[
                    (502., 441., 34.),
                    (330., 226., -7.),
                    (664., 444., 26.),
                    (1013., 403., 64.),
                ],
            ),
            (
                Sweet(0x38afea),
                &[(532., 406., -22.), (609., 435., 19.), (362., 248., -12.)],
            ),
            (Chocolate, &[(653., 361., -10.), (731., 355., 7.)]),
            (Doughnut(0x63d69d), &[(115., 580., -5.)]),
            (Doughnut(0xd689ff), &[(190., 565., 11.)]),
        ],
        Space => &[
            (
                Rock,
                &[
                    (671., 377., 0.),
                    (695., 359., -32.),
                    (721., 351., 64.),
                    (742., 328., 15.),
                ],
            ),
            (Satellite, &[(665., 631., 19.), (973., 98., -32.)]),
        ],
    }
}

impl Item {
    // Physical width, sprite width and clearance radius including shadow.
    fn dimensions(self) -> (f32, f32, f32) {
        match self {
            Pencil(_) => (PENCIL, 80., 41.),
            Note(_) => (96., 60., 46.),
            Cookie => (COOKIE, 52., 31.),
            Egg => (88., 52., 31.),
            Toast => (100., 51., 40.),
            Brick(_, n) => (STUD, 22., if n == 3 { 51. } else { 44. }),
            Die => (16., 49., 38.),
            CueChalk => (24., 38., 31.),
            Single => (178., 62., 36.),
            Adapter => (38., 48., 29.),
            Tape(_) => (101., 69., 45.),
            Ticket => (112., 72., 43.),
            Starfish => (STARFISH, 68., 35.),
            Grass => (86., 74., 38.),
            Eraser => (115., 64., 39.),
            Square => (135., 64., 41.),
            Sweet(_) => (SWEET, 76., 42.),
            Chocolate => (78., 64., 43.),
            Doughnut(_) => (84., 58., 33.),
            Rock => (43., 54., 32.),
            Satellite => (88., 74., 41.),
        }
    }
}

fn slot(index: usize) -> f32 {
    795. + index as f32 * 90.
}

pub(in crate::racing) fn placements(
    location: Location,
) -> impl Iterator<Item = (usize, Item, Vec2, Vec2)> {
    groups(location)
        .iter()
        .enumerate()
        .flat_map(move |(index, &(item, places))| {
            let (width, pixels, _) = item.dimensions();
            let scale = mm(width) / pixels;
            places.iter().map(move |&(x, y, angle)| {
                (
                    index,
                    item,
                    vec2(x, y) * location.scale(),
                    Vec2::from_angle(angle.to_radians()) * scale,
                )
            })
        })
}

pub fn draw(scene: &mut Scene, location: Location, y: f32) {
    for (index, _, pos, axis) in placements(location) {
        scene.circuit_sprite(pos, axis, vec2(slot(index), y), vec2(88., 76.));
    }
}

pub fn paint(c: &mut Canvas, f: &Fonts, location: Location, y: f32) {
    let base = c.t;
    for (i, &(item, _)) in groups(location).iter().enumerate() {
        c.t = base.pre_translate(slot(i), y);
        object(c, f, item);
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

fn object(c: &mut Canvas, f: &Fonts, item: Item) {
    match item {
        Pencil(col) => {
            pencil(c, 0., 0., 0., col, 80.);
        }
        Note(sketch) => {
            let (paper, caption) = match sketch {
                Sketch::Start => (0xffed74, "GO!"),
                Sketch::Turn => (0xffabc5, "EASY!"),
                Sketch::Jump => (0xffec78, "JUMP!"),
                Sketch::Trophy => (0x9cf2cc, "WIN!"),
            };
            // Light adhesive band, felt-tip sketch and a lifted corner.
            tile(c, 60., 60., paper);
            c.line(&[(-26., -25.), (26., -25.)], 7., PAPER, 74);
            c.poly(&[(20., 30.), (30., 20.), (20., 20.)], PAPER);
            c.line(&[(20., 30.), (20., 20.), (30., 20.)], 1., INK, 88);
            let t = c.t;
            c.t = t.pre_translate(0., -7.);
            match sketch {
                Sketch::Start => doodles::flag(c, INK),
                Sketch::Turn => doodles::turn(c, INK),
                Sketch::Jump => {
                    c.t = c.t.pre_rotate(-23.);
                    doodles::racer(c, INK, 0xe64b35);
                }
                Sketch::Trophy => doodles::cup(c, INK),
            }
            c.t = t.pre_translate(-2., 14.).pre_rotate(-4.);
            c.text(&f.sans, caption, 0., 0., 13., INK, 0.35);
            c.t = t;
        }
        Cookie | Egg => {
            let biscuit = matches!(item, Cookie);
            disk(c, 26., if biscuit { 0xe59b53 } else { PAPER });
            if biscuit {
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
        Toast => {
            tile(c, 51., 51., 0xcf7536);
            c.fill(&rounded(-21., -21., 42., 42., 6.), 0xffd28a, 255);
            c.fill(&rounded(-11., -8., 22., 16., 4.), GOLD, 255);
        }
        Brick(col, n) => brick(c, 0., 0., 0., col, n as i32),
        Die => {
            tile(c, 49., 49., PAPER);
            for (x, y) in [(-13., -13.), (13., 13.), (-13., 13.), (13., -13.), (0., 0.)] {
                c.dot(x, y, 4.5, INK, 255);
            }
        }
        CueChalk => {
            tile(c, 38., 38., 0x2885d3);
            c.dot(0., 0., 13., 0x89bde5, 255);
            c.dot(0., 0., 9., 0x356096, 255);
        }
        Single => {
            disk(c, 31., 0x151426);
            for r in [16., 21., 26.] {
                rim(c, 0., 0., r, 1., PAPER, 64);
            }
            c.dot(0., 0., 12., 0xff5756, 255);
            c.dot(0., 0., 3., PAPER, 255);
        }
        Adapter => {
            disk(c, 24., GOLD);
            for i in 0..3 {
                let p = Vec2::from_angle(i as f32 * TAU / 3.) * 14.;
                c.dot(p.x, p.y, 7., INK, 255);
            }
            c.dot(0., 0., 5., INK, 255);
        }
        Tape(col) => {
            tile(c, 69., 44., INK);
            c.fill(&rounded(-30., -17., 60., 27., 3.), col, 255);
            for x in [-15., 15.] {
                c.dot(x, 0., 8., INK, 255);
                c.dot(x, 0., 4., PAPER, 255);
            }
            c.line(&[(-19., 16.), (19., 16.)], 5., 0x64758c, 255);
        }
        Ticket => {
            tile(c, 72., 37., 0xffdf94);
            c.fill(&rounded(-34., -17., 68., 8., 3.), 0xf45b42, 255);
            c.text(&f.sans, "PARK", -8., 3., 12., INK, 1.);
            for x in [18., 21., 23., 27., 30.] {
                c.line(&[(x, -5.), (x, 13.)], 1.5, INK, 220);
            }
        }
        Starfish => {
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
        Grass => {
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
        Eraser => {
            tile(c, 64., 29., 0xdf975a);
            c.fill(&rounded(-27., -10., 54., 20., 3.), 0x845339, 255);
        }
        Square => {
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
        Sweet(col) => {
            for side in [-1., 1.] {
                c.poly(&[(0., 0.), (side * 38., -17.), (side * 38., 17.)], col);
            }
            disk(c, 21., col);
            for x in [-9., 3.] {
                c.line(&[(x, -15.), (x + 6., 15.)], 6., PAPER, 215);
            }
        }
        Chocolate => {
            tile(c, 64., 41., 0x793838);
            for x in [-20., 0., 20.] {
                for y in [-9., 9.] {
                    c.fill(&rounded(x - 9., y - 8., 17., 15., 3.), 0xb46445, 255);
                    c.line(&[(x - 6., y - 5.), (x + 5., y - 5.)], 2., GOLD, 115);
                }
            }
        }
        Doughnut(col) => {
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
        Rock => {
            disk(c, 27., 0x727798);
            for (x, y, r) in [(-9., -8., 10.), (12., -3., 6.), (3., 13., 8.)] {
                c.dot(x, y + 2., r, PAPER, 80);
                c.dot(x, y, r, INK, 105);
            }
        }
        Satellite => {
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
        hazards::Kind,
        race::{GAP_CENTER, RACERS, Race, WIDTH},
        tracks::Obstacle,
    };

    #[test]
    fn loose_and_fixed_stationery_use_the_same_toy_scale() {
        let (_, _, _, axis) = placements(Location::Desktop)
            .find(|&(_, item, _, _)| matches!(item, Pencil(_)))
            .unwrap();
        assert!((80. * axis.length() / TOY_LENGTH - 175. / 30.).abs() < 0.001);
        let key = landmark(Location::Desktop, KEY, 17.);
        assert!((key * 17. * Location::Desktop.scale() - mm(18.)).abs() < 0.001);
    }

    #[test]
    fn scenery_fits_beside_the_road_at_full_size() {
        for (id, course) in TRACKS.iter().enumerate() {
            let track = Race::new(id, 1, [0; RACERS], 0).track;
            let location = course.location;
            let table = vec2(1200., 800.) * location.scale();
            assert!(groups(location).len() <= 5);
            let mut placed: Vec<(Vec2, f32)> = Vec::new();
            for (_, item, pos, axis) in placements(location) {
                let radius = axis.length() * item.dimensions().2;
                let label = format!("{location:?} {item:?} at {:?}", pos / location.scale());
                assert!(pos.min(table - pos).min_element() >= radius, "{label}");
                assert!(
                    track
                        .path
                        .iter()
                        .all(|&v| v.distance(pos) >= WIDTH + radius + 20.),
                    "{label} touches road"
                );
                assert!(
                    placed.iter().all(|&(p, r)| p.distance(pos) >= r + radius),
                    "{label} overlaps another item"
                );
                placed.push((pos, radius));
                for h in &track.hazards {
                    if matches!(h.kind, Kind::Area(_)) {
                        // Allow for the four-unit variation between race seeds.
                        assert!(
                            (h.pos + h.dir * 128.).distance(pos) >= radius + 84.,
                            "{label} touches spill"
                        );
                    }
                }
                for ramp in &track.ramps {
                    let (p, dir) = track.sample(ramp.s + GAP_CENTER);
                    let half = match ramp.over {
                        Obstacle::Books => vec2(244., 177.),
                        Obstacle::Inlet => vec2(122., 230.),
                        Obstacle::Belt => vec2(52., 265.),
                        Obstacle::Spade => vec2(62., 228.),
                        Obstacle::Train => vec2(28., 210.),
                        _ => vec2(28., 170.),
                    };
                    let d = vec2(dir.dot(pos - p), dir.perp_dot(pos - p)).abs() - half;
                    assert!(d.max(Vec2::ZERO).length() >= radius, "{label} touches jump");
                }
            }
        }
    }
}
