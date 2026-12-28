//! Marble Drift. Grid coordinates follow the two diagonals of the projected track.
#[cfg(test)]
mod balance;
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
    course("Twin Falls", 16, &[5, 7, 6, 5], &[], &[2], &[1], 0x398e82),
    course("Glacier", 16, &[7, 6, 5, 7], &[0, 3], &[1], &[2], 0x4566ab),
    course("Switchback", 18, &[6, 6, -5, 6, 6], &[1], &[2], &[0, 3], 0x965985),
    course("Skyhook", 19, &[7, 5, 6, -5, 6, 6], &[2, 4], &[1, 3], &[0, 5], 0x7560b5),
    course("Afterglow", 23, &[6, 7, -6, 6, 5, 6, 7], &[1, 4], &[2, 5], &[0, 3, 6], 0xae6454),
    // Level 2
    course("Ridgeway", 25, &[7,6,-6,7,6,5], &[1], &[2,4], &[0,3], 0x408b77),
    course("Sandbar", 22, &[6,8,5,-6,7,6], &[2,4], &[1,3], &[2,5], 0x408b77),
    course("Crosswind", 25, &[7,-5,6,6,7,-6], &[0,3], &[2,5], &[1,4], 0x408b77),
    course("Sundial", 23, &[6,7,-5,6,-6,7,5], &[1,3], &[2,4], &[0,3,6], 0x408b77),
    course("Firefly", 23, &[7,5,6,-6,5,-7,6], &[0,4], &[1,3,5], &[0,2,6], 0x408b77),
    course("High Tide", 24, &[6,7,-7,5,6,7,-6], &[2,5], &[1,3,6], &[0,2,4], 0x408b77),
    // Level 3
    course("Snowline", 31, &[6,-6,7,5,6,-7,6], &[1,3,5], &[2,4], &[0,3,6], 0x4176a5),
    course("Cold Snap", 24, &[7,6,-6,7,5,6,-7], &[0,2,4], &[1,3,5], &[0,4,6], 0x4176a5),
    course("Blue Hour", 24, &[6,7,6,-7,5,-6,7], &[1,4,6], &[2,3,5], &[0,4,6], 0x4176a5),
    course("Ice Shelf", 24, &[7,6,-5,7,-6,5,7,6], &[0,2,5], &[1,4,6], &[0,3,7], 0x4176a5),
    course("Crevasse", 24, &[6,-7,5,6,7,-6,7,6], &[1,3,6], &[1,4,7], &[0,3,5], 0x4176a5),
    course("Whiteout", 26, &[7,6,7,-6,5,6,7,-7], &[0,3,4,6], &[1,3,5,7], &[0,2,6], 0x4176a5),
    // Level 4
    course("Updraft", 35, &[6,-7,-6,-6,7,-5,6,7], &[1,3,5], &[2,4,6], &[0,3,5,7], 0x864e9a),
    course("Vortex", 31, &[7,6,-7,6,-6,7,6,5], &[0,2,4,7], &[1,3,4,6], &[0,2,5,7], 0x864e9a),
    course("Slipstream", 30, &[6,-6,7,-7,6,5,7,-6], &[1,2,5,7], &[1,3,5,6], &[0,2,4,7], 0x864e9a),
    course("Thunder", 32, &[7,6,-7,5,6,7,-6,7,6], &[0,2,5,7], &[1,4,5,8], &[0,3,6,7], 0x864e9a),
    course("Downburst", 30, &[6,7,5,-6,7,-6,6,7,6], &[1,3,5,8], &[1,2,5,7], &[0,3,6,8], 0x864e9a),
    course("Skywire", 33, &[7,-6,-6,-7,6,-7,-6,-6,7], &[0,2,4,6], &[1,3,4,6,8], &[0,2,5,7], 0x864e9a),
    // Level 5
    course("Moonrise", 37, &[7,6,-7,7,6,6,-7,6,-6], &[0,2,4,7], &[1,3,4,6], &[0,2,5,7,8], 0x5454a8),
    course("Eclipse", 32, &[6,-7,6,7,7,-7,6,-6,7], &[1,3,4,6,8], &[1,3,5,7], &[0,2,4,6,8], 0x5454a8),
    course("Night Rail", 32, &[7,-6,-7,-6,-6,-7,6,-7,7], &[0,2,3,5,7], &[1,3,4,6,7], &[0,2,5,8], 0x5454a8),
    course("Orbit", 34, &[6,7,7,-6,6,-7,7,6,6,-7], &[1,2,4,6,8], &[1,3,5,6,9], &[0,2,4,7,8], 0x5454a8),
    course("Dark Star", 35, &[7,7,-6,6,-7,6,7,6,-6,7], &[0,2,4,6,9], &[1,2,4,7,9], &[0,3,5,6,8], 0x5454a8),
    course("Black Ice", 35, &[6,-7,7,6,7,-6,6,7,7,-7], &[0,1,3,5,7,9], &[1,3,4,6,9], &[0,2,5,7,8], 0x5454a8),
    // Level 6
    course("Solar Flare", 39, &[7,-7,-6,-7,7,-6,6,-7,-7,-6], &[1,2,4,6,8,9], &[1,3,4,6,8], &[0,2,5,7,9], 0xac5048),
    course("Inferno", 34, &[7,6,-7,7,6,7,-6,7,6,7], &[0,1,3,4,6,8], &[1,3,5,6,8], &[0,2,4,7,9], 0xac5048),
    course("Razor Rim", 35, &[6,-7,7,-7,6,7,7,-6,7,-7], &[0,2,3,5,7,9], &[1,2,4,5,7,9], &[0,3,6,8], 0xac5048),
    course("Red Shift", 37, &[7,7,-6,7,-7,6,7,6,-7,7,6], &[0,1,3,5,7,9], &[1,3,4,6,7,9], &[0,2,5,8,10], 0xac5048),
    course("Supernova", 40, &[7,-6,7,7,7,-7,6,-7,7,6,7], &[0,2,4,5,7,8,10], &[1,2,4,6,8,9], &[0,3,5,7,10], 0xac5048),
    course("Zenith", 41, &[7,-7,-7,-7,7,-7,-7,-7,7,-7,7], &[0,1,3,4,6,8,10], &[1,3,4,6,7,9], &[0,2,5,8,10], 0xac5048),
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
    fn player(&self) -> Ball {
        if self.ticks <= 5 * HZ {
            Ball::Warning
        } else {
            Ball::Player
        }
    }

    pub(super) fn timer_flash(&self) -> bool {
        // Start each displayed second with a bright half-second. Using the
        // race clock keeps the flash still during pauses and course clears.
        self.player() == Ball::Warning && self.ticks > 0 && (self.ticks - 1) % HZ >= HZ / 2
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
        let braking = input.fire && !ice;
        let drag = if braking {
            14.
        } else if ice {
            0.32
        } else {
            1.32
        };
        let thrust = if ice { 5.5 } else { 12. };
        // Each sheet drops slightly along screen Y. Static friction holds a stopped ball.
        let gravity = if self.velocity.length() > 0.18 && !braking {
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
        // Only the tile under the marble counts at the finish. Keep the
        // wider checkpoint area at bends so players can cut corners.
        let finish = self.turns.len() - 1;
        if self.pos.round() == self.turns[finish] {
            self.checkpoint = finish;
            return Outcome::Clear;
        }
        for i in (self.checkpoint + 1..finish).rev() {
            if (self.turns[i] - self.pos).abs().max_element() < 0.94 {
                self.checkpoint = i;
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
const SLAB_HEIGHT: f32 = 54.;
fn slab(s: &mut Scene, p: Vec2, col: u32, glass: bool) {
    // The launcher thumbnail has no landscape texture.
    let face = if glass { Scene::platform_face } else { quad };
    let down = vec2(0., SLAB_HEIGHT);
    let front = p + vec2(0., 32.);
    for sign in [-1., 1.] {
        let side = p + vec2(sign * 49., 0.);
        face(
            s,
            [side, front, front + down, side + down],
            2. + p.y * 0.01,
            if sign < 0. { 0x232343 } else { 0x363463 },
        );
        s.beam(side + down * 0.76, front + down * 0.76, 1.6, 12., 0x9272ff);
    }
    diamond(s, p, 1.01, 20., 0x183152);
    let a = vec2(49. * 0.96, 0.);
    let b = vec2(0., 32. * 0.96);
    face(s, [p - b, p + a, p + b, p - a], 21., col);
}
// A circular contact patch on the track. Both projections use the same
// dark core and feathered rim, offset away from the upper-left light.
fn shadow_patch(mut triangle: impl FnMut([Vec2; 3], [f32; 3])) {
    let mut a = Vec2::X;
    for i in 1..=24 {
        let b = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 24.);
        let (u, v) = (a * 0.64, b * 0.64);
        triangle([Vec2::ZERO, u, v], [0.8, 0.52, 0.52]);
        triangle([u, a, b], [0.52, 0., 0.]);
        triangle([u, b, v], [0.52, 0., 0.52]);
        a = b;
    }
}

fn shadow(s: &mut Scene, p: Vec2, r: f32, z: f32) {
    shadow_patch(|points, opacity| {
        s.relief_triangle(
            points.map(|q| (p + (q + vec2(0.22, 0.08)) * vec2(1., 32. / 49.) * r * 1.12).extend(z)),
            opacity.map(|a| crate::model::color(0x081229, a)),
            [0.; 3],
        );
    });
}

// The discriminants also select the reflected material in ice.wgsl.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ball {
    Player = 0,
    Sentry = 1,
    Warning = 2,
}

fn ball(s: &mut Scene, p: Vec2, r: f32, angle: f32, kind: Ball, z: f32) {
    let colors = match kind {
        Ball::Player => [0x05205e, 0x0848ac, 0x0089e7, 0x26cdfa, 0x91f9ff],
        Ball::Sentry => [0x50142d, 0xa52548, 0xe73954, 0xff7460, 0xffb080],
        Ball::Warning => [0x713505, 0xc66b04, 0xffb409, 0xffdb42, 0xfff6ae],
    };
    for (i, c) in colors.into_iter().enumerate() {
        let u = i as f32 / 5.;
        disk(
            s,
            p - vec2(0.27, 0.46) * r * u,
            r * (1. - u * 0.62),
            z + i as f32 * 0.5,
            c,
        );
    }
    let mark = p + Vec2::from_angle(angle) * r * 0.55;
    disk(
        s,
        mark,
        0.17 * r,
        z + 3.5,
        if kind == Ball::Sentry {
            0x46112a
        } else {
            0xeaffff
        },
    );
    disk(s, p - vec2(0.31, 0.45) * r, r * 0.21, z + 4., 0xffffff);
    disk(s, p + vec2(0.12, -0.63) * r, r * 0.08, z + 4.5, 0xffffff);
}
// Short streaks mark the lip, even when the marble drops behind a bridge.
fn edge_sparks(u: f32, mut draw: impl FnMut(Vec2, Vec2, f32, u32)) {
    let age = u * 1.6;
    if age >= 1. {
        return;
    }
    for i in 0..10 {
        let dir = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 10.);
        let tip = dir * (0.24 + (1. - (1. - age).powi(2)) * if i % 2 == 0 { 0.63 } else { 0.48 });
        draw(
            tip - dir * (0.19 * (1. - age)),
            tip,
            1. - age,
            if i % 2 == 0 { GOLD } else { 0xff8550 },
        );
    }
}

impl Race {
    fn fall_progress(&self, hit: Option<Impact<Vec2>>) -> Option<f32> {
        // A timeout also uses Impact, but the marble is still on the track.
        if hit.is_none() && self.ticks > 0 {
            return None;
        }
        self.tile()
            .is_none()
            .then(|| hit.map_or(1., |h| h.progress))
    }

    fn left_front_edge(&self) -> bool {
        // Both positive grid axes point toward the camera. Use the crossed
        // tile boundary, since a glancing exit can travel up the screen.
        let previous = (self.pos - self.velocity * STEP).round();
        let crossed = self.pos.round() - previous;
        crossed.x + crossed.y > 0.
    }

    fn drift(&self, u: f32) -> Vec2 {
        self.velocity * (0.36 * u)
    }

    // Draw on the actual tile tops so reflections stop at gaps and seams.
    fn reflections(
        &self,
        t: f32,
        show_player: bool,
        mut draw: impl FnMut([Vec2; 4], Vec2, f32, Ball),
    ) {
        let mut reflect = |pos: Vec2, spin: f32, kind: Ball| {
            for tile in &self.tiles {
                if !tile.ice || tile.p.distance_squared(pos) > 4. {
                    continue;
                }
                let corners = [Vec2::NEG_ONE, vec2(1., -1.), Vec2::ONE, vec2(-1., 1.)]
                    .map(|corner| tile.p + corner * 0.48);
                draw(corners, pos, spin, kind);
            }
        };
        if show_player {
            reflect(self.pos, self.spin, self.player());
        }
        for &patrol in &self.guards {
            reflect(self.guard(patrol), t * 5., Ball::Sentry);
        }
    }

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
                true,
            );
        }
        let fall = self.fall_progress(hit);
        self.reflections(t, fall.is_none(), |corners, pos, spin, kind| {
            s.ice_reflection(
                corners.map(at),
                at(pos),
                if kind == Ball::Sentry { 17. } else { 19. },
                spin,
                kind as u8,
            );
        });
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
            shadow(s, p, 17., 45.);
            ball(s, p - Vec2::Y * 15., 17., t * 5., Ball::Sentry, 110.);
        }
        if let Some(u) = fall {
            edge_sparks(u, |a, b, fade, col| {
                crate::model::streak(
                    s,
                    CENTER + project(a),
                    CENTER + project(b),
                    4.,
                    130.,
                    crate::model::color(col, fade),
                );
            });
            if u < 0.99 {
                let drop = u * u * 300.;
                let p = CENTER + project(self.drift(u)) + Vec2::Y * (drop - 17.);
                // Front falls pass above the side faces (through z=12)
                // but below any nearer paving (z=20) once clear of the rim.
                let z = if drop < 17. {
                    110.
                } else if self.left_front_edge() && drop < 17. + SLAB_HEIGHT + 19. {
                    if drop < 36. { 110. } else { 13. }
                } else {
                    -10.
                };
                ball(
                    s,
                    p,
                    19. * (1. - u * u),
                    self.spin + u * 6.,
                    self.player(),
                    z,
                );
            }
        } else {
            shadow(s, CENTER, 19., 48.);
            ball(
                s,
                CENTER - Vec2::Y * 17.,
                19.,
                self.spin,
                self.player(),
                110.,
            );
            if let Some(timeout) = hit {
                impact(s, timeout);
            }
        }
    }
}
pub(super) fn attract(s: &mut Scene, x: f32, t: f32) {
    let p = vec2(x, 367.);
    for i in -1..=1 {
        slab(s, p + project(Vec2::X * i as f32), 0x448ea9, false);
    }
    ball(
        s,
        p + project(Vec2::X * (t * 1.5).sin() * 0.86) - Vec2::Y * 28.,
        34.,
        t * 4.,
        Ball::Player,
        110.,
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
    fn reflections_are_clipped_to_ice_and_stop_during_a_fall() {
        let count = |race: &Race, show_player| {
            let mut faces = 0;
            race.reflections(0., show_player, |corners, _, _, kind| {
                let tile = (corners[0] + corners[2]) * 0.5;
                assert!(race.tiles.iter().any(|t| t.p == tile && t.ice));
                assert!(
                    corners
                        .iter()
                        .all(|p| (*p - tile).abs().max_element() < 0.5)
                );
                if kind != Ball::Sentry {
                    faces += 1;
                }
            });
            faces
        };
        assert_eq!(count(&Race::new(1), true), 0);
        let mut glacier = Race::new(3);
        glacier.pos = vec2(3., 0.);
        assert!(count(&glacier, true) > 0);
        assert_eq!(count(&glacier, false), 0);
    }

    #[test]
    fn final_seconds_flash_until_a_clock_is_collected() {
        let mut race = Race::new(1);
        let mut events = Events::default();
        race.ticks = 5 * HZ + 1;
        assert_eq!(race.player(), Ball::Player);
        assert!(!race.timer_flash());
        race.step(&Input::default(), &mut events);
        assert_eq!(race.player(), Ball::Warning);
        assert!(race.timer_flash());
        for _ in 0..HZ / 2 {
            race.step(&Input::default(), &mut events);
        }
        assert_eq!(race.seconds(), 5);
        assert_eq!(race.player(), Ball::Warning);
        assert!(!race.timer_flash());
        race.ticks = 4 * HZ;
        assert!(race.timer_flash());
        race.pos = race.clocks[0];
        race.step(&Input::default(), &mut events);
        assert_eq!(race.seconds(), 7);
        assert_eq!(race.player(), Ball::Player);
        assert!(!race.timer_flash());
        race.ticks = 0;
        assert!(!race.timer_flash());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "needs a graphics adapter"]
    fn timer_flashes_between_seconds_without_changing_the_marble() {
        use crate::render::Gpu;
        let gpu =
            futures_lite::future::block_on(Gpu::new(&wgpu::Instance::default(), None, 1200, 800));
        let mut c = Cabinet::preview(Kind::Marble, 3, Some(0.8));
        let [normal, bright, dim] = [6 * HZ, 5 * HZ, 5 * HZ - HZ / 2].map(|ticks| {
            let World::Marble(r) = &mut c.world else {
                unreachable!()
            };
            r.ticks = ticks;
            let img = gpu.screenshot(c.render(&gpu, 1200, 800), 1200, 800);
            img.save_png(format!("target/marble-warning-{ticks}.png"))
                .unwrap();
            img
        });
        assert_ne!(normal.pixel(600, 333), bright.pixel(600, 333));
        assert_eq!(bright.pixel(600, 333), dim.pixel(600, 333));
        assert_ne!(bright.pixel(94, 48), dim.pixel(94, 48));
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
        assert_eq!(r.next(7).ticks, Race::new(7).ticks + 10 * HZ);
    }

    #[test]
    fn finish_requires_the_marble_to_roll_onto_the_checkered_tile() {
        for direction in [Vec2::X, Vec2::Y, Vec2::ONE, vec2(1., -1.)] {
            for side in [-1., 1.] {
                let mut race = Race::new(1);
                let mut events = Events::default();
                let finish = race.turns.len() - 1;
                let approach = direction * side;
                race.checkpoint = finish - 1;
                race.pos = race.turns[finish] + approach * 0.51;
                assert!(matches!(
                    race.step(&Input::default(), &mut events),
                    Outcome::Play
                ));
                assert_eq!(race.checkpoint, finish - 1);
                assert_eq!(events.points, 0);
                race.velocity = -approach * 3.;
                assert!(matches!(
                    race.step(&Input::default(), &mut events),
                    Outcome::Clear
                ));
                assert_eq!(race.checkpoint, finish);
            }
        }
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
    fn brake_cannot_slow_the_marble_or_cancel_the_slope_on_ice() {
        let run = |fire| {
            let mut r = Race::new(3);
            r.pos = vec2(3., 0.);
            r.velocity = Vec2::X * 4.;
            let mut e = Events::default();
            for _ in 0..HZ / 4 {
                assert!(r.tile().unwrap().ice);
                r.step(
                    &Input {
                        fire,
                        ..Input::default()
                    },
                    &mut e,
                );
            }
            (r.pos, r.velocity)
        };
        let coast = run(false);
        assert!(coast.1.x > 4.);
        assert_eq!(run(true), coast);
    }

    #[test]
    fn braking_reduces_slide_and_sentries_knock_the_ball_away() {
        let mut r = Race::new(3);
        let mut events = Events::default();
        r.pos = vec2(1., 0.);
        assert!(!r.tile().unwrap().ice);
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
        assert_eq!(race.next(2).ticks, race.ticks + Race::new(2).ticks);
        assert_eq!(e.points, 250);
    }
    #[test]
    fn glancing_falls_use_the_crossed_edge() {
        for side in [-1., 1.] {
            let mut race = Race::new(1);
            race.pos = vec2(3., 1.49 * side);
            race.velocity = vec2(-4., 2.) * side;
            assert!(matches!(
                race.step(&Input::default(), &mut Events::default()),
                Outcome::Crash(_)
            ));
            assert_eq!(race.left_front_edge(), side > 0.);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn edge_fall(side: f32) -> Cabinet {
        let mut c = Cabinet::new(Kind::Marble, 1);
        c.start();
        let World::Marble(r) = &mut c.world else {
            unreachable!()
        };
        r.pos = vec2(3., side * 1.49);
        r.velocity = Vec2::Y * (side * 2.);
        c.step();
        c
    }

    #[cfg(any(target_os = "linux", target_os = "windows"))]
    #[test]
    #[ignore = "needs a graphics adapter"]
    fn vr_falls_respect_both_edges() {
        use crate::{render::Gpu, vr};
        let gpu = futures_lite::future::block_on(Gpu::new(
            &wgpu::Instance::default(),
            None,
            vr::BOARD[0],
            vr::BOARD[1],
        ));
        let mut c = edge_fall(-1.);
        let [early, below, gone] = [0.15, 0.5, 1.].map(|u| {
            c.hit.as_mut().unwrap().progress = u;
            let scene = c.render_view(&gpu, 1200, 800, true);
            vr::preview(&gpu, scene, "marble", 0.)
        });
        let mut c = edge_fall(1.);
        c.hit.as_mut().unwrap().progress = 0.35;
        let scene = c.render_view(&gpu, 1200, 800, true);
        let front = vr::preview(&gpu, scene, "marble", 0.);
        let ball = front.pixel(592, 431).unwrap();
        assert!(ball.blue() > ball.red() + 60);
        assert_ne!(early.pixel(603, 402), gone.pixel(603, 402));
        for y in 438..461 {
            for x in 598..623 {
                assert_eq!(below.pixel(x, y), gone.pixel(x, y));
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "needs a graphics adapter"]
    fn falling_marble_passes_in_front_of_near_faces_and_behind_far_edges() {
        use crate::render::Gpu;
        let gpu =
            futures_lite::future::block_on(Gpu::new(&wgpu::Instance::default(), None, 1200, 800));
        let mut c = edge_fall(-1.);
        let mut render = |u| {
            c.hit.as_mut().unwrap().progress = u;
            let scene = c.render(&gpu, 1200, 800);
            gpu.screenshot(scene, 1200, 800)
        };
        let early = render(0.15);
        let below = render(0.5);
        let gone = render(1.);
        assert_ne!(early.pixel(605, 336), gone.pixel(605, 336));
        // The projected path crosses the tiles directly below the back edge.
        for y in 395..424 {
            for x in 601..634 {
                assert_eq!(below.pixel(x, y), gone.pixel(x, y));
            }
        }
        let mut c = edge_fall(1.);
        for u in [0.28, 0.4, 0.5] {
            c.hit.as_mut().unwrap().progress = u;
            let frame = gpu.screenshot(c.render(&gpu, 1200, 800), 1200, 800);
            let World::Marble(r) = &c.world else {
                unreachable!()
            };
            let p = CENTER + project(r.drift(u)) + Vec2::Y * (300. * u * u - 17.);
            let color = frame.pixel(p.x as u32, p.y as u32).unwrap();
            assert!(color.blue() > 200 && color.red() < 170, "{u}: {color:?}");
        }
        // Farther down, the same fall passes behind a different bridge.
        let [behind, gone] = [0.72, 1.].map(|u| {
            c.hit.as_mut().unwrap().progress = u;
            gpu.screenshot(c.render(&gpu, 1200, 800), 1200, 800)
        });
        assert_eq!(behind.pixel(575, 505), gone.pixel(575, 505));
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
