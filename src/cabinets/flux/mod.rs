//! Flux Fence. Riders and trails use grid vertices. Territory belongs to cells.
mod art;
mod backdrop;
use super::{Events, Input, Outcome, STEP};
pub(super) use art::attract;
pub(super) use backdrop::{backdrop, draw_button};
use glam::{IVec2, Vec2, ivec2, vec2};
use std::collections::HashSet;

const W: i32 = 64;
const H: i32 = 56;
const AREA: usize = (W * H) as usize;
const GOAL: usize = 75;
const PITCH: f32 = 10.5;
const ORIGIN: Vec2 = vec2(264., 120.);
const DIRECTIONS: [IVec2; 4] = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];
// Grid cells per second. A full-height cut takes 5 s or 3.5 s.
const RIM_SPEED: f32 = 20.;
const SLOW_SPEED: f32 = 11.2;
const FAST_SPEED: f32 = 16.;
const FUSE_SPEED: f32 = 15.;
const RADIUS: f32 = 5.;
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
    tail: [IVec2; 4],
}
impl Spark {
    fn new(pos: IVec2, dir: IVec2) -> Self {
        Self {
            pos,
            dir,
            tail: [pos; 4],
        }
    }
    fn center(&self, clock: f32) -> Vec2 {
        self.tail[0].as_vec2().lerp(self.pos.as_vec2(), clock)
    }
}
pub(super) struct Field {
    claimed: Vec<bool>,
    count: usize,
    rail: Vec<(IVec2, IVec2)>,
    player: IVec2,
    previous: IVec2,
    checkpoint: IVec2,
    trail: Vec<IVec2>,
    charged: bool,
    core: Vec2,
    velocity: Vec2,
    phase: f32,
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
            previous: START,
            checkpoint: START,
            trail: vec![],
            charged: false,
            core: vec2(48., 13.),
            wake: Default::default(),
            velocity: vec2(-0.8, 0.6),
            phase: (level - 1) as f32 * 2.4,
            sparks: vec![
                Spark::new(ivec2(24, 0), IVec2::NEG_X),
                Spark::new(ivec2(40, 0), IVec2::X),
            ],
            stars: vec![ivec2(12, 12), ivec2(24, 47), ivec2(53, 38)],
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
        if level == 1 {
            s.sparks.truncate(1);
            s.velocity = Vec2::from_angle(0.64);
        }
        if level.is_multiple_of(2) {
            s.core.x = W as f32 - s.core.x;
            s.velocity.x = -s.velocity.x;
            for p in &mut s.stars {
                p.x = W - 1 - p.x;
            }
        }
        if level >= 3 {
            s.sparks.push(Spark::new(ivec2(W, 30), IVec2::Y));
        }
        if level >= 6 {
            s.sparks.push(Spark::new(ivec2(0, 30), IVec2::Y));
        }
        s.outline();
        s
    }
    pub(super) fn launch(&mut self, ready_seconds: f32) {
        // Vary the opening with the time spent on the start screen. Demos
        // and previews start immediately and keep the same opening.
        self.phase += ready_seconds;
        self.velocity = Vec2::from_angle(ready_seconds * 2.).rotate(self.velocity);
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
        self.previous = self.player;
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
                self.sparks[i] = Spark::new(far, self.sparks[i].dir);
            } else {
                self.sparks[i].tail = [self.sparks[i].pos; 4];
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
    // Ease into the first three fields, increasing pressure during each one.
    fn pace(&self) -> f32 {
        let stage = (self.level - 1).min(10) as f32;
        0.65 + 0.13 * stage.min(3.)
            + 0.055 * (stage - 3.).max(0.)
            + 0.10 * (self.time / 60.).min(1.)
    }
    fn drift(&mut self) {
        // Alternate tight hooks with long, quick sweeps. The most abrupt
        // changes in heading happen during the slower part of a sweep.
        let t = self.time + self.phase;
        let pulse = (t * 3.7).sin() * 0.6 + (t * 1.39).cos() * 0.4;
        let speed = (18.5 + 8.5 * pulse) * self.pace();
        let turn = ((t * 2.9).sin() * 1.9 + (t * 5.3).cos() * 1.3) * (1. - 0.55 * pulse);
        self.velocity = Vec2::from_angle(turn * STEP).rotate(self.velocity);
        for axis in 0..2 {
            let mut next = self.core;
            next[axis] += self.velocity[axis] * speed * STEP;
            if self.blocked(next) {
                self.velocity[axis] *= -1.;
            } else {
                self.core = next;
            }
        }
    }
    fn patrol(&mut self) {
        for i in 0..self.sparks.len() {
            let Spark { pos, dir, .. } = self.sparks[i];
            for d in [dir, dir.perp(), -dir.perp(), -dir] {
                if self.edge(pos, pos + d) {
                    let spark = &mut self.sparks[i];
                    spark.tail.rotate_right(1);
                    spark.tail[0] = pos;
                    spark.pos = pos + d;
                    spark.dir = d;
                    break;
                }
            }
        }
    }
    fn struck(&self, p: IVec2) -> bool {
        self.grace <= 0.
            && self
                .sparks
                .iter()
                .any(|s| s.center(self.spark_clock).distance_squared(p.as_vec2()) < 1.3 * 1.3)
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
        self.previous = self.player;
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
        self.wake.truncate(36);
        self.drift();
        if let Some(p) = self.trail.windows(2).find_map(|e| self.contact(e[0], e[1])) {
            return Outcome::Crash(p);
        }
        self.spark_clock += STEP * 13. * self.pace();
        if self.spark_clock >= 1. {
            self.spark_clock -= 1.;
            self.patrol();
        }
        if self.struck(self.player) {
            return Outcome::Crash(screen(self.player));
        }
        let draw = input.fire || input.draw_button;
        if !self.trail.is_empty() {
            // Releasing Draw commits the rest of this cut to fast travel.
            self.charged &= draw;
            self.idle += STEP;
            if self.idle > 1. || self.fuse > 0. {
                self.fuse += STEP * FUSE_SPEED;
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
            self.previous = self.player;
            return Outcome::Play;
        }
        self.move_clock += STEP
            * if self.trail.is_empty() {
                RIM_SPEED
            } else if self.charged {
                SLOW_SPEED
            } else {
                FAST_SPEED
            };
        if self.move_clock < 1. {
            return Outcome::Play;
        }
        self.move_clock -= 1.;
        self.previous = self.player;
        let dir = if d.x != 0 { ivec2(d.x, 0) } else { d };
        self.travel(dir, draw, events)
    }
    pub(super) fn demo(&self) -> Input {
        // Bisect quickly, then hold Draw down the middle of the open half.
        let d = if self.count == 0 {
            IVec2::NEG_Y
        } else if self.player.x < 48 && self.player.y == 0 {
            IVec2::X
        } else {
            IVec2::Y
        };
        Input {
            up: d.y < 0,
            down: d.y > 0,
            left: d.x < 0,
            right: d.x > 0,
            fire: self.trail.is_empty() || self.percent() == 50,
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
    fn opening_routes_leave_time_to_turn() {
        let mut survived = [0; 4];
        for delay in 0..60 {
            for (route, successes) in survived.iter_mut().enumerate() {
                let mut f = Field::new(1);
                f.launch(delay as f32 * 0.173);
                let mut e = Events::default();
                for tick in 0..660 {
                    let left = route >= 2 && f.player.y <= H - 14;
                    let input = Input {
                        up: !left,
                        left,
                        fire: route % 2 == 0 || tick < 30,
                        ..Default::default()
                    };
                    if matches!(f.step(&input, &mut e), Outcome::Crash(_)) {
                        break;
                    }
                    if f.count > 0 {
                        *successes += 1;
                        break;
                    }
                }
            }
        }
        eprintln!("Safe openings out of 60: {survived:?}");
        assert!(survived[1] > 30 && survived[3] >= 50);
    }

    #[test]
    fn pressure_rises_with_time_and_stage() {
        let mut opening = Field::new(1);
        assert_eq!(opening.sparks.len(), 1);
        let start = opening.pace();
        opening.time = 60.;
        assert!(start < opening.pace() && opening.pace() < Field::new(2).pace());
        for stage in 1..11 {
            assert!(Field::new(stage).pace() < Field::new(stage + 1).pace());
        }
    }
    #[test]
    fn demo_uses_both_speeds_and_clears_the_opening_field() {
        let mut f = Field::new(1);
        let mut e = Events::default();
        let mut cuts = vec![];
        for _ in 0..(16 * 120) {
            let area = f.count;
            let result = f.step(&f.demo(), &mut e);
            if f.count > area {
                cuts.push(f.charged);
            }
            match result {
                Outcome::Crash(p) => panic!("demo crashed at {p:?} after {}s", f.time),
                Outcome::Clear => {
                    assert!(cuts.contains(&true) && cuts.contains(&false));
                    return;
                }
                Outcome::Play => {}
            }
        }
        panic!("demo stalled at {:?}", f.player);
    }

    #[test]
    fn pointer_draw_releases_off_button_and_respects_pause_and_keys() {
        let mut c = Cabinet::new(Kind::Flux, 1);
        c.pointer(backdrop::BUTTON);
        assert!(!c.interactive());
        c.key(KeyCode::Enter, &Key::Named(NamedKey::Enter), true);
        assert!(c.interactive());
        c.mouse(true);
        c.key(KeyCode::ArrowUp, &Key::Named(NamedKey::ArrowUp), true);
        for _ in 0..24 {
            c.step();
        }
        assert!(matches!(&c.world, World::Flux(f) if !f.trail.is_empty() && f.charged));
        c.pointer(Vec2::ZERO);
        c.key(KeyCode::Space, &Key::Named(NamedKey::Space), true);
        c.mouse(false);
        c.step();
        assert!(matches!(&c.world, World::Flux(f) if f.charged));
        c.key(KeyCode::Space, &Key::Named(NamedKey::Space), false);
        c.step();
        assert!(matches!(&c.world, World::Flux(f) if !f.charged));
        c.pointer(backdrop::BUTTON);
        c.mouse(true);
        c.pause();
        c.mouse(true);
        assert!(!c.input.draw_button);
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
        assert_eq!(f.player, ivec2(W / 2 - 12, H));
        run(&mut f, &mut e, IVec2::NEG_Y, H);
        assert_eq!(f.count, ((W / 2 - 12) * H + 12 * 14) as usize);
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
            // This opening leaves room for either speed on the same side.
            f.launch(0.6);
            for tick in 1..=700 {
                let input = Input {
                    up: true,
                    fire: !release || tick != 20,
                    ..Default::default()
                };
                assert!(matches!(f.step(&input, &mut e), Outcome::Play));
                if f.count > 0 {
                    return (tick, e.points);
                }
            }
            panic!("cut never closed");
        }
        let (slow, bonus) = cut(false);
        let (fast, normal) = cut(true);
        assert!((415..430).contains(&fast));
        assert!((590..605).contains(&slow));
        assert_eq!(bonus - 1000, 2 * (normal - 1000));
    }

    #[test]
    fn exactly_three_quarters_clears_and_the_core_decides_the_side() {
        let mut f = Field::new(1);
        let mut e = Events::default();
        f.core = vec2(9., 24.);
        run(&mut f, &mut e, IVec2::NEG_X, W / 4);
        run(&mut f, &mut e, IVec2::NEG_Y, H - 1);
        assert!(matches!(
            f.travel(IVec2::NEG_Y, false, &mut e),
            Outcome::Clear
        ));
        assert_eq!(f.percent(), 75);
        assert!(!f.free(ivec2(W / 4, 0)));
        assert!(f.free(ivec2(W / 4 - 1, 0)));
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
        f.core = vec2(33., 49.5);
        assert!(matches!(
            f.step(&Input::default(), &mut e),
            Outcome::Crash(_)
        ));
        f.respawn();
        assert_eq!(f.player, START);
        assert_eq!(e.points, 0);
        f.core = vec2(53., 24.);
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
        c.time = 0.6;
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
        for _ in 0..430 {
            c.step();
        }
        let World::Flux(f) = &mut c.world else {
            unreachable!()
        };
        assert_eq!(f.percent(), 50);
        let points = c.events.points;
        f.sparks[0] = Spark::new(f.player, IVec2::X);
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
