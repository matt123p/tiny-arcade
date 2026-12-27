//! The playfield and score panel share a single reading per frame.
use super::*;
use crate::model::{color, streak};
use chrono::{Local, Timelike};
use std::f32::consts::TAU;

pub(super) const DIAL: Vec2 = vec2(200., 346.);
pub(super) const BADGE: Vec2 = vec2(184., 415.);

fn hands(g: &Game, now: chrono::NaiveTime) -> [Vec2; 3] {
    let spinning = g.phase == Phase::Live
        && (g.magic > 0.
            || g.bonus > 0.
            || g.jackpot > 0.
            || g.switches.hurry > 0.
            || g.switches.collected > 0.);
    let turns = if spinning {
        // Use simulation time so a pause stops the gears. Vary the speed
        // and briefly reverse the second hand as the gears fight each other.
        let t = g.time;
        let kick = (t * 13.).sin();
        [
            -0.83 * t + 0.05 * kick,
            1.67 * t - 0.09 * kick,
            -2.4 * t + 0.24 * kick,
        ]
    } else {
        let seconds = now.num_seconds_from_midnight() as f32;
        [seconds / 43200., seconds / 3600., now.second() as f32 / 60.]
    };
    turns.map(|turn| Vec2::from_angle(TAU * (turn - 0.25)))
}

pub(super) fn draw(s: &mut Scene, g: &Game, origin: Vec2) {
    let [hour, minute, second] = hands(g, Local::now().time());
    for (p, scale) in [(origin + DIAL, 1.), (BADGE, 0.55)] {
        for (dir, length, width, rgb, z) in [
            (hour, 56., 8., 0xffb84e, -4.),
            (minute, 79., 5., 0xffedbc, -3.),
        ] {
            let tip = p + dir * length * scale;
            let shoulder = p.lerp(tip, 0.67);
            let edge = dir.perp() * width * scale;
            for sign in [-1., 1.] {
                s.triangle(
                    [p, shoulder + edge * sign, tip].map(|v| v.extend(z)),
                    color(rgb, 1.),
                );
            }
        }
        streak(
            s,
            p - second * 13. * scale,
            p + second * 86. * scale,
            2.5 * scale,
            -2.,
            color(0xff6756, 1.),
        );
    }
    super::field::cap(s, BADGE, 6., 0., 0xffb84e);
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveTime;

    #[test]
    fn dial_uses_local_twelve_hour_time() {
        let g = Game::new(9);
        for hour in [0, 12] {
            let noon = NaiveTime::from_hms_opt(hour, 0, 0).unwrap();
            assert!(
                hands(&g, noon)
                    .iter()
                    .all(|d| d.distance(-Vec2::Y) < 0.0001)
            );
        }
        let [h, m, s] = hands(&g, NaiveTime::from_hms_opt(15, 30, 15).unwrap());
        assert!(h.distance(Vec2::from_angle(TAU / 24.)) < 0.003);
        assert!(m.distance(Vec2::Y) < 0.03);
        assert!(s.distance(Vec2::X) < 0.0001);
    }

    #[test]
    fn overlapping_boosts_spin_until_the_last_expires() {
        let mut g = Game::new(9);
        g.phase = Phase::Live;
        let now = NaiveTime::MIN;
        let normal = hands(&g, now);
        g.magic = 1.;
        g.time = 0.2;
        let spin = hands(&g, now);
        assert_ne!(spin, normal);
        assert_eq!(spin, hands(&g, NaiveTime::from_hms_opt(1, 2, 3).unwrap()));
        g.bonus = 5.;
        g.magic = 0.;
        assert_eq!(spin, hands(&g, now));
        g.time += 0.1;
        assert_ne!(hands(&g, now), spin);
        g.bonus = 0.;
        assert_eq!(hands(&g, now), normal);
        g.switches.hurry = 8.;
        assert_ne!(hands(&g, now), normal);
        g.phase = Phase::Ready;
        assert_eq!(hands(&g, now), normal);
    }
}
