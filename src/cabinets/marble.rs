//! Marble Drift. Grid coordinates follow the two diagonals of the projected track.
mod landscape;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod stereo;
use super::{Canvas, Events, Impact, Input, Outcome, STEP, Scene, TICKS_PER_SECOND as HZ, art::*};
use glam::{Vec2, vec2};
pub(super) use landscape::backdrop;

struct Course {
    name: &'static str,
    seconds: u32,
    // Signed lengths alternate between the two axes. Negative runs go uphill.
    legs: &'static [i32],
    ice: &'static [usize],
    narrow: &'static [usize],
    guards: &'static [usize],
    color: u32,
}
pub const PER_LEVEL: u32 = 6;
pub const LEVELS: &[&str] = &["1", "2", "3", "4", "5", "6"];
pub const COURSES: u32 = LEVELS.len() as u32 * PER_LEVEL;
pub fn level(stage: u32) -> u32 {
    (stage - 1) / PER_LEVEL + 1
}

const fn course(
    name: &'static str,
    seconds: u32,
    legs: &'static [i32],
    ice: &'static [usize],
    narrow: &'static [usize],
    guards: &'static [usize],
    color: u32,
) -> Course {
    Course {
        name,
        seconds,
        legs,
        ice,
        narrow,
        guards,
        color,
    }
}
// Name, seconds, signed runs, ice, single-width bridges, patrols, paving.
#[rustfmt::skip]
const TRACKS: [Course; COURSES as usize] = [
    course("Daybreak", 26, &[6, 5, 6], &[], &[], &[], 0x4789a8),
    course("Twin Falls", 13, &[5, 7, 6, 5], &[], &[2], &[1], 0x398e82),
    course("Glacier", 13, &[7, 6, 5, 7], &[0, 3], &[1], &[2], 0x4566ab),
    course("Switchback", 15, &[6, 6, -5, 6, 6], &[1], &[2], &[0, 3], 0x965985),
    course("Skyhook", 16, &[7, 5, 6, -5, 6, 6], &[2, 4], &[1, 3], &[0, 5], 0x7560b5),
    course("Afterglow", 17, &[6, 7, -6, 6, 5, 6, 7], &[1, 4], &[2, 5], &[0, 3, 6], 0xae6454),
    // Level 2
    course("Ridgeway", 19, &[7,6,-6,7,6,5], &[1], &[2,4], &[0,3], 0x408b77),
    course("Sandbar", 16, &[6,8,5,-6,7,6], &[2,4], &[1,3], &[2,5], 0x408b77),
    course("Crosswind", 16, &[7,-5,6,6,7,-6], &[0,3], &[2,5], &[1,4], 0x408b77),
    course("Sundial", 18, &[6,7,-5,6,-6,7,5], &[1,3], &[2,4], &[0,3,6], 0x408b77),
    course("Firefly", 18, &[7,5,6,-6,5,-7,6], &[0,4], &[1,3,5], &[0,2,6], 0x408b77),
    course("High Tide", 18, &[6,7,-7,5,6,7,-6], &[2,5], &[1,3,6], &[0,2,4], 0x408b77),
    // Level 3
    course("Snowline", 20, &[6,-6,7,5,6,-7,6], &[1,3,5], &[2,4], &[0,3,6], 0x4176a5),
    course("Cold Snap", 17, &[7,6,-6,7,5,6,-7], &[0,2,4], &[1,3,5], &[0,4,6], 0x4176a5),
    course("Blue Hour", 17, &[6,7,6,-7,5,-6,7], &[1,4,6], &[2,3,5], &[0,4,6], 0x4176a5),
    course("Ice Shelf", 19, &[7,6,-5,7,-6,5,7,6], &[0,2,5], &[1,4,6], &[0,3,7], 0x4176a5),
    course("Crevasse", 19, &[6,-7,5,6,7,-6,7,6], &[1,3,6], &[1,4,7], &[0,3,5], 0x4176a5),
    course("Whiteout", 19, &[7,6,7,-6,5,6,7,-7], &[0,3,4,6], &[1,3,5,7], &[0,2,6], 0x4176a5),
    // Level 4
    course("Updraft", 21, &[6,-7,-6,-6,7,-5,6,7], &[1,3,5], &[2,4,6], &[0,3,5,7], 0x864e9a),
    course("Vortex", 18, &[7,6,-7,6,-6,7,6,5], &[0,2,4,7], &[1,3,4,6], &[0,2,5,7], 0x864e9a),
    course("Slipstream", 18, &[6,-6,7,-7,6,5,7,-6], &[1,2,5,7], &[1,3,5,6], &[0,2,4,7], 0x864e9a),
    course("Thunder", 20, &[7,6,-7,5,6,7,-6,7,6], &[0,2,5,7], &[1,4,5,8], &[0,3,6,7], 0x864e9a),
    course("Downburst", 20, &[6,7,5,-6,7,-6,6,7,6], &[1,3,5,8], &[1,2,5,7], &[0,3,6,8], 0x864e9a),
    course("Skywire", 20, &[7,-6,-6,-7,6,-7,-6,-6,7], &[0,2,4,6], &[1,3,4,6,8], &[0,2,5,7], 0x864e9a),
    // Level 5
    course("Moonrise", 22, &[7,6,-7,7,6,6,-7,6,-6], &[0,2,4,7], &[1,3,4,6], &[0,2,5,7,8], 0x5454a8),
    course("Eclipse", 19, &[6,-7,6,7,7,-7,6,-6,7], &[1,3,4,6,8], &[1,3,5,7], &[0,2,4,6,8], 0x5454a8),
    course("Night Rail", 19, &[7,-6,-7,-6,-6,-7,6,-7,7], &[0,2,3,5,7], &[1,3,4,6,7], &[0,2,5,8], 0x5454a8),
    course("Orbit", 21, &[6,7,7,-6,6,-7,7,6,6,-7], &[1,2,4,6,8], &[1,3,5,6,9], &[0,2,4,7,8], 0x5454a8),
    course("Dark Star", 21, &[7,7,-6,6,-7,6,7,6,-6,7], &[0,2,4,6,9], &[1,2,4,7,9], &[0,3,5,6,8], 0x5454a8),
    course("Black Ice", 21, &[6,-7,7,6,7,-6,6,7,7,-7], &[0,1,3,5,7,9], &[1,3,4,6,9], &[0,2,5,7,8], 0x5454a8),
    // Level 6
    course("Solar Flare", 23, &[7,-7,-6,-7,7,-6,6,-7,-7,-6], &[1,2,4,6,8,9], &[1,3,4,6,8], &[0,2,5,7,9], 0xac5048),
    course("Inferno", 20, &[7,6,-7,7,6,7,-6,7,6,7], &[0,1,3,4,6,8], &[1,3,5,6,8], &[0,2,4,7,9], 0xac5048),
    course("Razor Rim", 20, &[6,-7,7,-7,6,7,7,-6,7,-7], &[0,2,3,5,7,9], &[1,2,4,5,7,9], &[0,3,6,8], 0xac5048),
    course("Red Shift", 22, &[7,7,-6,7,-7,6,7,6,-7,7,6], &[0,1,3,5,7,9], &[1,3,4,6,7,9], &[0,2,5,8,10], 0xac5048),
    course("Supernova", 22, &[7,-6,7,7,7,-7,6,-7,7,6,7], &[0,2,4,5,7,8,10], &[1,2,4,6,8,9], &[0,3,5,7,10], 0xac5048),
    course("Zenith", 22, &[7,-7,-7,-7,7,-7,-7,-7,7,-7,7], &[0,1,3,4,6,8,10], &[1,3,4,6,7,9], &[0,2,5,8,10], 0xac5048),
];
const CENTER: Vec2 = vec2(600., 350.);
const GOLD: u32 = 0xffc855;
const MINT: u32 = 0x72ffe2;

fn project(p: Vec2) -> Vec2 {
    vec2((p.x - p.y) * 49., (p.x + p.y) * 32.)
}
fn screen_direction(p: Vec2) -> Vec2 {
    vec2(p.x - p.y, p.x + p.y)
}

struct Tile {
    p: Vec2,
    ice: bool,
    slope: Vec2,
    arrow: Option<Vec2>,
}
pub(super) struct Race {
    course: &'static Course,
    pub(super) theme: &'static landscape::Landscape,
    tiles: Vec<Tile>,
    turns: Vec<Vec2>,
    guards: Vec<(Vec2, Vec2)>,
    clocks: Vec<Vec2>,
    pos: Vec2,
    velocity: Vec2,
    spin: f32,
    checkpoint: usize,
    ticks: u32,
    elapsed: f32,
    patrol_speed: f32,
}
impl Race {
    pub(super) fn new(stage: u32) -> Self {
        let course = &TRACKS[stage as usize - 1];
        let mut race = Self {
            course,
            theme: &landscape::THEMES[level(stage) as usize - 1],
            tiles: vec![],
            turns: vec![Vec2::ZERO],
            guards: vec![],
            clocks: vec![],
            pos: Vec2::ZERO,
            velocity: Vec2::ZERO,
            spin: 0.,
            checkpoint: 0,
            ticks: course.seconds * HZ,
            elapsed: 0.,
            patrol_speed: 2.6 + 0.26 * (level(stage) - 1) as f32,
        };
        let mut start = Vec2::ZERO;
        for (i, &leg) in course.legs.iter().enumerate() {
            let dir = if i % 2 == 0 { Vec2::X } else { Vec2::Y } * leg.signum() as f32;
            let len = leg.abs();
            let end = start + dir * len as f32;
            race.turns.push(end);
            let narrow = course.narrow.contains(&i);
            for j in -1..=len + 1 {
                let middle = (2..=len - 2).contains(&j);
                let width = if middle && narrow { 0 } else { 1 };
                for k in -width..=width {
                    let p = start + dir * j as f32 + dir.perp() * k as f32;
                    let arrow = (k == 0 && j >= 0 && j < len - 1 && j % 2 == 0).then_some(dir);
                    if let Some(tile) = race.tiles.iter_mut().find(|tile| tile.p == p) {
                        if arrow.is_some() {
                            tile.arrow = arrow;
                        }
                    } else {
                        race.tiles.push(Tile {
                            p,
                            slope: if middle { dir.abs() * 2. } else { Vec2::ZERO },
                            ice: middle && course.ice.contains(&i),
                            arrow,
                        });
                    }
                }
            }
            let mid = start + dir * (len / 2) as f32;
            if course.guards.contains(&i) {
                race.guards.push((mid, dir.perp()));
            } else if i == 1 || i == 0 && stage == 1 {
                race.clocks
                    .push(mid + dir.perp() * if narrow { 0. } else { 1. });
            }
            // A shorter inside line cuts the corner across a single-width span.
            if matches!(stage, 2 | 5) && i == 1 {
                for j in 1..=4 {
                    for k in 0..=1 {
                        let p = start + vec2(j as f32 - 4., (j + k) as f32);
                        if !race.tiles.iter().any(|t| t.p == p) {
                            race.tiles.push(Tile {
                                p,
                                slope: Vec2::ZERO,
                                ice: false,
                                arrow: None,
                            });
                        }
                    }
                }
            }
            start = end;
        }
        race
    }
    pub(super) fn name(&self) -> &'static str {
        self.course.name
    }

    pub(super) fn next(&self, stage: u32) -> Self {
        let mut race = Self::new(stage);
        // Keep early courses from buying unlimited time on the final bridges.
        race.ticks += if level(stage) != level(stage - 1) {
            self.ticks.min(10 * HZ)
        } else {
            self.ticks
        };
        race
    }
    pub(super) fn seconds(&self) -> u32 {
        self.ticks.div_ceil(HZ)
    }
    pub(super) fn respawn(&mut self) {
        self.pos = self.turns[self.checkpoint];
        self.velocity = Vec2::ZERO;
    }
    fn guard(&self, (center, axis): (Vec2, Vec2)) -> Vec2 {
        center + axis * (self.elapsed * self.patrol_speed).sin() * 1.12
    }
    fn tile(&self) -> Option<&Tile> {
        self.tiles.iter().find(|tile| tile.p == self.pos.round())
    }
    pub(super) fn step(&mut self, input: &Input, e: &mut Events) -> Outcome {
        self.elapsed += STEP;
        self.ticks = self.ticks.saturating_sub(1);
        if self.ticks == 0 {
            return Outcome::Crash(CENTER);
        }
        let stick = vec2(
            (input.right as i8 - input.left as i8) as f32,
            (input.down as i8 - input.up as i8) as f32,
        );
        let steer = vec2(stick.y + stick.x, stick.y - stick.x).normalize_or_zero();
        let tile = self.tile();
        let ice = tile.is_some_and(|t| t.ice);
        let drag = if input.fire {
            14.
        } else if ice {
            0.32
        } else {
            1.32
        };
        let thrust = if ice { 5.5 } else { 12. };
        // Each sheet drops slightly along screen Y. Static friction holds a stopped ball.
        let gravity = if self.velocity.length() > 0.18 && !input.fire {
            tile.map_or(Vec2::ZERO, |t| t.slope)
        } else {
            Vec2::ZERO
        };
        self.velocity += STEP * (steer * thrust + gravity - self.velocity * drag);
        self.velocity = self.velocity.clamp_length_max(6.4);
        self.pos += self.velocity * STEP;
        self.spin += (self.velocity.x + self.velocity.y * 0.8) * STEP * 3.;
        if self.tile().is_none() {
            self.ticks = self.ticks.saturating_sub(2 * HZ);
            return Outcome::Crash(CENTER);
        }
        for &patrol in &self.guards {
            let delta = self.pos - self.guard(patrol);
            if delta.length() < 0.61 {
                let n = delta.try_normalize().unwrap_or(Vec2::X);
                self.pos = self.guard(patrol) + n * 0.62;
                self.velocity += n * (5. - self.velocity.dot(n));
                e.tones.push((180., 65., 0.17));
            }
        }
        if let Some(i) = self.clocks.iter().position(|p| p.distance(self.pos) < 0.57) {
            self.clocks.swap_remove(i);
            self.ticks += 3 * HZ;
            e.award(250, CENTER);
        }
        for i in (self.checkpoint + 1..self.turns.len()).rev() {
            if (self.turns[i] - self.pos).abs().max_element() < 0.94 {
                self.checkpoint = i;
                if i == self.turns.len() - 1 {
                    return Outcome::Clear;
                }
                e.award(100, CENTER);
                break;
            }
        }
        Outcome::Play
    }
    pub(super) fn demo(&self) -> Input {
        let Some(goal) = self.turns.get(self.checkpoint + 1) else {
            return Input::default();
        };
        // Wait at the turn until the patrol will be clear at the crossing.
        let start = self.turns[self.checkpoint];
        let leg = *goal - start;
        if self.course.guards.contains(&self.checkpoint)
            && (self.pos - start).dot(leg.normalize()) < 0.2
        {
            let arrival = 0.80 + ((leg.length() * 0.5).floor() - 3.) * 0.17;
            if ((self.elapsed + arrival) * self.patrol_speed).sin().abs() < 0.92 {
                return Input {
                    fire: true,
                    ..Input::default()
                };
            }
        }
        let delta = *goal - self.pos;
        let aim = screen_direction(delta - self.velocity * 0.42);
        let brake = delta.length() < 1.45 && self.velocity.length() > 2.;
        Input {
            fire: brake,
            left: aim.x < -0.22,
            right: aim.x > 0.22,
            up: aim.y < -0.22,
            down: aim.y > 0.22,
            ..Input::default()
        }
    }
}

fn quad(s: &mut Scene, [a, b, c, d]: [Vec2; 4], z: f32, col: u32) {
    facet(s, [a, b, c], z, col);
    facet(s, [a, c, d], z, col);
}
fn diamond(s: &mut Scene, p: Vec2, r: f32, z: f32, col: u32) {
    let a = vec2(49. * r, 0.);
    let b = vec2(0., 32. * r);
    quad(s, [p - b, p + a, p + b, p - a], z, col);
}
fn slab(s: &mut Scene, p: Vec2, col: u32) {
    let down = vec2(0., 54.);
    let front = p + vec2(0., 32.);
    for sign in [-1., 1.] {
        let side = p + vec2(sign * 49., 0.);
        quad(
            s,
            [side, front, front + down, side + down],
            2. + p.y * 0.01,
            if sign < 0. { 0x232343 } else { 0x363463 },
        );
        s.beam(side + down * 0.76, front + down * 0.76, 1.6, 12., 0x9272ff);
    }
    diamond(s, p, 1.01, 20., 0x183152);
    diamond(s, p, 0.96, 21., col);
}
fn ball(s: &mut Scene, p: Vec2, r: f32, angle: f32, enemy: bool) {
    let colors = if enemy {
        [0x50142d, 0xa52548, 0xe73954, 0xff7460, 0xffb080]
    } else {
        [0x05205e, 0x0848ac, 0x0089e7, 0x26cdfa, 0x91f9ff]
    };
    for (i, c) in colors.into_iter().enumerate() {
        let u = i as f32 / 5.;
        disk(
            s,
            p - vec2(0.27, 0.46) * r * u,
            r * (1. - u * 0.62),
            110. + i as f32,
            c,
        );
    }
    let mark = p + Vec2::from_angle(angle) * r * 0.55;
    disk(
        s,
        mark,
        0.17 * r,
        117.,
        if enemy { 0x46112a } else { 0xeaffff },
    );
    disk(s, p - vec2(0.31, 0.45) * r, r * 0.21, 118., 0xffffff);
    disk(s, p + vec2(0.12, -0.63) * r, r * 0.08, 119., 0xffffff);
}
impl Race {
    // The strip shows each leg in order, including uphill turns off camera.
    fn route(&self, s: &mut Scene) {
        quad(
            s,
            [
                vec2(0., 700.),
                vec2(1200., 700.),
                vec2(1200., 750.),
                vec2(0., 750.),
            ],
            270.,
            0x10132f,
        );
        let point = |i: usize| {
            vec2(
                600. + (i as f32 - self.course.legs.len() as f32 * 0.5) * 94.,
                725.,
            )
        };
        for (i, leg) in self.turns.windows(2).enumerate() {
            let a = point(i);
            let b = point(i + 1);
            let color = if i < self.checkpoint {
                MINT
            } else if i == self.checkpoint {
                GOLD
            } else {
                0x757da3
            };
            let center = (a + b) * 0.5;
            let dir = screen_direction(leg[1] - leg[0]).normalize();
            let back = center - dir * 6.;
            trace(
                s,
                &[
                    back - dir.perp() * 8.,
                    center + dir * 6.,
                    back + dir.perp() * 8.,
                ],
                3.,
                274.,
                color,
            );
            disk(s, a, 5., 275., color);
        }
        let finish = point(self.turns.len() - 1);
        for i in 0..3 {
            for j in 0..3 {
                let p = finish + vec2(i as f32 - 1., j as f32 - 1.) * 6.;
                quad(
                    s,
                    [
                        p + vec2(-3., -3.),
                        p + vec2(3., -3.),
                        p + vec2(3., 3.),
                        p + vec2(-3., 3.),
                    ],
                    276.,
                    if (i + j) % 2 == 0 { 0xffffff } else { 0x474e75 },
                );
            }
        }
        disk(s, point(self.checkpoint), 9., 277., GOLD);
        disk(s, point(self.checkpoint), 5., 278., 0x10132f);
    }
    pub(super) fn draw(&self, s: &mut Scene, t: f32, hit: Option<Impact<Vec2>>) {
        self.route(s);
        let at = |p| CENTER + project(p - self.pos);
        for i in 0..35 {
            let x = (i * 137 % 1200) as f32;
            let y = (i as f32 * 91. - t * 12.).rem_euclid(800.);
            disk(s, vec2(x, y), 1.6, 0., self.theme.accent);
        }
        let end = *self.turns.last().unwrap();
        for tile in &self.tiles {
            let p = at(tile.p);
            if !(-54. ..1254.).contains(&p.x) || !(-90. ..840.).contains(&p.y) {
                continue;
            }
            let finish = tile.p == end;
            slab(
                s,
                p,
                if tile.ice {
                    0x94e3fa
                } else if finish {
                    GOLD
                } else {
                    self.course.color
                },
            );
        }
        // Translucent beam quads write depth. Lay all the paving first.
        for tile in &self.tiles {
            let p = at(tile.p);
            if !(-54. ..1254.).contains(&p.x) || !(-90. ..840.).contains(&p.y) {
                continue;
            }
            let finish = tile.p == end;
            for d in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                if !self.tiles.iter().any(|other| other.p == tile.p + d) {
                    let a = p + project((d - d.perp()) * 0.5);
                    let b = p + project((d + d.perp()) * 0.5);
                    s.beam(a, b, 3., 26., if finish { GOLD } else { MINT });
                }
            }
            if tile.ice {
                for offset in [-12., 9.] {
                    let q = p + vec2(offset, 0.);
                    s.beam(q - vec2(13., -9.), q + vec2(13., -9.), 2.5, 28., 0xffffff);
                }
            }
            if finish {
                for x in -2..=2 {
                    for y in -2..=2 {
                        diamond(
                            s,
                            p + project(vec2(x as f32, y as f32) * 0.2),
                            0.2,
                            31.,
                            if (x + y) % 2 == 0 { 0xffffff } else { 0x13112e },
                        );
                    }
                }
            } else if let Some(dir) = tile.arrow {
                let tip = p + project(dir * 0.18);
                let back = p - project(dir * 0.14);
                let side = project(dir.perp() * 0.24);
                trace(
                    s,
                    &[back - side, tip, back + side],
                    4.,
                    29.,
                    if tile.ice { 0x327aaf } else { 0xb3ffff },
                );
            }
        }
        for &pos in &self.clocks {
            let p = at(pos) - vec2(0., 15. + (t * 4.).sin() * 4.);
            disk(s, p, 17., 60., 0x873931);
            disk(s, p, 15., 61., GOLD);
            disk(s, p, 11., 62., 0xfff4bf);
            trace(
                s,
                &[p - Vec2::Y * 8., p, p + vec2(6., 2.)],
                3.,
                63.,
                0x652343,
            );
        }
        for &patrol in &self.guards {
            let (mid, axis) = patrol;
            s.beam(at(mid - axis), at(mid + axis), 2., 38., 0xff5b62);
            let p = at(self.guard(patrol));
            diamond(s, p, 0.44, 45., 0x391d42);
            ball(s, p - Vec2::Y * 15., 17., t * 5., true);
        }
        let u = hit.map_or(0., |h| h.progress);
        if hit.is_none() {
            diamond(s, CENTER, 0.48, 48., 0x17264c);
        }
        if u < 0.99 {
            ball(
                s,
                CENTER + vec2(0., u * u * 175. - 17.),
                19. * (1. - u),
                self.spin,
                false,
            );
        }
    }
}
pub(super) fn attract(s: &mut Scene, x: f32, t: f32) {
    let p = vec2(x, 367.);
    for i in -1..=1 {
        slab(s, p + project(Vec2::X * i as f32), 0x448ea9);
    }
    ball(
        s,
        p + project(Vec2::X * (t * 1.5).sin() * 0.86) - Vec2::Y * 28.,
        34.,
        t * 4.,
        false,
    );
}

#[cfg(test)]
mod tests {
    use super::super::{Cabinet, Key, KeyCode, Kind, Phase, World};
    use super::*;
    #[test]
    fn every_level_can_start_fresh_and_reach_its_last_finish() {
        for index in 0..LEVELS.len() {
            let mut c = Cabinet::new(Kind::Marble, 1);
            c.pointer(vec2(418. + index as f32 * 72.67, 547.));
            assert!(c.interactive());
            c.click();
            let first = 1 + index as u32 * PER_LEVEL;
            assert_eq!(c.stage, first);
            assert_eq!(c.phase, Phase::Ready);
            c.start();
            for i in 0..HZ * 240 {
                c.demo_step(i);
                if c.stage == first + PER_LEVEL - 1 && c.clear > 0. {
                    break;
                }
            }
            assert_eq!(c.stage, first + PER_LEVEL - 1);
            assert!(c.clear > 0., "failed at course {}", c.stage);
            c.pause();
            c.key(KeyCode::KeyR, &Key::Character("r".into()), true);
            assert_eq!(c.stage, first);
            assert_eq!(c.events.points, 0);
        }
    }

    #[test]
    fn level_keys_wrap_and_respect_scores_and_play() {
        let mut c = Cabinet::new(Kind::Marble, 1);
        let key = Key::Character("".into());
        c.key(KeyCode::ArrowLeft, &key, true);
        assert_eq!(c.stage, 31);
        c.key(KeyCode::KeyL, &key, true);
        c.key(KeyCode::ArrowRight, &key, true);
        assert_eq!(c.stage, 31);
        c.key(KeyCode::Escape, &key, true);
        c.key(KeyCode::ArrowRight, &key, true);
        assert_eq!(c.stage, 1);
        c.start();
        c.key(KeyCode::ArrowRight, &key, true);
        assert_eq!(c.stage, 1);
        assert!(c.input.right);
    }

    #[test]
    fn short_tap_coasts_and_braking_still_stops_promptly() {
        let distance = |brake| {
            let mut race = Race::new(1);
            let mut e = Events::default();
            for tick in 0..HZ * 3 {
                let tap = tick < HZ / 10;
                race.step(
                    &Input {
                        down: tap,
                        right: tap,
                        fire: !tap && brake,
                        ..Input::default()
                    },
                    &mut e,
                );
            }
            race.pos.x
        };
        assert!(distance(false) > 0.85);
        assert!(distance(true) < 0.2);
    }

    #[test]
    fn level_transition_caps_the_time_bank() {
        let r = Race::new(6);
        assert_eq!(r.next(7).seconds(), 29);
    }

    #[test]
    fn drive_all_courses_on_one_clock() {
        let mut c = Cabinet::new(Kind::Marble, 1);
        c.start();
        for i in 0..HZ * 900 {
            c.demo_step(i);
            if c.phase == Phase::Over {
                break;
            }
        }
        let World::Marble(r) = &c.world else {
            unreachable!()
        };
        assert!(
            c.stage == COURSES && c.phase == Phase::Over && r.seconds() > 0,
            "stage {} turn {} remaining {}",
            c.stage,
            r.checkpoint,
            r.seconds()
        );
        assert!(c.board.visible());
        c.key(KeyCode::Enter, &Key::Character("".into()), true);
        assert_eq!(c.board.best(), c.events.points);
    }
    #[test]
    fn braking_reduces_slide_and_sentries_knock_the_ball_away() {
        let mut r = Race::new(3);
        let mut events = Events::default();
        r.pos = vec2(3., 0.);
        r.velocity = Vec2::X * 4.;
        r.step(&Input::default(), &mut events);
        let coast = r.velocity.x;
        r.step(
            &Input {
                fire: true,
                ..Input::default()
            },
            &mut events,
        );
        assert!(r.velocity.x < coast * 0.9);
        let guard = r.guards[0];
        r.pos = r.guard(guard) + guard.1 * 0.3;
        r.velocity = Vec2::ZERO;
        r.step(&Input::default(), &mut events);
        assert!(r.velocity.dot(guard.1) > 4.9);
        assert!(r.pos.distance(r.guard(guard)) > 0.61);
    }
    #[test]
    fn clock_bonus_is_single_use_and_carries_over() {
        let mut race = Race::new(1);
        let mut e = Events::default();
        race.pos = race.clocks[0];
        for _ in 0..2 {
            race.step(&Input::default(), &mut e);
        }
        assert_eq!(race.ticks, 29 * HZ - 2);
        assert_eq!(race.next(2).ticks, 42 * HZ - 2);
        assert_eq!(e.points, 250);
    }
    #[test]
    fn pause_freezes_fall_and_timeout_ends_run() {
        let mut c = Cabinet::new(Kind::Marble, 1);
        c.start();
        let World::Marble(r) = &mut c.world else {
            unreachable!()
        };
        r.pos = r.turns[1];
        c.step();
        let World::Marble(r) = &mut c.world else {
            unreachable!()
        };
        r.pos = Vec2::splat(-10.);
        c.step();
        c.pause();
        for _ in 0..HZ {
            c.step();
        }
        assert_eq!(c.hit.unwrap().progress, 0.);
        c.start();
        for _ in 0..HZ {
            c.step();
        }
        let World::Marble(r) = &mut c.world else {
            unreachable!()
        };
        assert_eq!(r.pos, r.turns[1]);
        assert_eq!(r.seconds(), 24);
        r.ticks = 1;
        for _ in 0..HZ * 2 {
            c.step();
        }
        assert_eq!(c.phase, Phase::Over);
        assert!(c.board.visible());
        c.key(KeyCode::Space, &Key::Character(" ".into()), true);
        assert_eq!(c.phase, Phase::Over);
    }
}
