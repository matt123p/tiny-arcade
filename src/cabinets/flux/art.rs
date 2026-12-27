use super::*;
use crate::{
    cabinets::art::{disk, facet, trace},
    canvas::{Canvas, rounded},
    impact::Impact,
    model::{color, ring, streak},
    render::Scene,
};
use std::f32::consts::TAU;
const CYAN: u32 = 0x65ffed;
const GOLD: u32 = 0xffde62;
const ROSE: u32 = 0xff3e89;
const ORANGE: u32 = 0xff7937;
const PALE: u32 = 0xfff6de;
const THEMES: [(u32, u32, u32); 4] = [
    (0x10495e, 0x16677a, CYAN),
    (0x342872, 0x54469a, 0xc9a4ff),
    (0x164d47, 0x287461, 0x9afe9c),
    (0x163d79, 0x285998, 0x72cbff),
];
fn palette(stage: u32) -> (u32, u32, u32) {
    THEMES[(stage as usize - 1) % THEMES.len()]
}
pub(in crate::cabinets) fn backdrop(c: &mut Canvas, stage: u32) {
    let (_, _, edge) = palette(stage);
    c.poly(
        &[(0., 0.), (1200., 0.), (1200., 800.), (0., 800.)],
        0x091328,
    );
    let arena = rounded(48., 109., 1104., 610., 18.);
    c.gradient(
        &arena,
        109.,
        719.,
        &[(0., 0x100f2d), (0.56, 0x18163c), (1., 0x101028)],
    );
    c.stroke(&arena, 1.4, edge, 85);
    for x in 0..=W {
        let p = screen(ivec2(x, 0));
        c.line(
            &[(p.x, p.y), (p.x, p.y + H as f32 * PITCH)],
            1.,
            0x666495,
            if x % 4 == 0 { 67 } else { 22 },
        );
    }
    for y in 0..=H {
        let p = screen(ivec2(0, y));
        c.line(
            &[(p.x, p.y), (p.x + W as f32 * PITCH, p.y)],
            1.,
            0x666495,
            if y % 4 == 0 { 67 } else { 22 },
        );
    }
    for i in 0..150 {
        c.dot(
            77. + (i * 389 % 1046) as f32,
            132. + (i * i * 73 % 563) as f32,
            if i % 6 == 0 { 1.65 } else { 0.95 },
            0xc8c6ff,
            110,
        );
    }
    for side in [23., 1177.] {
        for j in 0..18 {
            let y = 151. + j as f32 * 31.;
            c.line(&[(side - 4., y + 4.), (side + 4., y - 4.)], 3., edge, 75);
        }
    }
    c.fill(&rounded(72., 731., 1056., 6., 3.), 0x2b3c58, 255);
    c.line(&[(864., 726.), (864., 742.)], 3., GOLD, 255);
}
fn rect(s: &mut Scene, a: Vec2, b: Vec2, z: f32, col: u32) {
    facet(s, [a, vec2(b.x, a.y), b], z, col);
    facet(s, [a, b, vec2(a.x, b.y)], z, col);
}
fn core(s: &mut Scene, p: Vec2, t: f32, r: f32) {
    // Two counter-rotating lobes surround the plasma eye.
    for n in 0..12 {
        let a = t * 2.8 + n as f32 * TAU / 12.;
        let d = Vec2::from_angle(a);
        let length = r * (0.82 + 0.17 * (t * 5. + a * 3.).cos());
        facet(
            s,
            [p + d * length, p + d.perp() * r * 0.63, p - d * r * 0.2],
            66.,
            if n % 2 == 0 { 0xed276d } else { 0x96236e },
        );
    }
    disk(s, p, r * 0.61, 68., 0x450e55);
    for sign in [-1., 1.] {
        let mut prev = p;
        for n in 0..=16 {
            let u = n as f32 / 16.;
            let a = sign * (t * 2. + u * 4.5);
            let q = p + Vec2::from_angle(a) * r * (0.15 + u * 0.79);
            s.beam(prev, q, 2.3, 69., if sign > 0. { 0xff8ec9 } else { ROSE });
            prev = q;
        }
    }
    disk(s, p, r * 0.28, 71., PALE);
    s.light(p, r * 1.8, 72., ROSE, 0.33);
}
fn spark(s: &mut Scene, p: Vec2, t: f32) {
    for i in 0..8 {
        let d = Vec2::from_angle(t * 4. + i as f32 * TAU / 8.);
        facet(
            s,
            [p + d * 15., p + d.perp() * 6., p - d.perp() * 6.],
            82.,
            ORANGE,
        );
    }
    disk(s, p, 7., 83., 0xffc351);
    disk(s, p, 4., 84., PALE);
    s.light(p, 29., 85., ORANGE, 0.87);
}
fn rider(s: &mut Scene, p: Vec2, t: f32) {
    for (r, z, c) in [
        (15., 90., 0x102034),
        (12., 91., GOLD),
        (7., 92., 0x664219),
        (4., 93., PALE),
    ] {
        let x = Vec2::X * r;
        let y = Vec2::Y * r;
        facet(s, [p - x, p - y, p + x], z, c);
        facet(s, [p - x, p + y, p + x], z, c);
    }
    s.light(p, 23. + 4. * (5. * t).sin(), 94., GOLD, 0.45);
}
impl Field {
    pub(in crate::cabinets) fn draw(&self, s: &mut Scene, t: f32, hit: Option<Impact<Vec2>>) {
        let (dark, bright, edge) = palette(self.level);
        for (i, &filled) in self.claimed.iter().enumerate() {
            if filled {
                let tile = cell(i);
                let p = screen(tile);
                let col = if (tile.x + tile.y).rem_euclid(8) < 3 {
                    bright
                } else {
                    dark
                };
                rect(s, p, p + Vec2::splat(PITCH), 10., col);
            }
        }
        if self.flash > 0. {
            for &i in &self.latest {
                let a = screen(cell(i));
                let size = PITCH * self.flash;
                let mid = a + Vec2::splat(PITCH * 0.5);
                rect(
                    s,
                    mid - Vec2::splat(size),
                    mid + Vec2::splat(size),
                    12.,
                    edge,
                );
            }
        }
        for &(a, b) in &self.rail {
            s.beam(screen(a), screen(b), 2.6, 20., edge);
        }
        let width = self.count as f32 / AREA as f32 * 1056.;
        if width > 0. {
            s.beam(vec2(72., 734.), vec2(72. + width, 734.), 4., 24., edge);
        }
        for &p in &self.stars {
            let m = screen(p) + Vec2::splat(PITCH / 2.);
            let r = 7. + 1.5 * (4. * t + p.x as f32).sin();
            for d in DIRECTIONS {
                let v = d.as_vec2();
                facet(
                    s,
                    [m + v * r, m + v.perp() * 3., m - v.perp() * 3.],
                    30.,
                    0xffdc69,
                );
            }
            s.light(m, 18., 31., GOLD, 0.56);
        }
        for pair in self.trail.windows(2) {
            let a = screen(pair[0]);
            let b = screen(pair[1]);
            s.beam(a, b, 4., 40., if self.charged { GOLD } else { 0x65caff });
            streak(s, a, b, 1.5, 41., color(PALE, 1.));
        }
        if let Some(&start) = self.trail.first() {
            disk(s, screen(start), 5., 42., GOLD);
            if self.fuse > 0. {
                let idx = (self.fuse as usize).min(self.trail.len() - 1);
                spark(s, screen(self.trail[idx]), t);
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
        let p = ORIGIN + self.core * PITCH;
        for (i, &pos) in self.wake.iter().enumerate().step_by(6).rev() {
            let u = 1. - i as f32 / 66.;
            ring(
                s,
                ORIGIN + pos * PITCH,
                Vec2::splat(u * RADIUS * PITCH),
                53.,
                color(ROSE, u * 0.63),
            );
        }
        core(s, p, t, RADIUS * PITCH);
        for enemy in &self.sparks {
            spark(s, screen(enemy.pos), t);
        }
        let q = screen(self.player);
        if hit.is_none() {
            rider(s, q, t);
            if self.grace > 0. {
                ring(s, q, Vec2::splat(19.), 95., color(PALE, 0.75));
            }
        } else if let Some(i) = hit {
            ring(
                s,
                q,
                Vec2::splat(14. + i.progress * 18.),
                95.,
                color(GOLD, 1. - i.progress),
            );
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
    let end = p + vec2(37., 15. + 16. * (t * 2.).sin());
    trace(
        s,
        &[p + vec2(-20., 40.), p + vec2(37., 40.), end],
        3.5,
        32.,
        GOLD,
    );
    core(s, p + vec2(33. + 12. * t.sin(), -22.), t, 26.);
    rider(s, end, t);
}
