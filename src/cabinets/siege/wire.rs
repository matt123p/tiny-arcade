//! The same 3D edges feed the desktop projection and both tracked eyes.
use super::{Arena, COVER, GUARDIAN_ENTRY, LIMIT, PATROL_ENTRY, SHATTER_TIME, heading, local};
use crate::{impact::Impact, render::Scene};
use glam::{Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;
pub(in crate::cabinets) const SKY: u32 = 0x020b12;
const MINT: u32 = 0x58ff9f;
const TEAL: u32 = 0x1da883;
const GRID: u32 = 0x085044;
const GOLD: u32 = 0xffcf53;
const ICE: u32 = 0x4ceaff;
const RED: u32 = 0xff5665;
const CENTER: Vec2 = vec2(600., 416.);
const FOCAL: f32 = 610.;
const HEIGHT: f32 = 1.45;

// Desktop depth cue. Keep nearby shapes bright and leave a faint silhouette
// at the horizon. The reticle and radar are drawn separately at full brightness.
fn distance_color(rgb: u32, metres: f32) -> u32 {
    let range = (metres - 10.).max(0.) / 21.;
    mix(SKY, rgb, 0.16 + 0.84 / (1. + range * range))
}

fn mix(from: u32, to: u32, t: f32) -> u32 {
    let channel = |shift: u32| {
        let base = ((from >> shift) & 255) as f32;
        let value = ((to >> shift) & 255) as f32;
        ((base + (value - base) * t).round() as u32) << shift
    };
    channel(16) | channel(8) | channel(0)
}

// Keep close threats at the original scale. Compress the outer ring so
// distant contacts still move on the radar as they approach.
fn radar_offset(delta: Vec2) -> Vec2 {
    let far = (delta.length() - 24.).max(0.);
    delta * vec2(1.6, -1.6) / (1. + far / 45.)
}

#[derive(Clone, Copy)]
enum Flight {
    Assemble(f32),
    Shatter(f32),
}

#[derive(Default)]
struct Wire(Vec<(Vec3, Vec3, u32)>);
impl Wire {
    fn edge(&mut self, a: Vec3, b: Vec3, c: u32) {
        self.0.push((a, b, c));
    }
    fn path(&mut self, points: &[Vec3], c: u32) {
        for pair in points.windows(2) {
            self.edge(pair[0], pair[1], c);
        }
    }
    fn ring(&mut self, p: Vec3, r: f32, n: usize, c: u32) {
        let at = |i: usize| p + (heading(i as f32 * TAU / n as f32) * r).extend(0.);
        for i in 0..n {
            self.edge(at(i), at(i + 1), c);
        }
    }
    fn landscape(&mut self, a: &Arena) {
        let view = |p: Vec2, z: f32| local(p - a.p, a.yaw).extend(z - HEIGHT);
        let cells = (LIMIT / 8.) as i32;
        for j in -cells..=cells {
            let x = j as f32 * 8.;
            // Split the long lines to keep ribbon widths uniform close to the viewer.
            for k in -2 * cells..2 * cells {
                let y = k as f32 * 4.;
                self.edge(view(vec2(x, y), 0.), view(vec2(x, y + 4.), 0.), GRID);
                self.edge(view(vec2(y, x), 0.), view(vec2(y + 4., x), 0.), GRID);
            }
        }
        for j in 0..4 {
            let at = |i: i32, h| {
                view(
                    Vec2::from_angle(i as f32 * TAU / 4.).rotate(Vec2::splat(LIMIT + 1.)),
                    h,
                )
            };
            let start = at(j, 0.);
            let end = at(j + 1, 0.);
            let post = |k| start.lerp(end, k as f32 / (2 * cells) as f32);
            for k in 0..2 * cells {
                let p = post(k);
                self.edge(p, post(k + 1), TEAL);
                self.edge(p, p + Vec3::Z * 1.1, TEAL);
            }
        }
        // Leave the horizon open behind tanks and incoming fire.
        let summit = |i: i32| {
            let j = i % 52;
            let h = ((j * 73 + j * j * 13 + a.stage as i32 % 37) % 31) as f32;
            (heading(i as f32 * TAU / 52. - a.yaw) * 135.).extend(10. + h * 0.62)
        };
        for j in 0..52 {
            self.edge(summit(j), summit(j + 1), 0x259f91);
        }
        let moon = (heading(0.37 - a.yaw) * 115.).extend(30.);
        let right = heading(0.37 - a.yaw).perp().extend(0.);
        for k in 0..11 {
            let h = k as f32 * 1.7 - 8.5;
            let span = right * (81. - h * h).sqrt();
            let mid = moon + Vec3::Z * h;
            self.edge(mid - span, mid + span, 0xe68947);
        }
        for i in 0..72 {
            let p = (heading(i as f32 * 2.4 - a.yaw) * 110.).extend(14. + (i * 47 % 56) as f32);
            self.edge(p, p + Vec3::Z * 0.16, TEAL);
        }
        for &rock in &a.cover {
            let p = view(rock, 0.);
            for (h, r) in [(0., COVER), (3., 1.5)] {
                self.ring(p + Vec3::Z * h, r, 6, TEAL);
            }
            for j in 0..6 {
                let d = heading(j as f32 * TAU / 6.).extend(0.);
                self.edge(p + d * COVER, p + d * 1.5 + Vec3::Z * 3., TEAL);
            }
        }
    }
    fn tank(&mut self, p: Vec3, yaw: f32, boss: bool, flash: bool, charge: bool) {
        let c = if flash {
            0xffffff
        } else if boss {
            RED
        } else {
            MINT
        };
        let scale = if boss { 1.92 } else { 1. };
        let at = |x, y, z| p + Vec2::from_angle(-yaw).rotate(vec2(x, y)).extend(z) * scale;
        // The hull traverses across the sight while the gun tracks the player.
        let chassis = |x, y, z| {
            let v = Vec2::from_angle(0.55).rotate(vec2(x, y));
            at(v.x, v.y, z)
        };
        // Tapered hull, turret and two independent track assemblies.
        let mut hull = |x: f32, y: f32, z: f32, w: f32, d: f32, h: f32, taper: f32, color| {
            let level = |k: f32| {
                [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.), (-1., -1.)].map(|(i, j)| {
                    chassis(
                        x + i * w * k,
                        y + j * d * k,
                        z + if k == 1. { 0. } else { h },
                    )
                })
            };
            let lo = level(1.);
            let hi = level(taper);
            self.path(&lo, color);
            self.path(&hi, color);
            for i in 0..4 {
                self.edge(lo[i], hi[i], color);
            }
        };
        hull(0., 0., 0.45, 1.45, 1.8, 0.62, 0.81, c);
        hull(0., -0.22, 1.07, 0.91, 1., 0.76, 0.67, c);
        for side in [-1., 1.] {
            hull(side * 1.32, 0., 0.08, 0.38, 1.68, 0.64, 0.91, c);
        }
        for side in [-1., 1.] {
            for j in 0..6 {
                let y = -1.38 + j as f32 * 0.55;
                self.edge(
                    chassis(side * 1.7, y, 0.09),
                    chassis(side * 1.67, y + 0.18, 0.69),
                    c,
                );
            }
            if boss {
                self.path(
                    &[
                        at(side * 0.8, 0., 1.2),
                        at(side * 1.66, -0.5, 2.42),
                        at(side * 1.4, 0.7, 1.),
                        at(side * 0.8, 0., 1.2),
                    ],
                    GOLD,
                );
            }
        }
        for &x in if boss { &[-0.44, 0.44][..] } else { &[0.][..] } {
            let barrel = |y| {
                [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.), (-1., -1.)]
                    .map(|(i, j)| at(x + i * 0.13, y, 1.45 + j * 0.13))
            };
            let end = barrel(2.7);
            for (start, tip) in barrel(0.5).into_iter().zip(end).take(4) {
                self.edge(start, tip, c);
            }
            self.path(&end, if charge { RED } else { GOLD });
            if charge {
                self.edge(end[0], end[2], GOLD);
                self.edge(end[1], end[3], GOLD);
            }
        }
        self.edge(
            at(-0.4, 0.43, 1.65),
            at(0.4, 0.43, 1.65),
            if charge { RED } else { GOLD },
        );
    }
    fn flying_tank(&mut self, p: Vec3, yaw: f32, boss: bool, charge: bool, flight: Flight) {
        // Generate the actual model in tank space. Each edge flies as one
        // rigid piece, including the treads, barrel rims and guardian fins.
        let first = self.0.len();
        self.tank(Vec3::ZERO, 0., boss, false, charge);
        let facing = Quat::from_rotation_z(-yaw);
        let scale = if boss { 1.5 } else { 1. };
        for (i, (a, b, color)) in self.0[first..].iter_mut().enumerate() {
            let mid = (*a + *b) * 0.5;
            // Stable per-edge directions, speeds and spin in both eyes.
            let seed = i as f32 + 1.;
            let offset = heading(seed * 2.4);
            let outward = (mid.truncate().normalize_or_zero() + offset * 0.8).normalize_or_zero();
            let speed = (seed * 0.618).fract();
            let lift = (seed * 0.414).fract();
            let axis = offset.perp().extend(2. * lift - 1.).normalize();
            let (displacement, spin, light, heat) = match flight {
                Flight::Assemble(left) => {
                    // The tracks seat first, followed by the turret and guns.
                    let early = (0.24 - mid.z * 0.11 / scale).max(0.) * (0.5 + speed * 0.5);
                    let t = ((left - early) / (1. - early)).max(0.);
                    let u = t * (0.25 + 0.75 * t);
                    let start = (outward * (7. + 9. * speed)).extend(2. + 8. * lift);
                    let flash = (1. - t * 7.).max(0.) * (left * 12.).min(1.);
                    (start * u, u * TAU, ((1. - left) * 6.).min(1.), 0.7 * flash)
                }
                Flight::Shatter(age) => {
                    let t = (age / (0.62 + 0.38 * lift)).min(1.);
                    let velocity = (outward * (5. + 9. * speed)).extend(3. + 6. * lift);
                    (
                        velocity * age - Vec3::Z * (8. * age * age),
                        age * (5. + 11. * lift),
                        ((1. - t) * 3.).min(1.),
                        (1. - age * 7.).max(0.),
                    )
                }
            };
            let center = mid + displacement * scale;
            let half = Quat::from_axis_angle(axis, spin) * ((*b - *a) * 0.5);
            *a = p + facing * (center - half);
            *b = p + facing * (center + half);
            *color = mix(SKY, mix(*color, 0xffffff, heat), light);
        }
    }
    fn world(&mut self, a: &Arena, time: f32) {
        self.landscape(a);
        let view = |p: Vec2| local(p - a.p, a.yaw);
        for t in &a.tanks {
            let p = view(t.p);
            let yaw = (-p.x).atan2(-p.y);
            if t.forming > 0. {
                let duration = if t.boss { GUARDIAN_ENTRY } else { PATROL_ENTRY };
                if t.forming < duration {
                    self.flying_tank(
                        p.extend(-HEIGHT),
                        yaw,
                        t.boss,
                        false,
                        Flight::Assemble(t.forming / duration),
                    );
                }
            } else {
                self.tank(
                    p.extend(-HEIGHT),
                    yaw,
                    t.boss,
                    t.flash > 0.,
                    t.reload < 0.65,
                );
            }
        }
        for wreck in &a.wrecks {
            self.flying_tank(
                view(wreck.p).extend(-HEIGHT),
                wreck.yaw - a.yaw,
                wreck.boss,
                wreck.charging,
                Flight::Shatter(wreck.age / SHATTER_TIME),
            );
        }
        for i in &a.items {
            // Keep a nearby pickup below the sight as the tank drives over it.
            let offset = view(i.p);
            let size = (offset.length() / 7.).min(1.);
            let bob = 1.19 + 0.13 * (time * 3.).sin();
            let p = offset.extend(bob * size - HEIGHT);
            let c = if i.shield { ICE } else { GOLD };
            self.ring(p - Vec3::Z * (0.71 * size), 0.9 * size, 8, c);
            let d = vec3(p.y, -p.x, 0.).normalize_or_zero();
            let shape: &[(f32, f32)] = if i.shield {
                &[
                    (-0.57, 0.47),
                    (0., 0.65),
                    (0.57, 0.47),
                    (0.45, -0.24),
                    (0., -0.65),
                    (-0.45, -0.24),
                    (-0.57, 0.47),
                ]
            } else {
                &[
                    (0.12, 0.66),
                    (-0.43, -0.1),
                    (0., -0.1),
                    (-0.12, -0.66),
                    (0.43, 0.1),
                    (0., 0.1),
                    (0.12, 0.66),
                ]
            };
            let at = |(x, y)| p + (d * x + Vec3::Z * y) * size;
            for pair in shape.windows(2) {
                self.edge(at(pair[0]), at(pair[1]), c);
            }
        }
        for shot in &a.shots {
            if !shot.hostile && a.p.distance(shot.p) < 1.5 {
                continue;
            }
            let p = view(shot.p).extend(if shot.hostile { 0. } else { -0.24 });
            let c = if shot.hostile { RED } else { GOLD };
            self.edge(p, p - local(shot.v, a.yaw).extend(0.) * 0.06, c);
            for j in 0..4 {
                let u = heading(j as f32 * TAU / 8.) * 0.14;
                let d = vec3(u.x, 0., u.y);
                self.edge(p - d, p + d, c);
            }
        }
        for &(pos, age) in &a.debris {
            let p = view(pos).extend(0.);

            for j in 0..23 {
                let d = heading(j as f32 * 2.4).extend((j * 7 % 13) as f32 * 0.17 - 0.6);
                let q = p + d * (age * 5.) - Vec3::Z * (age * age * 4.);
                self.edge(q, q + d * 0.52, if j % 2 == 0 { GOLD } else { RED });
            }
        }
    }
    fn display(&self, s: &mut Scene, center: Vec2, focal: f32) {
        for &(mut a, mut b, c) in &self.0 {
            if c == SKY || (a.y < 0.24 && b.y < 0.24) {
                continue;
            }
            if a.y < 0.24 {
                a = a.lerp(b, (0.24 - a.y) / (b.y - a.y));
            }
            if b.y < 0.24 {
                b = b.lerp(a, (0.24 - b.y) / (a.y - b.y));
            }
            let project = |p: Vec3| center + vec2(p.x, -p.z) * (focal / p.y);
            let (u, v) = (project(a), project(b));
            if u.max(v).cmplt(vec2(0., 80.)).any() || u.min(v).cmpgt(vec2(1200., 751.)).any() {
                continue;
            }
            let width = match c {
                GRID => 0.95,
                TEAL => 1.25,
                MINT => 1.65,
                RED | GOLD | ICE => 2.15,
                _ => 1.45,
            };
            let distance = ((a + b) * 0.5).length();
            s.beam(u, v, width, 0., distance_color(c, distance));
        }
    }
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    fn mesh(&self) -> Vec<crate::render::WorldVertex> {
        use crate::render::WorldVertex as Vertex;
        let mut vertices = Vec::with_capacity(self.0.len() * 6);
        for &(a, b, c) in &self.0 {
            if c == SKY || a.y.max(b.y) < 0.05 {
                continue;
            }
            // A ribbon in 3D, with a nearly constant angular stroke width.
            let n = a.cross(b).normalize_or_zero() * if c == GRID { 0.00085 } else { 0.00165 };
            let u = n * a.length();
            let v = n * b.length();
            let color = [c >> 16, (c >> 8) & 255, c & 255].map(|k| k as f32 / 255.);
            vertices.extend(
                [a - u, a + u, b + v, b + v, b - v, a - u].map(|p| Vertex { p: p.into(), color }),
            );
        }
        vertices
    }
}

impl Arena {
    pub(in crate::cabinets) fn draw(
        &self,
        s: &mut Scene,
        time: f32,
        hit: Option<Impact<Vec2>>,
        lives: u8,
        score: u32,
        vr: bool,
    ) {
        let mut wire = Wire::default();
        wire.world(self, time);
        wire.display(s, CENTER, FOCAL);
        let mut hud = Wire::default();
        let mut beam = |a: Vec2, b: Vec2, c, depth: f32| {
            let at = |v: Vec2| vec3(v.x / 460., 1., -v.y / 460.) * depth;
            hud.edge(at(a), at(b), c);
            s.beam(
                CENTER + a,
                CENTER + b,
                if c == TEAL { 1.2 } else { 2. },
                125.,
                c,
            );
        };
        // From inside the player's tank it's the sight that breaks apart.
        // Keep its pieces at combat depth in VR, even as they fly out.
        let mut sight = |a: Vec2, b: Vec2, c| {
            let Some(impact) = hit else {
                return beam(a, b, c, 14.);
            };
            let t = impact.progress;
            let spread = if impact.terminal {
                t * 1.6
            } else {
                4. * t * (1. - t)
            };
            let mid = (a + b) * 0.5;
            let spin = (a.x + b.y).sin();
            let dir =
                (mid.normalize_or_zero() - impact.cause * vec2(0.4, -0.4)).normalize_or_zero();
            let center = mid + dir * spread * (134. + spin * 65.);
            let half = local((b - a) * 0.5, spin * spread * 5.);
            beam(center - half, center + half, c, 14.);
        };
        for side in [-1., 1.] {
            sight(vec2(side * 24., 0.), vec2(side * 99., 0.), ICE);
            sight(vec2(0., side * 22.), vec2(0., side * 48.), ICE);
            for j in 1..=4 {
                let x = side * j as f32 * 20.;
                sight(vec2(x, -4.), vec2(x, 4.), ICE);
            }
            for sign in [-1., 1.] {
                let corner = vec2(side * 124., sign * 70.);
                sight(corner, corner - vec2(24. * side, 0.), TEAL);
                sight(corner, corner - vec2(0., 18. * sign), TEAL);
            }
        }
        // Radar bearings rotate with the hull.
        let mut line = |a: Vec2, b: Vec2, c| {
            let depth = if a.length() < 150. && b.length() < 150. {
                14.
            } else {
                3.
            };
            beam(a, b, c, depth);
        };
        let radar = if vr { vec2(0., -220.) } else { vec2(0., -234.) };
        for k in 0..64 {
            let a = heading(k as f32 * TAU / 64.);
            let b = heading((k + 1) as f32 * TAU / 64.);
            line(radar + a * 72., radar + b * 72., MINT);
            if k % 4 == 0 {
                line(radar + a * 63., radar + a * 72., TEAL);
            }
            if k % 2 == 0 {
                line(radar + a * 38., radar + b * 38., TEAL);
            }
        }
        let sweep = heading(time * 2.6);
        line(radar, radar + sweep * 70., TEAL);
        for side in [-1., 1.] {
            line(radar, radar + vec2(side * 42., -57.), TEAL);
        }
        let blip = |p| radar + radar_offset(local(p - self.p, self.yaw));
        // Only plot nearby cover. Leave the outer ring to distant threats.
        for &tower in &self.cover {
            if tower.distance(self.p) <= 24. {
                let q = blip(tower);
                for j in 0..6 {
                    let corner = |i| q + heading(i as f32 * TAU / 6.) * COVER * 1.6;
                    line(corner(j), corner(j + 1), TEAL);
                }
            }
        }
        for t in &self.tanks {
            let q = blip(t.p);
            let size = 4. + 5. * t.forming;
            for d in [Vec2::X, Vec2::Y] {
                line(q - d * size, q + d * size, if t.boss { GOLD } else { RED });
            }
        }
        for i in &self.items {
            let q = blip(i.p);
            line(
                q - Vec2::X * 2.,
                q + Vec2::X * 2.,
                if i.shield { ICE } else { GOLD },
            );
        }
        for shot in &self.shots {
            if shot.hostile {
                line(blip(shot.p), blip(shot.p - shot.v * 0.4), RED);
            }
        }
        let count = self.remaining();
        for j in 0..count {
            let x = (j as f32 - (count as f32 - 1.) * 0.5) * 15.;
            line(
                vec2(x - 5., -112.),
                vec2(x + 5., -112.),
                if self.guardian() { RED } else { MINT },
            );
        }
        for j in 0..lives {
            let q = vec2(-22. + 22. * j as f32, 260.);
            for side in [-1., 1.] {
                line(q + vec2(0., -6.), q + vec2(side * 7., 6.), MINT);
            }
        }
        if self.shield {
            for k in -8..8 {
                let point = |j: i32| heading(j as f32 * 0.09) * 158.;
                line(point(k), point(k + 1), ICE);
            }
        }
        if self.rapid > 0. {
            line(vec2(-72., 196.), vec2(-72. + 16. * self.rapid, 196.), GOLD);
        }
        if vr {
            // The normal score panel is outside the scope. Use seven-segment
            // readouts to keep the stage and score visible in the sight.
            let mut digits = |mut n: u32, places: usize, right: f32, color| {
                let points = [
                    vec2(0., 0.),
                    vec2(9., 0.),
                    vec2(9., 10.),
                    vec2(9., 20.),
                    vec2(0., 20.),
                    vec2(0., 10.),
                ];
                for i in 0..places {
                    let mask = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f]
                        [(n % 10) as usize];
                    let base = vec2(right - i as f32 * 15., -204.);
                    for (bit, (a, b)) in [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0), (5, 2)]
                        .into_iter()
                        .enumerate()
                    {
                        if mask & (1 << bit) != 0 {
                            line(base + points[a], base + points[b], color);
                        }
                    }
                    n /= 10;
                }
            };
            digits(self.stage, 2, -132., GOLD);
            digits(score, 6, 186., MINT);
        }
        if let Some(impact) = hit {
            let cause = impact.cause * vec2(1., -1.);
            let origin = cause.normalize_or_zero() * 130.;
            for k in 0..15 {
                let d = heading(k as f32 * 2.4);
                let end = origin + d * (55. + impact.progress * 160.);
                line(origin, end, RED);
                line(end, end + d.perp() * 23., RED);
            }
        }
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        if vr {
            for i in 0..144 {
                let at = |j: i32, r: f32| {
                    let d = heading(j as f32 * TAU / 144.) * r;
                    vec3(d.x, 1.4, d.y)
                };
                hud.edge(at(i, 1.), at(i + 1, 1.), MINT);
                hud.edge(at(i, 1.026), at(i + 1, 1.026), TEAL);
                hud.edge(at(i, 1.), at(i, if i % 6 == 0 { 0.93 } else { 0.98 }), TEAL);
            }
            wire.0.extend(hud.0);
            s.layers.scope = Some(wire.mesh());
        }
    }
}
pub(in crate::cabinets) fn attract(s: &mut Scene, x: f32, t: f32) {
    let mut w = Wire::default();
    w.tank(
        vec3(0., 6., -2.45),
        3.65 + 0.35 * t.sin(),
        false,
        false,
        false,
    );
    w.display(s, vec2(x + 5., 318.), 207.);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn radar_preserves_bearings_and_separates_the_far_ranges() {
        let diagonal = Vec2::ONE.normalize();
        let mut previous = 0.;
        for range in [10., 24., 42., LIMIT, 2. * LIMIT, 2. * LIMIT * 2_f32.sqrt()] {
            let q = radar_offset(diagonal * range);
            assert!(q.length() > previous && q.length() < 68.);
            assert!(q.normalize().distance(diagonal * vec2(1., -1.)) < 0.001);
            previous = q.length();
        }
    }

    #[test]
    fn fragments_match_the_model_and_tumble_without_stretching() {
        let p = vec3(3., 16., -HEIGHT);
        for boss in [false, true] {
            for (flight, charge, intact) in [
                (Flight::Assemble(0.), false, true),
                (Flight::Assemble(0.6), false, false),
                (Flight::Shatter(0.), true, true),
                (Flight::Shatter(0.3), true, false),
            ] {
                let mut model = Wire::default();
                model.tank(p, 2.4, boss, false, charge);
                let mut animated = Wire::default();
                animated.flying_tank(p, 2.4, boss, charge, flight);
                assert_eq!(model.0.len(), animated.0.len());
                for ((a, b, _), (u, v, _)) in model.0.into_iter().zip(animated.0) {
                    assert!((a.distance(b) - u.distance(v)).abs() < 0.0001);
                    assert_eq!(a.distance(u) < 0.0001 && b.distance(v) < 0.0001, intact);
                }
            }
        }
    }

    #[test]
    fn distance_fade_preserves_nearby_color_and_distant_silhouettes() {
        for color in [MINT, TEAL, GOLD, ICE, RED, GRID] {
            assert_eq!(distance_color(color, 8.), color);
            assert!(distance_color(color, 16.) > distance_color(color, 32.));
            assert!(distance_color(color, 32.) > distance_color(color, 135.));
            assert!(distance_color(color, 135.) > SKY);
        }
    }
}
