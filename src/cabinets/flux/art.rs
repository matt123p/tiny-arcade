use super::*;
use crate::{
    cabinets::art::{disk, facet, trace},
    impact::Impact,
    model::{color, ring, streak},
    render::Scene,
};
use std::f32::consts::TAU;

pub(super) const CYAN: u32 = 0x65ffed;
pub(super) const GOLD: u32 = 0xffdb51;
pub(super) const FAST: u32 = 0x65caff;
pub(super) const PALE: u32 = 0xfff6de;
const ROSE: u32 = 0xff287b;
const ORANGE: u32 = 0xff6022;
const THEMES: [(u32, u32, u32); 4] = [
    (0x104663, 0x196c87, CYAN),
    (0x342872, 0x54469a, 0xc9a4ff),
    (0x164d47, 0x287461, 0x9afe9c),
    (0x163d79, 0x285998, 0x72cbff),
];
pub(super) fn palette(stage: u32) -> (u32, u32, u32) {
    THEMES[(stage as usize - 1) % THEMES.len()]
}
fn rect(s: &mut Scene, a: Vec2, b: Vec2, z: f32, col: u32) {
    facet(s, [a, vec2(b.x, a.y), b], z, col);
    facet(s, [a, b, vec2(a.x, b.y)], z, col);
}

// Three tilting plasma loops spin through a shared nucleus. The outer
// corona marks the collision circle even when a loop turns edge-on.
fn core(s: &mut Scene, p: Vec2, t: f32, r: f32) {
    disk(s, p, r, 54., 0x350f42);
    s.light(p, r * 1.65, 55., ROSE, 0.56);
    ring(s, p, Vec2::splat(r), 56., color(0xff69bd, 0.95));
    for i in 0..3 {
        let a = i as f32 * TAU / 3.;
        let axis = Vec2::from_angle(a + t * 1.7);
        let tilt = 0.4 + 0.29 * (t * 3.3 + a).sin();
        let col = [0xff3289, 0xff63d1, 0xab77ff][i];
        let mut prev = p + axis * r;
        for j in 1..=36 {
            let u = j as f32 * TAU / 36.;
            let q = p + axis.rotate(vec2(u.cos(), tilt * u.sin())) * r;
            let z = if u.sin() > 0. { 67. } else { 58. };
            let w = 1.8 + 1.1 * (u * 2. - t * 4. + a).sin();
            streak(s, prev, q, w + 1., z, color(col, 0.92));
            if j % 18 < 6 {
                streak(s, prev, q, 1.2, z + 1., color(PALE, 0.92));
            }
            prev = q;
        }
        let mut last = p + axis * r;
        for j in 1..=8 {
            let q = p + Vec2::from_angle(a + t * 1.7 - j as f32 * 0.13) * r;
            s.beam(last, q, 3.5 - j as f32 * 0.28, 65., col);
            last = q;
        }
        disk(s, p + axis * r, 3.6, 66., PALE);
    }
    let radius = r * (0.29 + 0.04 * (6. * t).sin());
    disk(s, p, radius * 1.3, 61., 0x9c1256);
    disk(s, p, radius, 62., ROSE);
    disk(s, p, radius * 0.68, 63., 0xffa3ce);
    disk(s, p, radius * 0.4, 64., PALE);
    s.light(p, r * 0.8, 69., ROSE, 0.6);
}

// Tangled arcs around a hot centre, with a short spray thrown back along
// the actual edge. Each spark has an independent flicker phase.
fn spark(s: &mut Scene, p: Vec2, dir: Vec2, t: f32) {
    let tick = (t * 19.).floor();
    s.light(p, 32., 80., ORANGE, 0.9);
    for i in 0..7 {
        let phase = i as f32 * 2.4;
        let life = (t * 3. + phase).fract();
        let d = Vec2::from_angle(phase + 0.29 * (tick + phase).sin());
        let side = d.perp() * 3.7;
        let a = p + d * 6.;
        let b = p + d * (12. + 3. * (phase + tick).cos()) + side;
        let c = p + d * (17. + 3. * (phase * 2. + tick).sin()) - side * 0.35;
        streak(s, a, b, 2.8, 82., color(ORANGE, 1.));
        streak(s, b, c, 1.8, 83., color(0xffcc41, 1.));
        let ember = p + (-dir * 24. + d * 16.) * life;
        streak(
            s,
            ember,
            ember - dir * (6. - life * 4.),
            2.,
            84.,
            color(GOLD, 1. - life),
        );
    }
    disk(s, p, 9., 85., 0xe03518);
    disk(s, p, 6.8, 86., 0xff9a11);
    s.beam(p - Vec2::X * 10., p + Vec2::X * 10., 2.2, 87., GOLD);
    s.beam(p - Vec2::Y * 10., p + Vec2::Y * 10., 2.2, 87., GOLD);
    disk(s, p, 4.4, 88., PALE);
}

fn rider(s: &mut Scene, p: Vec2, t: f32) {
    for (r, z, c) in [
        (14., 90., 0x110a28),
        (11.5, 91., GOLD),
        (7., 92., 0x754126),
        (4., 93., PALE),
    ] {
        let x = Vec2::X * r;
        let y = Vec2::Y * r;
        facet(s, [p - x, p - y, p + x], z, c);
        facet(s, [p - x, p + y, p + x], z, c);
    }
    s.light(p, 24. + 4. * (5. * t).sin(), 94., GOLD, 0.45);
}

fn star(s: &mut Scene, p: Vec2, t: f32) {
    let r = 10.5 + 1.4 * (t * 4.).sin();
    for i in 0..10 {
        let tip = |n: usize| {
            p + Vec2::from_angle(n as f32 * TAU / 10. - TAU / 4.)
                * r
                * if n.is_multiple_of(2) { 1. } else { 0.46 }
        };
        facet(
            s,
            [p, tip(i), tip(i + 1)],
            31.,
            if i % 2 == 0 { GOLD } else { 0xff922e },
        );
    }
    disk(s, p, 2.8, 32., PALE);
    s.light(p, 18., 33., GOLD, 0.43);
}

impl Field {
    pub(in crate::cabinets) fn draw_controls(&self, s: &mut Scene, pressed: bool, hover: bool) {
        let (_, _, edge) = palette(self.level);
        for i in 0..(self.count * 49 * 100 / (AREA * GOAL)).min(49) {
            let (a, b) = backdrop::tick(i);
            s.beam(a, b, 4., 25., edge);
        }
        if pressed || hover {
            let p = backdrop::BUTTON;
            let ink = if pressed { CYAN } else { PALE };
            for side in [-1., 1.] {
                let q = p + vec2(0., side * 31.);
                s.beam(q - Vec2::X * 76., q + Vec2::X * 76., 3., 25., ink);
            }
        }
        if !self.trail.is_empty() {
            let (y, col) = if self.charged {
                (346., GOLD)
            } else {
                (384., FAST)
            };
            s.beam(vec2(987., y), vec2(1009., y), 6., 25., col);
            s.light(vec2(998., y), 21., 26., col, 0.6);
        }
    }
    pub(in crate::cabinets) fn draw(&self, s: &mut Scene, t: f32, hit: Option<Impact<Vec2>>) {
        let (dark, bright, edge) = palette(self.level);
        s.stereo_plane(8.);
        for (i, &filled) in self.claimed.iter().enumerate() {
            if filled {
                let tile = cell(i);
                let p = screen(tile);
                // Sloped facets catch a travelling glint when the cut closes.
                let light = ((tile.x + tile.y) % 16) as f32 / 16.;
                let q = p + Vec2::splat(PITCH);
                rect(s, p, q, 10., dark);
                s.triangle(
                    [p, vec2(q.x, p.y), q].map(|u| u.extend(11.)),
                    color(bright, 0.35 + 0.6 * light),
                );
                s.triangle(
                    [p, q, vec2(p.x, q.y)].map(|u| u.extend(11.)),
                    color(bright, 0.12 + 0.55 * light),
                );
            }
        }
        if self.flash > 0. {
            for &i in &self.latest {
                let mid = screen(cell(i)) + Vec2::splat(PITCH / 2.);
                let size = PITCH * self.flash;
                rect(
                    s,
                    mid - Vec2::splat(size),
                    mid + Vec2::splat(size),
                    12.,
                    edge,
                );
            }
        }
        s.stereo_plane(18.);
        for &(a, b) in &self.rail {
            s.beam(screen(a), screen(b), 2.6, 20., edge);
        }
        for &p in &self.stars {
            star(s, screen(p) + Vec2::splat(PITCH * 0.5), t + p.x as f32);
        }
        s.stereo_plane(27.);
        let q = screen(self.previous).lerp(screen(self.player), self.move_clock.min(1.));
        let ink = if self.charged { GOLD } else { FAST };
        for (i, pair) in self.trail.windows(2).enumerate() {
            let a = screen(pair[0]);
            let b = if i + 2 == self.trail.len() {
                q
            } else {
                screen(pair[1])
            };
            s.beam(a, b, 4., 40., ink);
            streak(s, a, b, 1.5, 41., color(PALE, 1.));
        }
        if let Some(&start) = self.trail.first() {
            disk(s, screen(start), 5., 42., ink);
            if self.fuse > 0. {
                let i = (self.fuse as usize).min(self.trail.len() - 2);
                let a = screen(self.trail[i]);
                let b = screen(self.trail[i + 1]);
                spark(s, a.lerp(b, self.fuse.fract()), (b - a).normalize(), t);
            } else if self.idle > 0.15 {
                ring(
                    s,
                    screen(start),
                    Vec2::splat(18. - self.idle * 10.),
                    44.,
                    color(ORANGE, 1.),
                );
            }
        }
        s.stereo_plane(32.);
        let p = ORIGIN + self.core * PITCH;
        for (i, &pos) in self.wake.iter().enumerate().step_by(4).rev() {
            let u = 1. - i as f32 / 36.;
            let a = ORIGIN + pos * PITCH;
            streak(s, a, p, 3. + 9. * u, 48., color(ROSE, 0.1 * u));
            ring(
                s,
                a,
                Vec2::splat(u * RADIUS * PITCH * 0.88),
                50.,
                color(ROSE, u * 0.45),
            );
        }
        core(s, p, t, RADIUS * PITCH);
        for (i, enemy) in self.sparks.iter().enumerate() {
            let center = ORIGIN + enemy.center(self.spark_clock) * PITCH;
            let mut last = center;
            for (j, &v) in enemy.tail.iter().enumerate() {
                let u = 1. - j as f32 * 0.23;
                let end = screen(v);
                let side = (end - last).normalize_or_zero().perp();
                let bend = side * (5. + 3. * (t * 34. + i as f32).sin());
                let kink = last.lerp(end, 0.5) + if j % 2 == 0 { bend } else { -bend };
                streak(s, last, end, 6. * u, 78., color(ORANGE, u));
                streak(s, last, kink, 3. * u, 79., color(GOLD, u));
                streak(s, kink, end, 3. * u, 79., color(ORANGE, u));
                last = end;
            }
            spark(s, center, enemy.dir.as_vec2(), t + i as f32 * 0.77);
        }
        s.stereo_plane(38.);
        if let Some(i) = hit {
            ring(
                s,
                q,
                Vec2::splat(14. + i.progress * 18.),
                95.,
                color(GOLD, 1. - i.progress),
            );
        } else {
            rider(s, q, t);
            if self.grace > 0. {
                ring(s, q, Vec2::splat(18.), 95., color(PALE, 0.75));
            }
        }
    }
}
pub(in crate::cabinets) fn attract(s: &mut Scene, x: f32, t: f32) {
    let p = vec2(x, 380.);
    rect(s, p - vec2(76., 66.), p + vec2(-20., 66.), 5., 0x196581);
    let path = [
        (-76., -66.),
        (76., -66.),
        (76., 66.),
        (-76., 66.),
        (-76., -66.),
        (-20., -66.),
        (-20., 66.),
    ]
    .map(|(a, b)| p + vec2(a, b));
    trace(s, &path, 2.7, 20., CYAN);
    let end = p + vec2(37., 22. + 11. * (t * 2.).sin());
    trace(
        s,
        &[p + vec2(-20., 40.), p + vec2(37., 40.), end],
        3.5,
        32.,
        GOLD,
    );
    core(s, p + vec2(26. + 10. * t.sin(), -23.), t, 32.);
    spark(s, p + vec2(45. * (t * 2.).sin(), -66.), Vec2::X, t);
    rider(s, end, t);
}
