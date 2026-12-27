//! Vector Siege. Positions are metres in the ground plane, north is +Y.
mod wire;
use super::{Events, Input, Outcome, STEP};
use glam::{Vec2, vec2};
use std::f32::consts::TAU;
pub(super) use wire::{SKY, attract};

const LIMIT: f32 = 72.;
const COVER: f32 = 2.3;
const PATROL_ENTRY: f32 = 0.65;
const GUARDIAN_ENTRY: f32 = 1.;
const SHATTER_TIME: f32 = 1.05;
fn heading(a: f32) -> Vec2 {
    vec2(a.sin(), a.cos())
}
fn local(v: Vec2, yaw: f32) -> Vec2 {
    Vec2::from_angle(yaw).rotate(v)
}
fn drive(i: &Input) -> (f32, f32) {
    let [lf, lr, rf, rr] = i.tracks.map(|v| v as i8 as f32);
    let push = i.up as i8 as f32 - i.down as i8 as f32;
    let turn = i.right as i8 as f32 - i.left as i8 as f32;
    (
        (lf - lr + push + turn).clamp(-1., 1.),
        (rf - rr + push - turn).clamp(-1., 1.),
    )
}

struct Tank {
    p: Vec2,
    hp: u32,
    // Seconds until solid, including the stagger between arrivals.
    forming: f32,
    reload: f32,
    flash: f32,
    boss: bool,
    orbit: f32,
    range: f32,
}
impl Tank {
    fn radius(&self) -> f32 {
        if self.boss { 3.2 } else { 1.55 }
    }
}
// Freeze the gun bearing at impact. Debris mustn't keep tracking the player.
struct Wreck {
    p: Vec2,
    yaw: f32,
    boss: bool,
    charging: bool,
    age: f32,
}
struct Shell {
    p: Vec2,
    v: Vec2,
    hostile: bool,
}
struct Pickup {
    p: Vec2,
    shield: bool,
}
pub(super) struct Arena {
    stage: u32,
    p: Vec2,
    yaw: f32,
    reload: f32,
    shield: bool,
    rapid: f32,
    tanks: Vec<Tank>,
    cover: Vec<Vec2>,
    shots: Vec<Shell>,
    items: Vec<Pickup>,
    debris: Vec<(Vec2, f32)>,
    wrecks: Vec<Wreck>,
}

impl Arena {
    pub(super) fn new(stage: u32) -> Self {
        let n = 3 + ((stage - 1) / 2).min(4);
        let tanks = (0..n)
            .map(|j| {
                let angle = if j == 0 {
                    0.
                } else {
                    let sign = if j % 2 == 1 { -1. } else { 1. };
                    sign * (0.61 + 0.38 * ((j - 1) / 2) as f32)
                };
                // The lead tank closes in. Each pair on the flanks holds
                // farther out so the patrol doesn't collapse into one ring.
                let rank = j.div_ceil(2) as f32;
                Tank {
                    p: heading(angle) * (20. + rank * 12. + (j % 3) as f32 * 2.),
                    hp: 1,
                    forming: PATROL_ENTRY + 0.16 * rank,
                    boss: false,
                    reload: 2.3 + j as f32 * 0.86,
                    flash: 0.,
                    orbit: if j % 2 == 0 { 1. } else { -1. },
                    range: 13. + 5. * rank,
                }
            })
            .collect();
        // Keep the opening sightline between the pickups and the lead tank.
        let offset = if stage.is_multiple_of(2) { 0.24 } else { -0.24 };
        let mut cover: Vec<_> = (0..5)
            .map(|j| {
                let radius = if j == 0 {
                    28.
                } else if (j + stage).is_multiple_of(2) {
                    22.
                } else {
                    16.
                };
                heading(j as f32 * TAU / 5. + offset) * radius
            })
            .collect();
        // Leave wide lanes between the central fight and the outer towers.
        cover.extend((0..8).map(|j| {
            let radius = if j % 2 == 0 { 48. } else { 57. };
            heading(j as f32 * TAU / 8. + offset) * radius
        }));
        Self {
            stage,
            p: Vec2::ZERO,
            yaw: 0.,
            reload: 0.,
            shield: false,
            rapid: 0.,
            tanks,
            cover,
            shots: vec![],
            items: vec![
                Pickup {
                    p: vec2(-3.2, 7.),
                    shield: true,
                },
                Pickup {
                    p: vec2(3.2, 7.),
                    shield: false,
                },
                Pickup {
                    p: vec2(-46., 0.),
                    shield: false,
                },
                Pickup {
                    p: vec2(46., 0.),
                    shield: true,
                },
            ],
            debris: vec![],
            wrecks: vec![],
        }
    }
    pub(super) fn guardian(&self) -> bool {
        // Keep the armor counter at zero during the guardian's explosion.
        self.tanks.first().is_none_or(|t| t.boss)
    }
    pub(super) fn remaining(&self) -> usize {
        self.tanks.iter().map(|t| t.hp as usize).sum()
    }
    pub(super) fn respawn(&mut self) {
        self.shots.clear();
        self.shield = true;
        for enemy in &mut self.tanks {
            enemy.reload = enemy.reload.max(2.);
        }
    }
    pub(super) fn demo(&self) -> Input {
        let Some(enemy) = self
            .tanks
            .iter()
            .min_by(|a, b| a.p.distance(self.p).total_cmp(&b.p.distance(self.p)))
        else {
            return Input::default();
        };
        let d = local(enemy.p - self.p, self.yaw);
        let angle = d.x.atan2(d.y);
        Input {
            left: angle < -0.045,
            right: angle > 0.045,
            fire: enemy.forming == 0. && angle.abs() < 0.12,
            up: enemy.boss && enemy.forming == 0. && d.y > 12. && angle.abs() < 0.045,
            ..Default::default()
        }
    }
    fn summon(&mut self, e: &mut Events) {
        // Prefer a clear shot at the arriving guardian, even near a tower.
        let point = (-16_i32..16)
            .map(|j| (j, self.p + heading(self.yaw + j as f32 * TAU / 32.) * 30.))
            .filter(|(_, p)| {
                p.abs().max_element() < LIMIT - 4. && self.cover.iter().all(|q| p.distance(*q) > 6.)
            })
            .max_by_key(|(j, p)| {
                let ray = *p - self.p;
                let clearance = |q: Vec2| {
                    let t = ((q - self.p).dot(ray) / ray.length_squared()).clamp(0., 1.);
                    q.distance(self.p + ray * t)
                };
                let clear = self.cover.iter().all(|q| clearance(*q) > COVER);
                // Look either side of the last kill for a gap between pickups.
                let visible = self.items.iter().all(|item| clearance(item.p) > 1.5);
                (clear, j.abs() <= 2 && visible, -j.abs())
            })
            .map(|(_, p)| p)
            .unwrap_or(Vec2::ZERO);
        self.tanks.push(Tank {
            p: point,
            hp: 5 + self.stage.min(10),
            forming: GUARDIAN_ENTRY + 0.4,
            boss: true,
            reload: 2.,
            flash: 0.,
            orbit: 1.,
            range: 18.,
        });
        self.shots.clear();
        self.items.push(Pickup {
            p: self.p + (point - self.p).normalize_or_zero() * 4.,
            shield: false,
        });
        e.tones.push((88., 220., 0.8));
    }
    pub(super) fn step(&mut self, i: &Input, e: &mut Events) -> Outcome {
        self.advance_debris();
        self.move_and_fire(i, e)
    }
    pub(super) fn advance_debris(&mut self) {
        self.wrecks.retain_mut(|wreck| {
            wreck.age += STEP;
            wreck.age < SHATTER_TIME
        });
        self.debris.retain_mut(|(_, t)| {
            *t += STEP;
            *t < 0.65
        });
    }
    fn move_and_fire(&mut self, i: &Input, e: &mut Events) -> Outcome {
        let (l, r) = drive(i);
        self.yaw = (self.yaw + (l - r) * 0.95 * STEP).rem_euclid(TAU);
        let dir = heading(self.yaw);
        let mut p =
            (self.p + dir * (l + r) * 4.8 * STEP).clamp(Vec2::splat(-LIMIT), Vec2::splat(LIMIT));
        for &q in &self.cover {
            separate(&mut p, q, COVER + 1.);
        }
        for t in &self.tanks {
            if t.forming == 0. {
                separate(&mut p, t.p, t.radius() + 1.);
            }
        }
        self.p = p.clamp(Vec2::splat(-LIMIT), Vec2::splat(LIMIT));
        let p = self.p;
        self.rapid = (self.rapid - STEP).max(0.);
        self.items.retain(|item| {
            if item.p.distance(p) > 1.75 {
                return true;
            }
            if item.shield {
                self.shield = true;
            } else {
                self.rapid = 9.;
            }
            e.tones.push((420., 1560., 0.23));
            e.points += 75;
            false
        });
        self.reload -= STEP;
        if i.fire && self.reload <= 0. {
            self.reload = if self.rapid > 0. { 0.16 } else { 0.63 };
            self.shots.push(Shell {
                p,
                v: dir * 52.,
                hostile: false,
            });
            e.tones.push((210., 38., 0.17));
        }
        let difficulty = self.stage.min(10) as f32;
        for (idx, t) in self.tanks.iter_mut().enumerate() {
            if t.forming > 0. {
                t.forming = (t.forming - STEP).max(0.);
                continue;
            }
            let delta = p - t.p;
            let d = delta.normalize_or_zero();
            let distance = delta.length();
            let strafe = if t.boss { 3.2 } else { 1.1 };
            let chase = ((distance - t.range) * 0.55).clamp(-2., 2. + difficulty * 0.22);
            let velocity = d * chase + d.perp() * t.orbit * strafe;
            let radius = t.radius();
            let mut q = t.p + velocity * STEP;
            for &rock in &self.cover {
                separate(&mut q, rock, COVER + radius);
            }
            separate(&mut q, p, radius + 1.);
            t.p = q.clamp(Vec2::splat(-LIMIT), Vec2::splat(LIMIT));
            t.flash = (t.flash - STEP).max(0.);
            t.reload -= STEP;
            if t.reload <= 0. {
                let spread = if !t.boss {
                    0
                } else if self.stage.is_multiple_of(2) {
                    2
                } else {
                    1
                };
                for j in -spread..=spread {
                    self.shots.push(Shell {
                        p: t.p,
                        v: Vec2::from_angle(j as f32 * 0.18).rotate(d) * (8. + difficulty * 0.48),
                        hostile: true,
                    });
                }
                t.reload = if t.boss {
                    t.orbit *= -1.;
                    2.3 - difficulty * 0.075
                } else {
                    4.2 - difficulty * 0.15 + idx as f32 * 0.19
                };
                e.tones.push((520., 175., 0.15));
            }
        }
        let mut hit = None;
        self.shots.retain_mut(|s| {
            s.p += s.v * STEP;
            if s.p.abs().max_element() > LIMIT + 3. {
                return false;
            }
            if self.cover.iter().any(|q| q.distance(s.p) < COVER) {
                self.debris.push((s.p, 0.));
                return false;
            }
            if s.hostile {
                if s.p.distance(p) < 1. {
                    if self.shield {
                        self.shield = false;
                        e.tones.push((1250., 350., 0.25));
                    } else {
                        hit = Some(local(s.p - p, self.yaw));
                    }
                    return false;
                }
            } else if let Some(t) = self
                .tanks
                .iter_mut()
                .find(|t| t.forming == 0. && t.hp > 0 && t.p.distance(s.p) < t.radius())
            {
                t.hp -= 1;
                t.flash = 0.14;
                e.points += if t.hp > 0 {
                    50
                } else if t.boss {
                    1500
                } else {
                    250
                };
                e.tones.push((145., 24., 0.32));
                if t.hp == 0 {
                    let aim = p - t.p;
                    self.wrecks.push(Wreck {
                        p: t.p,
                        yaw: aim.x.atan2(aim.y),
                        boss: t.boss,
                        charging: t.reload < 0.65,
                        age: 0.,
                    });
                    if !t.boss {
                        self.items.push(Pickup {
                            p: t.p,
                            shield: t.orbit > 0.,
                        });
                    }
                } else {
                    self.debris.push((s.p, 0.));
                }
                return false;
            }
            true
        });
        let boss = self.guardian();
        self.tanks.retain(|t| t.hp > 0);
        if self.tanks.is_empty() {
            if boss {
                self.shots.clear();
                return Outcome::Clear;
            }
            self.summon(e);
        }
        if let Some(direction) = hit {
            return Outcome::Crash(direction);
        }
        Outcome::Play
    }
}
fn separate(p: &mut Vec2, q: Vec2, r: f32) {
    let delta = *p - q;
    if delta.length_squared() < r * r {
        *p = q + delta.try_normalize().unwrap_or(Vec2::X) * r;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cabinets::{Cabinet, Kind, World};
    use winit::keyboard::{Key, KeyCode::*};

    #[test]
    fn steering_choice_persists_and_only_changes_on_the_menu() {
        let mut game = Cabinet::new(Kind::Siege, 1);
        assert_eq!(game.siege_layout(), "siege");
        game.pointer(vec2(709., 547.));
        assert!(game.interactive() && !game.click());
        assert!(game.choosing_controls());
        let mut game = Cabinet::load(Kind::Siege);
        assert_eq!(game.siege_layout(), "siege-steer");
        game.start();
        let key = Key::Character("c".into());
        game.key(KeyC, &key, true);
        assert_eq!(game.siege_layout(), "siege-steer");
        for (code, expected) in [
            (ArrowUp, (1., 1.)),
            (ArrowDown, (-1., -1.)),
            (ArrowLeft, (-1., 1.)),
            (ArrowRight, (1., -1.)),
        ] {
            game.key(code, &key, true);
            assert_eq!(drive(&game.input), expected);
            game.key(code, &key, false);
            assert_eq!(drive(&game.input), (0., 0.));
        }
        game.key(ArrowUp, &key, true);
        game.key(ArrowLeft, &key, true);
        assert_eq!(drive(&game.input), (0., 1.));
        game.pause();
        assert_eq!(drive(&game.input), (0., 0.));
        game.restart();
        assert_eq!(game.siege_layout(), "siege-steer");
        game.key(KeyC, &key, true);
        assert_eq!(Cabinet::load(Kind::Siege).siege_layout(), "siege");
    }

    #[test]
    fn twin_tracks_drive_reverse_arc_and_pivot() {
        for (tracks, speed, spin) in [
            ([true, false, true, false], 9.6, 0.),
            ([false, true, false, true], -9.6, 0.),
            ([true, false, false, false], 4.8, 0.95),
            ([true, false, false, true], 0., 1.9),
            ([false, true, true, false], 0., -1.9),
        ] {
            let mut a = Arena::new(1);
            a.step(
                &Input {
                    tracks,
                    ..Default::default()
                },
                &mut Events::default(),
            );
            assert!((a.p - heading(a.yaw) * speed * STEP).length() < 0.0001);
            assert!(heading(a.yaw).distance(heading(spin * STEP)) < 0.0001);
        }
    }
    #[test]
    fn keyboard_and_pause_release_both_tracks() {
        let mut game = Cabinet::new(Kind::Siege, 1);
        game.start();
        for key in [KeyW, KeyK] {
            game.key(key, &Key::Character("w".into()), true);
        }
        assert_eq!(drive(&game.input), (1., -1.));
        game.pause();
        assert_eq!(drive(&game.input), (0., 0.));
    }
    #[test]
    fn shield_absorbs_one_shell_and_rapid_fire_expires() {
        let mut a = Arena::new(1);
        let mut e = Events::default();
        a.p = a.items[0].p;
        a.step(&Input::default(), &mut e);
        assert!(a.shield);
        let incoming = Shell {
            p: a.p + Vec2::Y,
            v: -Vec2::Y * 10.,
            hostile: true,
        };
        a.shots.push(incoming);
        assert!(matches!(a.step(&Input::default(), &mut e), Outcome::Play));
        assert!(!a.shield);
        a.p = a.items[0].p;
        let fire = Input {
            fire: true,
            ..Default::default()
        };
        a.step(&fire, &mut e);
        assert!(a.reload < 0.2 && a.items.len() == 2);
        for t in &mut a.tanks {
            t.reload = 20.;
        }
        for _ in 0..1081 {
            a.step(&Input::default(), &mut e);
        }
        a.step(&fire, &mut e);
        assert!(a.reload > 0.6);
    }
    #[test]
    fn demo_fights_through_patrol_and_guardian() {
        let mut c = Cabinet::new(Kind::Siege, 1);
        c.start();
        for tick in 0..1800 {
            c.demo_step(tick);
            if c.stage > 1 {
                return;
            }
        }
        panic!("stage stalled at {} points", c.events.points);
    }
    #[test]
    fn cover_stops_both_kinds_of_shell() {
        let mut a = Arena::new(1);
        for hostile in [true, false] {
            a.shots.push(Shell {
                p: a.cover[0],
                v: Vec2::X,
                hostile,
            });
        }
        a.step(&Input::default(), &mut Events::default());
        assert!(a.shots.is_empty());
    }

    #[test]
    fn drive_past_the_old_boundary_to_collect_the_flank_shield() {
        let mut a = Arena::new(1);
        a.yaw = TAU / 4.;
        let forward = Input {
            up: true,
            ..Default::default()
        };
        let mut events = Events::default();
        for _ in 0..960 {
            a.step(&forward, &mut events);
        }
        assert!(a.shield && a.p.x == LIMIT);
        assert_eq!(events.points, 75);
    }

    #[test]
    fn outer_lanes_have_room_for_patrols_supplies_and_a_guardian() {
        for stage in 1..=10 {
            let mut a = Arena::new(stage);
            for tank in &a.tanks {
                assert!(tank.p.abs().max_element() + tank.radius() < LIMIT);
                assert!(
                    a.cover
                        .iter()
                        .all(|p| p.distance(tank.p) > COVER + tank.radius())
                );
            }
            for item in &a.items {
                assert!(a.cover.iter().all(|p| p.distance(item.p) > COVER + 1.));
            }
            a.tanks.clear();
            a.p = Vec2::splat(LIMIT);
            a.yaw = TAU / 8.;
            a.summon(&mut Events::default());
            let boss = &a.tanks[0];
            assert!(boss.p.abs().max_element() + boss.radius() < LIMIT);
            assert!(
                a.cover
                    .iter()
                    .all(|p| p.distance(boss.p) > COVER + boss.radius())
            );
            assert!((boss.p.distance(a.p) - 30.).abs() < 0.001);
        }
    }

    #[test]
    fn incoming_tanks_are_stationary_and_shells_pass_through_until_assembled() {
        let mut a = Arena::new(1);
        let mut e = Events::default();
        let p = a.tanks[0].p;
        a.shots.push(Shell {
            p,
            v: Vec2::Y * 52.,
            hostile: false,
        });
        for _ in 0..60 {
            a.step(&Input::default(), &mut e);
        }
        assert_eq!(a.tanks[0].p, p);
        assert_eq!(e.points, 0);
        assert!(a.wrecks.is_empty() && a.shots.len() == 1);
        for _ in 0..24 {
            a.step(&Input::default(), &mut e);
        }
        assert_eq!(a.tanks[0].forming, 0.);
        assert_ne!(a.tanks[0].p, p);
    }

    #[test]
    fn pause_freezes_both_the_last_wreck_and_the_incoming_guardian() {
        let mut game = Cabinet::new(Kind::Siege, 1);
        game.start();
        game.tick(0.8, None);
        let World::Siege(a) = &mut game.world else {
            unreachable!()
        };
        a.tanks.truncate(1);
        a.shots.push(Shell {
            p: a.tanks[0].p,
            v: Vec2::Y,
            hostile: false,
        });
        game.tick(0.6, None);
        let progress = |game: &Cabinet| {
            let World::Siege(a) = &game.world else {
                unreachable!()
            };
            assert!(a.guardian() && a.tanks[0].forming < GUARDIAN_ENTRY);
            (a.wrecks[0].age, a.tanks[0].forming)
        };
        let before = progress(&game);
        game.pause();
        game.tick(1., None);
        assert_eq!(progress(&game), before);
        game.start();
        game.tick(0.1, None);
        let after = progress(&game);
        assert!(after.0 > before.0 && after.1 < before.1);
    }

    #[test]
    fn last_patrol_kill_summons_guardian_and_only_its_defeat_advances_stage() {
        let mut game = Cabinet::new(Kind::Siege, 1);
        game.start();
        for boss in [false, true] {
            game.tick(if boss { 1.45 } else { 0.85 }, None);
            let World::Siege(a) = &mut game.world else {
                unreachable!()
            };
            assert_eq!(a.guardian(), boss);
            assert!(a.wrecks.is_empty());
            for tank in &a.tanks {
                for _ in 0..tank.hp {
                    a.shots.push(Shell {
                        p: tank.p,
                        v: Vec2::Y,
                        hostile: false,
                    });
                }
            }
            game.step();
            let World::Siege(a) = &game.world else {
                unreachable!()
            };
            if !boss {
                assert_eq!(game.clear, 0.);
                assert_eq!(a.wrecks.len(), 3);
                assert!(a.guardian() && a.remaining() == 6);
                assert!(a.tanks[0].forming > 0.);
            } else {
                assert_eq!(a.wrecks.len(), 1);
                assert!(a.wrecks[0].boss && a.tanks.is_empty());
            }
        }
        assert!(game.clear > 0.);
        game.tick(0.5, None);
        let World::Siege(a) = &game.world else {
            unreachable!()
        };
        assert!(a.wrecks[0].age > 0.45);
        game.tick(0.7, None);
        assert_eq!(game.stage, 2);
        assert_eq!(game.lives, 3);
        assert!(game.events.points >= 3750);
    }
}
