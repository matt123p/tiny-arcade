//! Vector Siege. Positions are metres in the ground plane, north is +Y.
mod wire;
use super::{Events, Input, Outcome, STEP};
use glam::{Vec2, vec2};
use std::f32::consts::TAU;
pub(super) use wire::{SKY, attract};

const LIMIT: f32 = 42.;
const COVER: f32 = 2.3;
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
    reload: f32,
    flash: f32,
    boss: bool,
    orbit: f32,
}
impl Tank {
    fn radius(&self) -> f32 {
        if self.boss { 3.2 } else { 1.55 }
    }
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
                Tank {
                    p: heading(angle)
                        * (if j == 0 {
                            17.
                        } else {
                            27. + (j % 3) as f32 * 3.
                        }),
                    hp: 1,
                    boss: false,
                    reload: 2.3 + j as f32 * 0.86,
                    flash: 0.,
                    orbit: if j % 2 == 0 { 1. } else { -1. },
                }
            })
            .collect();
        // Keep the opening sightline between the pickups and the lead tank.
        let offset = if stage.is_multiple_of(2) { 0.24 } else { -0.24 };
        let cover = (0..5)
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
            ],
            debris: vec![],
        }
    }
    pub(super) fn guardian(&self) -> bool {
        self.tanks.first().is_some_and(|t| t.boss)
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
            fire: angle.abs() < 0.12,
            up: enemy.boss && d.y > 12. && angle.abs() < 0.045,
            ..Default::default()
        }
    }
    fn summon(&mut self, e: &mut Events) {
        // Spawn in open ground, preferentially in front of the gun.
        let point = (0..32)
            .map(|j| self.p + heading(self.yaw + j as f32 * TAU / 32.) * 25.)
            .filter(|p| {
                p.abs().max_element() < LIMIT - 4. && self.cover.iter().all(|q| p.distance(*q) > 6.)
            })
            .max_by(|a, b| {
                local(*a - self.p, self.yaw)
                    .y
                    .total_cmp(&local(*b - self.p, self.yaw).y)
            })
            .unwrap_or(Vec2::ZERO);
        self.tanks.push(Tank {
            p: point,
            hp: 5 + self.stage.min(10),
            boss: true,
            reload: 2.,
            flash: 0.,
            orbit: 1.,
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
            separate(&mut p, t.p, t.radius() + 1.);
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
            let delta = p - t.p;
            let d = delta.normalize_or_zero();
            let distance = delta.length();
            let strafe = if t.boss { 3.2 } else { 1.1 };
            let chase = ((distance - 13.) * 0.55).clamp(-2., 2. + difficulty * 0.22);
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
                .find(|t| t.hp > 0 && t.p.distance(s.p) < t.radius())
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
                self.debris.push((s.p, 0.));
                if t.hp == 0 && !t.boss {
                    self.items.push(Pickup {
                        p: t.p,
                        shield: t.orbit > 0.,
                    });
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
        assert!(a.reload < 0.2 && a.items.is_empty());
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
    fn last_patrol_kill_summons_guardian_and_only_its_defeat_advances_stage() {
        let mut game = Cabinet::new(Kind::Siege, 1);
        game.start();
        for _ in 0..2 {
            let World::Siege(a) = &mut game.world else {
                unreachable!()
            };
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
            if game.clear == 0. {
                assert!(a.guardian() && a.remaining() == 6);
            }
        }
        assert!(game.clear > 0.);
        game.tick(1.2, None);
        assert_eq!(game.stage, 2);
        assert_eq!(game.lives, 3);
        assert!(game.events.points >= 3750);
    }
}
