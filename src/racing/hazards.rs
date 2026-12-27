use super::race::{Track, WIDTH};
use super::tracks::Location;
use glam::Vec2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Surface {
    Water,
    Coffee,
    Juice,
    Oil,
    Sand,
    Dune,
    Paint(u32),
    Chalk,
    Syrup,
    Chocolate,
}

impl Location {
    pub fn surfaces(self) -> &'static [Surface] {
        use Surface::*;
        match self {
            Self::Desktop => &[Water, Coffee],
            Self::Dining => &[Water, Syrup],
            Self::Bedroom => &[Paint(0xff438b), Chalk, Paint(0x70ed4c)],
            Self::Snooker => &[Chalk, Water],
            Self::Vinyl => &[Oil, Water],
            Self::Backseat => &[Oil, Juice],
            Self::Beach => &[Sand, Dune, Water],
            Self::Blackboard => &[Chalk, Paint(0xff438b), Paint(0xffb912)],
            Self::Candy => &[Syrup, Chocolate],
            Self::Space => &[Oil, Dune],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Area(Surface),
    Hole,
    Bumper,
    Boost,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hazard {
    pub kind: Kind,
    pub pos: Vec2,
    pub dir: Vec2,
    pub s: f32,
}

impl Surface {
    pub fn residue(self) -> Option<u32> {
        match self {
            Self::Paint(rgb) => Some(rgb),
            Self::Coffee => Some(0x864220),
            Self::Juice => Some(0xff9b13),
            Self::Syrup => Some(0xe88519),
            Self::Chocolate => Some(0x77352c),
            _ => None,
        }
    }
}

// Smooth a closed outline once. Use the same edge for drawing and tyre contact.
pub fn spill_outline() -> &'static [(f32, f32)] {
    static OUTLINE: std::sync::OnceLock<Vec<(f32, f32)>> = std::sync::OnceLock::new();
    OUTLINE.get_or_init(|| {
        let knots = [
            (89., -9.),
            (63., -5.),
            (49., -14.),
            (36., -8.),
            (24., -19.),
            (30., -37.),
            (14., -32.),
            (-1., -49.),
            (-19., -40.),
            (-15., -27.),
            (-39., -25.),
            (-29., -14.),
            (-46., 3.),
            (-36., 20.),
            (-17., 14.),
            (-17., 38.),
            (2., 45.),
            (10., 28.),
            (34., 35.),
            (29., 17.),
            (49., 5.),
            (66., 16.),
            (91., 9.),
        ]
        .map(Vec2::from);
        let mut points = Vec::new();
        for i in 0..knots.len() {
            let a = knots[i];
            let b = knots[(i + 1) % knots.len()];
            let c = knots[(i + 2) % knots.len()];
            for j in 0..6 {
                let t = j as f32 / 6.;
                let v = (a + b) * 0.5 * (1. - t).powi(2)
                    + b * 2. * t * (1. - t)
                    + (b + c) * 0.5 * t * t;
                points.push(v.into());
            }
        }
        points.push(points[0]);
        points
    })
}

impl Hazard {
    // Percent of a lap, positive on the right. Keep boost strips on exits,
    // put spills on tempting inside lines and leave a clean alternative.
    // Only lateral placement varies between races so the line can be learned.
    pub fn layout(track: &Track, seed: u64) -> Vec<Self> {
        use Kind::{Area, Boost, Bumper, Hole};
        use Location::*;
        use Surface::*;
        let obstacles: &[(i8, Kind)] = match track.location {
            Desktop => &[
                (11, Boost),
                (-19, Bumper),
                (30, Area(Coffee)),
                (-38, Area(Water)),
                (46, Bumper),
                (50, Boost),
                (-64, Hole),
                (69, Area(Coffee)),
                (-76, Boost),
                (-88, Area(Water)),
                (94, Boost),
            ],
            Dining => &[
                (11, Area(Water)),
                (-18, Bumper),
                (-25, Area(Syrup)),
                (32, Hole),
                (37, Boost),
                (-44, Area(Syrup)),
                (-52, Area(Water)),
                (63, Hole),
                (-73, Bumper),
                (76, Boost),
                (-81, Area(Syrup)),
                (89, Bumper),
                (94, Boost),
            ],
            Bedroom => &[
                (-10, Area(Paint(0xff438b))),
                (16, Area(Chalk)),
                (28, Bumper),
                (-35, Hole),
                (39, Boost),
                (-46, Area(Paint(0x70ed4c))),
                (53, Bumper),
                (60, Hole),
                (-66, Area(Chalk)),
                (73, Area(Paint(0xff438b))),
                (-78, Boost),
                (86, Hole),
                (-92, Area(Paint(0x70ed4c))),
                (95, Boost),
            ],
            Snooker => &[
                (-11, Hole),
                (15, Area(Chalk)),
                (25, Boost),
                (-32, Hole),
                (39, Bumper),
                (-44, Bumper),
                (49, Area(Water)),
                (62, Boost),
                (-66, Hole),
                (76, Area(Chalk)),
                (-85, Hole),
                (91, Boost),
            ],
            Vinyl => &[
                (-6, Area(Oil)),
                (13, Boost),
                (21, Area(Water)),
                (-26, Bumper),
                (31, Boost),
                (-38, Hole),
                (43, Area(Oil)),
                (50, Bumper),
                (-56, Boost),
                (63, Area(Water)),
                (-70, Hole),
                (74, Area(Oil)),
                (-87, Bumper),
                (94, Boost),
            ],
            Backseat => &[
                (5, Area(Juice)),
                (-12, Area(Oil)),
                (17, Bumper),
                (-27, Hole),
                (33, Area(Juice)),
                (-39, Area(Juice)),
                (52, Boost),
                (-58, Hole),
                (65, Area(Oil)),
                (-69, Boost),
                (78, Bumper),
                (86, Hole),
                (-93, Boost),
            ],
            Beach => &[
                (11, Area(Sand)),
                (-17, Area(Dune)),
                (22, Area(Water)),
                (-30, Bumper),
                (-36, Area(Sand)),
                (42, Hole),
                (-46, Boost),
                (58, Area(Sand)),
                (69, Area(Water)),
                (-78, Area(Dune)),
                (84, Area(Sand)),
                (88, Boost),
                (-94, Area(Dune)),
            ],
            Blackboard => &[
                (-5, Boost),
                (10, Hole),
                (16, Area(Chalk)),
                (-24, Area(Paint(0xff438b))),
                (-28, Bumper),
                (37, Boost),
                (-42, Area(Paint(0xffb912))),
                (46, Hole),
                (49, Area(Chalk)),
                (-56, Area(Paint(0xff438b))),
                (60, Boost),
                (-69, Bumper),
                (73, Area(Chalk)),
                (-84, Hole),
                (88, Area(Paint(0xffb912))),
                (93, Boost),
            ],
            Candy => &[
                (10, Area(Syrup)),
                (-16, Boost),
                (21, Area(Chocolate)),
                (-26, Bumper),
                (32, Boost),
                (-38, Hole),
                (42, Area(Syrup)),
                (-46, Boost),
                (-57, Area(Chocolate)),
                (64, Bumper),
                (68, Hole),
                (-74, Area(Syrup)),
                (82, Area(Chocolate)),
                (-87, Hole),
                (93, Boost),
            ],
            Space => &[
                (5, Area(Oil)),
                (-12, Boost),
                (17, Hole),
                (-21, Bumper),
                (-28, Area(Oil)),
                (36, Hole),
                (-40, Boost),
                (44, Area(Dune)),
                (-49, Hole),
                (-60, Area(Oil)),
                (65, Bumper),
                (-68, Boost),
                (81, Hole),
                (86, Area(Dune)),
                (-91, Area(Oil)),
                (95, Boost),
            ],
        };
        let mut rng = fastrand::Rng::with_seed(seed);
        obstacles
            .iter()
            .map(|&(percent, kind)| {
                let s = track.length * percent.abs() as f32 / 100.;
                let (center, dir) = track.sample(s);
                let side = percent.signum() as f32;
                let lane = match kind {
                    Area(_) => 30.,
                    Hole => 32.,
                    Bumper => WIDTH - 28.,
                    Boost => 23.,
                } + 8. * (rng.f32() - 0.5);
                Self {
                    kind,
                    pos: center + dir.perp() * side * lane,
                    dir: if matches!(kind, Area(_)) {
                        dir.perp() * side
                    } else {
                        dir
                    },
                    s,
                }
            })
            .collect()
    }

    pub fn touches(&self, pos: Vec2) -> bool {
        let v = pos - self.pos;
        match self.kind {
            Kind::Area(surface) if surface.residue().is_some() => {
                let x = v.dot(self.dir);
                let y = self.dir.perp_dot(v);
                if !(-46. ..=91.).contains(&x) || y.abs() > 49. {
                    return false;
                }
                let mut inside = false;
                for edge in spill_outline().windows(2) {
                    let [(ax, ay), (bx, by)] = [edge[0], edge[1]];
                    if (ay > y) != (by > y) && x < ax + (y - ay) * (bx - ax) / (by - ay) {
                        inside = !inside;
                    }
                }
                inside
            }
            Kind::Area(surface) => {
                let x = v.dot(self.dir);
                let y = v.perp_dot(self.dir).abs();
                let width = if matches!(surface, Surface::Sand | Surface::Dune) {
                    38.
                } else {
                    13.
                };
                (x / 41.).powi(2) + (y / 45.).powi(2) < 1. || (0. ..=58.).contains(&x) && y < width
            }
            Kind::Hole => v.length_squared() < 21. * 21.,
            Kind::Bumper => v.length_squared() < 31. * 31.,
            Kind::Boost => v.dot(self.dir).abs() < 30. && v.perp_dot(self.dir).abs() < 22.,
        }
    }
}
