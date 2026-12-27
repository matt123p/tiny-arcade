//! Flux Fence. Riders and trails use grid vertices. Territory belongs to cells.
mod art;
use super::{Events, Input, Outcome, STEP};
pub(super) use art::{attract, backdrop};
use glam::{IVec2, Vec2, ivec2, vec2};
use std::collections::HashSet;

const W: i32 = 88;
const H: i32 = 48;
const AREA: usize = (W * H) as usize;
const GOAL: usize = 75;
const PITCH: f32 = 12.;
const ORIGIN: Vec2 = vec2(72., 126.);
const DIRECTIONS: [IVec2; 4] = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];
const RADIUS: f32 = 2.3;
const START: IVec2 = ivec2(W / 2, H);

fn screen(p: IVec2) -> Vec2 {
    ORIGIN + p.as_vec2() * PITCH
}
fn index(p: IVec2) -> usize {
    (p.y * W + p.x) as usize
}
fn cell(i: usize) -> IVec2 {
    ivec2(i as i32 % W, i as i32 / W)
}

// The two cells sharing a unit edge, independent of the direction of travel.
fn sides(a: IVec2, b: IVec2) -> (IVec2, IVec2) {
    let p = a.min(b);
    (p, p - if a.x == b.x { IVec2::X } else { IVec2::Y })
}

struct Spark {
    pos: IVec2,
    dir: IVec2,
}
pub(super) struct Field {
    claimed: Vec<bool>,
    count: usize,
    rail: Vec<(IVec2, IVec2)>,
    player: IVec2,
    checkpoint: IVec2,
    trail: Vec<IVec2>,
    charged: bool,
    core: Vec2,
    velocity: Vec2,
    wake: std::collections::VecDeque<Vec2>,
    sparks: Vec<Spark>,
    stars: Vec<IVec2>,
    level: u32,
    time: f32,
    move_clock: f32,
    spark_clock: f32,
    idle: f32,
    fuse: f32,
    grace: f32,
    flash: f32,
    latest: Vec<usize>,
}
impl Field {
    pub(super) fn new(level: u32) -> Self {
        let mut s = Self {
            claimed: vec![false; AREA],
            count: 0,
            rail: vec![],
            player: START,
            checkpoint: START,
            trail: vec![],
            charged: false,
            core: vec2(63., 10.),
            wake: Default::default(),
            velocity: vec2(6., 4.) * (1. + 0.11 * (level - 1).min(10) as f32),
            sparks: vec![Spark {
                pos: ivec2(0, 15),
                dir: IVec2::Y,
            }],
            stars: vec![ivec2(15, 11), ivec2(34, 37), ivec2(72, 32)],
            level,
            time: 0.,
            move_clock: 0.,
            spark_clock: 0.,
            idle: 0.,
            fuse: 0.,
            grace: 1.5,
            flash: 0.,
            latest: vec![],
        };
        if level.is_multiple_of(2) {
            s.core.x = W as f32 - s.core.x;
            s.velocity.x = -s.velocity.x;
            for p in &mut s.stars {
                p.x = W - 1 - p.x;
            }
        }
        if level >= 2 {
            s.sparks.push(Spark {
                pos: ivec2(W, 6),
                dir: IVec2::NEG_Y,
            });
        }
        if level >= 5 {
            s.sparks.push(Spark {
                pos: ivec2(30, 0),
                dir: IVec2::X,
            });
        }
        s.outline();
        s
    }
    pub(super) fn percent(&self) -> usize {
        self.count * 100 / AREA
    }
    fn free(&self, p: IVec2) -> bool {
        (0..W).contains(&p.x) && (0..H).contains(&p.y) && !self.claimed[index(p)]
    }
    fn edge(&self, a: IVec2, b: IVec2) -> bool {
        let (l, r) = sides(a, b);
        self.free(l) != self.free(r)
    }
    fn boundary(&self, p: IVec2) -> bool {
        DIRECTIONS.iter().any(|&d| self.edge(p, p + d))
    }
    fn outline(&mut self) {
        self.rail.clear();
        for y in 0..=H {
            for x in 0..=W {
                let a = ivec2(x, y);
                for d in [IVec2::X, IVec2::Y] {
                    if self.edge(a, a + d) {
                        self.rail.push((a, a + d));
                    }
                }
            }
        }
    }
    fn capture(&mut self, events: &mut Events) -> Outcome {
        // Flood from the core across every open edge. All unreachable cells
        // are sealed, even for a winding cut around an earlier indentation.
        let mut walls = HashSet::new();
        for pair in self.trail.windows(2) {
            let (l, r) = sides(pair[0], pair[1]);
            walls.insert((l, r));
            walls.insert((r, l));
        }
        let start = self.core.floor().as_ivec2();
        let mut seen = vec![false; AREA];
        let mut stack = vec![start];
        seen[index(start)] = true;
        while let Some(p) = stack.pop() {
            for d in DIRECTIONS {
                let q = p + d;
                if self.free(q) && !seen[index(q)] && !walls.contains(&(p, q)) {
                    seen[index(q)] = true;
                    stack.push(q);
                }
            }
        }
        self.latest.clear();
        for (i, &reachable) in seen.iter().enumerate() {
            if !reachable && !self.claimed[i] {
                self.claimed[i] = true;
                self.latest.push(i);
            }
        }
        self.count += self.latest.len();
        self.flash = 0.5;
        self.outline();
        self.checkpoint = self.player;
        self.trail.clear();
        let mut points = self.latest.len() as u32 * if self.charged { 10 } else { 5 };
        self.stars.retain(|&p| {
            if self.claimed[index(p)] {
                points += 500;
                events
                    .bursts
                    .push((screen(p) + Vec2::splat(PITCH / 2.), 0.));
                false
            } else {
                true
            }
        });
        events.award(points, screen(self.player));
        // Relocate displaced sparks away from the rider and one another.
        for i in 0..self.sparks.len() {
            if !self.boundary(self.sparks[i].pos) {
                let far = self
                    .rail
                    .iter()
                    .map(|&(p, _)| p)
                    .max_by_key(|&p| {
                        let mut distance = (p - self.player).length_squared();
                        for other in &self.sparks[..i] {
                            distance = distance.min((p - other.pos).length_squared());
                        }
                        distance
                    })
                    .unwrap();
                self.sparks[i].pos = far;
            }
        }
        if self.percent() >= GOAL {
            Outcome::Clear
        } else {
            Outcome::Play
        }
    }
    fn contact(&self, a: IVec2, b: IVec2) -> Option<Vec2> {
        let nearest = self.core.clamp(a.min(b).as_vec2(), a.max(b).as_vec2());
        (self.core.distance_squared(nearest) < RADIUS * RADIUS).then_some(ORIGIN + nearest * PITCH)
    }
    fn blocked(&self, p: Vec2) -> bool {
        let lo = (p - Vec2::splat(RADIUS)).floor().as_ivec2();
        let hi = (p + Vec2::splat(RADIUS)).floor().as_ivec2();
        for y in lo.y..=hi.y {
            for x in lo.x..=hi.x {
                let tile = ivec2(x, y);
                let corner = tile.as_vec2();
                if !self.free(tile)
                    && p.distance_squared(p.clamp(corner, corner + Vec2::ONE)) < RADIUS * RADIUS
                {
                    return true;
                }
            }
        }
        false
    }
    fn drift(&mut self) {
        let turn = (self.time * 1.73).sin() * 0.73 + (self.time * 0.63).cos() * 0.31;
        self.velocity = Vec2::from_angle(turn * STEP).rotate(self.velocity);
        for axis in 0..2 {
            let mut next = self.core;
            next[axis] += self.velocity[axis] * STEP;
            if self.blocked(next) {
                self.velocity[axis] *= -1.;
            } else {
                self.core = next;
            }
        }
    }
    fn patrol(&mut self) {
        for i in 0..self.sparks.len() {
            let Spark { pos, dir } = self.sparks[i];
            for d in [dir, dir.perp(), -dir.perp(), -dir] {
                if self.edge(pos, pos + d) {
                    self.sparks[i] = Spark {
                        pos: pos + d,
                        dir: d,
                    };
                    break;
                }
            }
        }
    }
    fn struck(&self, p: IVec2) -> bool {
        self.grace <= 0. && self.sparks.iter().any(|s| s.pos == p)
    }
    fn travel(&mut self, d: IVec2, draw: bool, events: &mut Events) -> Outcome {
        let next = self.player + d;
        let (l, r) = sides(self.player, next);
        if !self.free(l) && !self.free(r) {
            return Outcome::Play;
        }
        if self.struck(next) {
            return Outcome::Crash(screen(next));
        }
        if self.trail.is_empty() {
            if self.edge(self.player, next) {
                self.player = next;
                return Outcome::Play;
            }
            if !draw {
                return Outcome::Play;
            }
            self.checkpoint = self.player;
            self.charged = true;
            self.trail.push(self.player);
            self.fuse = 0.;
        }
        // Ignore direct reversals so a held key cannot immediately cross the line.
        if self.trail.len() > 1 && next == self.trail[self.trail.len() - 2] {
            return Outcome::Play;
        }
        if let Some(p) = self.contact(self.player, next) {
            return Outcome::Crash(p);
        }
        if self.trail.contains(&next) {
            return Outcome::Crash(screen(next));
        }
        self.idle = 0.;
        self.player = next;
        self.trail.push(next);
        if self.boundary(next) {
            return self.capture(events);
        }
        Outcome::Play
    }
    pub(super) fn respawn(&mut self) {
        self.player = self.checkpoint;
        self.trail.clear();
        self.grace = 2.;
        self.idle = 0.;
        self.fuse = 0.;
        self.move_clock = 0.;
    }
    pub(super) fn step(&mut self, input: &Input, events: &mut Events) -> Outcome {
        self.time += STEP;
        self.flash -= STEP;
        self.grace -= STEP;
        self.wake.push_front(self.core);
        self.wake.truncate(66);
        self.drift();
        if let Some(p) = self.trail.windows(2).find_map(|e| self.contact(e[0], e[1])) {
            return Outcome::Crash(p);
        }
        self.spark_clock += STEP * (5. + self.level.min(10) as f32 * 0.55);
        if self.spark_clock >= 1. {
            self.spark_clock -= 1.;
            self.patrol();
        }
        if self.struck(self.player) {
            return Outcome::Crash(screen(self.player));
        }
        if !self.trail.is_empty() {
            // Releasing Draw commits the rest of this cut to fast travel.
            self.charged &= input.fire;
            self.idle += STEP;
            if self.idle > 1. || self.fuse > 0. {
                self.fuse += STEP * 10.;
                if self.fuse >= (self.trail.len() - 1) as f32 {
                    return Outcome::Crash(screen(self.player));
                }
            }
        }
        let d = ivec2(
            input.right as i32 - input.left as i32,
            input.down as i32 - input.up as i32,
        );
        if d == IVec2::ZERO {
            self.move_clock = 1.;
            return Outcome::Play;
        }
        self.move_clock += STEP
            * if self.trail.is_empty() {
                24.
            } else if self.charged {
                18.
            } else {
                28.
            };
        if self.move_clock < 1. {
            return Outcome::Play;
        }
        self.move_clock -= 1.;
        let dir = if d.x != 0 { ivec2(d.x, 0) } else { d };
        self.travel(dir, input.fire, events)
    }
    pub(super) fn demo(&self) -> Input {
        let sign = if self.level.is_multiple_of(2) { -1 } else { 1 };
        let x = sign * (self.player.x - W / 2);
        let y = self.player.y;
        let right = IVec2::X * sign;
        let d = if self.count == 0 {
            if y == 30 && x < 8 {
                right
            } else if y == 15 && x > 0 {
                -right
            } else {
                IVec2::NEG_Y
            }
        } else if self.percent() < 55 {
            if (y == 0 && x < 16) || (y == 12 && x < 29) {
                right
            } else if x >= 29 {
                IVec2::NEG_Y
            } else {
                IVec2::Y
            }
        } else if y == 0 && x < 34 {
            right
        } else {
            IVec2::Y
        };
        Input {
            up: d.y < 0,
            down: d.y > 0,
            left: d.x < 0,
            right: d.x > 0,
            fire: true,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cabinets::{Cabinet, Kind, Phase, World};
    use winit::keyboard::{Key, KeyCode, NamedKey};

    fn run(f: &mut Field, e: &mut Events, d: IVec2, n: i32) {
        for _ in 0..n {
            assert!(matches!(f.travel(d, true, e), Outcome::Play));
        }
    }

    #[test]
    fn corner_cut_and_reusing_an_existing_rail() {
        let mut f = Field::new(1);
        let mut e = Events::default();
        f.travel(IVec2::NEG_Y, false, &mut e);
        assert_eq!(f.player, START);
        run(&mut f, &mut e, IVec2::NEG_Y, 14);
        run(&mut f, &mut e, IVec2::NEG_X, 12);
        assert_eq!(f.count, 0);
        run(&mut f, &mut e, IVec2::Y, 14);
        assert_eq!(f.count, 12 * 14);
        assert_eq!(e.points, 12 * 14 * 10 + 500);
        assert_eq!(f.stars.len(), 2);
        assert!(f.trail.is_empty());
        // The old bottom edge is now inside the captured region.
        f.travel(IVec2::X, true, &mut e);
        assert_eq!(f.player, ivec2(32, H));
        run(&mut f, &mut e, IVec2::NEG_Y, H);
        assert_eq!(f.count, (32 * H + 12 * 14) as usize);
        assert!(f.free(f.core.floor().as_ivec2()));
        assert!(f.boundary(f.player));
        for _ in 0..600 {
            f.patrol();
            assert!(f.sparks.iter().all(|s| f.boundary(s.pos)));
        }
    }

    #[test]
    fn releasing_draw_trades_the_multiplier_for_speed() {
        fn cut(release: bool) -> (u32, u32) {
            let mut f = Field::new(1);
            let mut e = Events::default();
            for tick in 1..=400 {
                let input = Input {
                    up: true,
                    fire: !release || tick != 20,
                    ..Default::default()
                };
                f.step(&input, &mut e);
                if f.count > 0 {
                    return (tick, e.points);
                }
            }
            panic!("cut never closed");
        }
        let (slow, bonus) = cut(false);
        let (fast, normal) = cut(true);
        assert!(fast < slow);
        assert_eq!(bonus - 1000, 2 * (normal - 1000));
    }

    #[test]
    fn exactly_three_quarters_clears_and_the_core_decides_the_side() {
        let mut f = Field::new(1);
        let mut e = Events::default();
        f.core = vec2(9., 24.);
        run(&mut f, &mut e, IVec2::NEG_X, 22);
        run(&mut f, &mut e, IVec2::NEG_Y, H - 1);
        assert!(matches!(
            f.travel(IVec2::NEG_Y, false, &mut e),
            Outcome::Clear
        ));
        assert_eq!(f.percent(), 75);
        assert!(!f.free(ivec2(22, 0)));
        assert!(f.free(ivec2(21, 0)));
        for _ in 0..4000 {
            f.drift();
            assert!(!f.blocked(f.core));
        }
    }

    #[test]
    fn core_hits_middle_of_trail_and_crossing_or_stalling_is_lethal() {
        let mut f = Field::new(1);
        let mut e = Events::default();
        run(&mut f, &mut e, IVec2::NEG_Y, 12);
        f.core = vec2(45., 40.5);
        assert!(matches!(
            f.step(&Input::default(), &mut e),
            Outcome::Crash(_)
        ));
        f.respawn();
        assert_eq!(f.player, START);
        assert_eq!(e.points, 0);
        f.core = vec2(70., 24.);
        run(&mut f, &mut e, IVec2::NEG_Y, 8);
        run(&mut f, &mut e, IVec2::X, 4);
        run(&mut f, &mut e, IVec2::Y, 3);
        run(&mut f, &mut e, IVec2::NEG_X, 3);
        assert!(matches!(
            f.travel(IVec2::NEG_X, true, &mut e),
            Outcome::Crash(_)
        ));
        f.respawn();
        run(&mut f, &mut e, IVec2::NEG_Y, 3);
        assert!((0..180).any(|_| matches!(f.step(&Input::default(), &mut e), Outcome::Crash(_))));
        assert!(f.fuse > 0.);
    }

    #[test]
    fn pause_freezes_live_cut_and_terminal_spark_offers_initials() {
        let mut c = Cabinet::new(Kind::Flux, 1);
        let key = |c: &mut Cabinet, k| {
            c.key(k, &Key::Named(NamedKey::Enter), true);
        };
        key(&mut c, KeyCode::Enter);
        key(&mut c, KeyCode::Space);
        key(&mut c, KeyCode::ArrowUp);
        for _ in 0..30 {
            c.step();
        }
        key(&mut c, KeyCode::KeyP);
        for _ in 0..400 {
            c.step();
        }
        let World::Flux(f) = &c.world else {
            unreachable!()
        };
        assert!(!f.trail.is_empty() && f.fuse == 0.);
        key(&mut c, KeyCode::KeyP);
        key(&mut c, KeyCode::ArrowUp);
        for _ in 0..330 {
            c.step();
        }
        let World::Flux(f) = &mut c.world else {
            unreachable!()
        };
        assert_eq!(f.percent(), 50);
        let points = c.events.points;
        f.sparks[0].pos = f.player;
        c.lives = 1;
        c.step();
        assert!(c.hit.is_some());
        for _ in 0..150 {
            c.step();
        }
        assert!(c.board.visible());
        assert_eq!(c.phase, Phase::Over);
        assert_eq!(c.events.points, points);
    }
}
