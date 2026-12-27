// Shared low-poly geometry. Z is height here. The headset camera converts
// (across, along, height) to OpenXR's (right, up, back).
mod garden;
mod hatch;
mod props;
mod sand;
use super::*;
use glam::{Vec3, vec3};
use std::f32::consts::TAU;
// Cut the same openings from both the turf and the ground beneath it.
const CUP_ROWS: std::ops::Range<f32> = 10.75..11.5;
const CUT: f32 = 0.32;

// Portal pairs are laid out in order from tee to cup, on row boundaries.
fn cutouts(h: &Hole) -> impl Iterator<Item = (std::ops::Range<f32>, f32, f32)> + '_ {
    h.objects
        .iter()
        .filter(|o| matches!(o.kind, Kind::Portal | Kind::Exit))
        .map(|o| {
            (
                o.center.y - terrain::DY..o.center.y + terrain::DY,
                o.center.x,
                hatch::HALF,
            )
        })
        .chain([(CUP_ROWS, h.cup.x, CUT)])
}

pub fn offset(n: usize) -> Vec2 {
    let row = n / 3;
    let col = if row == 1 { 2 - n % 3 } else { n % 3 };
    vec2((col as f32 - 1.) * 9., row as f32 * 16.)
}
use crate::render::WorldVertex as Vertex;
pub struct World {
    pub vertices: Vec<Vertex>,
    pub(super) ball: std::ops::Range<usize>,
    pub(super) animals: std::ops::Range<usize>,
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    pub eye: Vec2,
    pub eye_height: f32,
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    pub blink: f32,
    marker_height: f32,
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    pub sky: [f32; 3],
    origin: Vec2,
}
fn rgb(c: u32) -> [f32; 3] {
    [c >> 16, (c >> 8) & 255, c & 255].map(|k| k as f32 / 255.)
}

// A travelling fold that starts at the pole and grows towards the free tip.
// Components are reach, sideways deflection and lift in metres.
pub(super) fn pennant(u: f32, time: f32) -> Vec3 {
    let breeze = 0.78 + 0.22 * (time * 1.21).sin();
    let phase = time * 3.25 - u * 6.2;
    let fold = breeze * phase.sin();
    vec3(
        0.60 - 0.035 * fold.abs(),
        0.075 * fold,
        0.042 * breeze * (phase + 0.6).sin() + 0.015 * (time * 4.7 - u * 9.).sin(),
    ) * u
}

impl World {
    // The same slow gust reaches neighbouring plants at slightly different
    // times. Flex the tops most and leave roots and trunks anchored.
    fn sway(&mut self, start: usize, p: Vec2, time: f32, height: f32, reach: f32) {
        let phase = time * 1.08 - (p + self.origin).dot(vec2(0.52, 0.31));
        let bend = vec2(0.8 * phase.sin(), 0.42 * (phase * 1.53).sin()) * reach;
        for v in &mut self.vertices[start..] {
            let weight = ((v.p[2] - 0.01) / height).clamp(0., 1.).powi(2);
            v.p[0] += bend.x * weight;
            v.p[1] += bend.y * weight;
        }
    }

    fn tri(&mut self, points: [Vec3; 3], color: u32, light: f32) {
        let color = rgb(color).map(|x| x * light);
        self.vertices.extend(points.map(|v| Vertex {
            p: (v + self.origin.extend(0.)).into(),
            color,
        }))
    }
    fn quad(&mut self, [a, b, c, d]: [Vec3; 4], color: u32, light: f32) {
        self.tri([a, b, c], color, light);
        self.tri([a, c, d], color, light)
    }
    fn strip(&mut self, a: Vec2, b: Vec2, w: f32, z: f32, c: u32) {
        let v = (b - a).normalize_or_zero().perp() * w * 0.5;
        self.quad([a - v, b - v, b + v, a + v].map(|p| p.extend(z)), c, 1.)
    }
    fn tower(&mut self, p: Vec2, base: f32, h: f32, r: [f32; 2], color: u32, sides: usize) {
        let top = p.extend(base + h);
        for i in 0..sides {
            let unit = |j: usize| Vec2::from_angle(j as f32 * TAU / sides as f32);
            let (u, v) = (unit(i), unit(i + 1));
            let a = top + (u * r[1]).extend(0.);
            let b = top + (v * r[1]).extend(0.);
            if h > 0. {
                self.quad(
                    [
                        (p + u * r[0]).extend(base),
                        (p + v * r[0]).extend(base),
                        b,
                        a,
                    ],
                    color,
                    0.72 - 0.21 * u.x,
                )
            }
            if r[1] > 0. {
                self.tri([top, a, b], color, 1.)
            }
        }
    }
    fn dot(&mut self, p: Vec2, z: f32, r: f32, c: u32) {
        self.tower(p, z, 0., [r; 2], c, 20)
    }
    fn landmark(&mut self, p: Vec2, g: &Golf) {
        let [ground, turf, trim, _] = COURSES[g.course].colors;
        let s = 0.84 + 0.18 * (p.y * 3.).cos();
        self.dot(p + vec2(0.15, 0.10), 0.005, 0.74, (ground >> 1) & 0x7f7f7f);
        match g.course {
            0 | 3 => {
                let start = self.vertices.len();
                self.tower(p, 0., 1., [0.16, 0.12], 0x995039, 7);
                for j in 0..3 {
                    let t = j as f32;
                    self.tower(
                        p,
                        0.54 + t * 0.63,
                        1.43 * s,
                        [0.76 - t * 0.12, 0.],
                        if g.course == 3 {
                            0xdaffff
                        } else {
                            [0x145740, 0x248354, 0x62c764][j]
                        },
                        8,
                    )
                }
                self.sway(start, p, g.time, 1.8 + 1.43 * s, 0.065);
            }
            7 => {
                // Staggered bands of wind rotate around a tapering waterspout.
                for j in 0..7 {
                    let t = j as f32;
                    let d = Vec2::from_angle(g.time * 1.8 + t * 0.41) * 0.14;
                    let r = 0.16 + t * 0.09;
                    self.tower(
                        p + d,
                        t * 0.36,
                        0.31,
                        [r, r + 0.07],
                        if j % 2 == 0 { trim } else { 0xc29bff },
                        9,
                    );
                }
            }
            1 => {
                let start = self.vertices.len();
                self.tower(p, 0., 2., [0.19, 0.11], 0xab693a, 7);
                for i in 0..7 {
                    let d = Vec2::from_angle(i as f32 * TAU / 7.);
                    let flutter = (g.time * 1.82 + i as f32 + p.y).sin();
                    let tip = p + d * 0.91 + d.perp() * (0.024 * flutter);
                    self.quad(
                        [
                            p.extend(2.),
                            (p + d * 0.48 + d.perp() * 0.24).extend(2.26),
                            tip.extend(1.66 + 0.035 * flutter),
                            (p + d * 0.48 - d.perp() * 0.24).extend(2.26),
                        ],
                        0x71dd60,
                        1. - 0.04 * i as f32,
                    )
                }
                self.sway(start, p, g.time, 2.26, 0.048);
            }
            8 => {
                self.tower(p, 0., 1.84 * s, [0.69, 0.55], 0x624359, 8);
                self.tower(p, 1.84 * s, 0.32, [0.55, 0.72], 0x976579, 8);
                self.tower(p, 1.84 * s + 0.32, 0.08, [0.45; 2], trim, 8);
                for j in 0..6 {
                    let d = Vec2::from_angle(j as f32 * TAU / 6.);
                    self.tower(p + d * 0.58, 1.84 * s + 0.32, 0.34, [0.19; 2], 0x976579, 4);
                }
            }
            2 => {
                for j in 0..4 {
                    let y = j as f32;
                    self.tower(
                        p,
                        y * s * 0.59,
                        s * 0.59,
                        [0.76 - y * 0.1, 0.61 - y * 0.09],
                        if j % 2 == 0 { trim } else { 0xb74c32 },
                        6,
                    )
                }
            }
            6 => {
                self.tower(p, 0., 0.38, [0.81, 0.68], 0x8177bc, 6);
                self.tower(p, 0.38, 1.04, [0.54, 0.37], 0xada3de, 6);
                let z = 1.65 + 0.11 * (g.time * 2. + p.y).sin();
                self.tower(p, z, 0.57, [0., 0.58], 0x9d4dbb, 5);
                self.tower(p, z + 0.57, 0.86, [0.58, 0.], trim, 5);
            }
            5 => {
                self.tower(p, 0., 0.5, [0.49, 0.27], 0xff6e30, 8);
                self.tower(p, 0.5, 1.64, [0.36; 2], 0xe8ecfb, 8);
                self.tower(p, 1.51, 0.27, [0.37; 2], 0x4396ff, 8);
                self.tower(p, 2.14, 0.91, [0.36, 0.], 0xff455a, 8);
                for j in 0..4 {
                    let d = Vec2::from_angle(j as f32 * TAU / 4.);
                    self.tower(p + d * 0.49, 0., 1.05, [0.23, 0.], trim, 5);
                }
            }
            4 => {
                self.tower(p, 0., 2.3 * s, [0.51, 0.42], turf, 6);
                for z in [0.1, 1.92, 2.24] {
                    self.tower(p, z * s, 0.14, [0.56; 2], trim, 6)
                }
                self.tower(p, 2.38 * s, 0.16, [0.74; 2], trim, 12);
                self.dot(p, 2.38 * s + 0.17, 0.56, 0x262744);
                for i in 0..12 {
                    let d = Vec2::from_angle(i as f32 * TAU / 12. + g.time * 0.42);
                    self.tower(p + d * 0.66, 2.38 * s + 0.16, 0.23, [0.105; 2], trim, 4);
                }
                for t in [g.time * 0.54, g.time * 0.045] {
                    self.strip(
                        p,
                        p + Vec2::from_angle(t) * 0.44,
                        0.06,
                        2.38 * s + 0.18,
                        0xffffff,
                    );
                }
            }
            _ => {
                self.tower(p, 0., 1.75, [0.09; 2], trim, 8);
                self.tower(p, 1.75, 0.47, [0.17, 0.64], 0xff519b, 10);
                for i in 0..10 {
                    let a = Vec2::from_angle(i as f32 * TAU / 10. + g.time * 0.29);
                    let b = Vec2::from_angle((i + 1) as f32 * TAU / 10. + g.time * 0.29);
                    self.tri(
                        [
                            (p + a * 0.79).extend(2.22),
                            (p + b * 0.79).extend(2.22),
                            p.extend(2.96),
                        ],
                        if i % 2 == 0 { 0xff4698 } else { trim },
                        1.,
                    );
                    self.tower(p + a * 0.64, 1.92, 0.18, [0.08; 2], 0xfff9b2, 6);
                }
            }
        }
    }
    // Keep the ground plane out of the wells, including on level greens.
    fn ground(&mut self, min: Vec2, max: Vec2, color: u32) {
        let a = vec2(min.x, max.y);
        let b = vec2(max.x, min.y);
        self.quad([min, b, max, a].map(|p| p.extend(0.)), color, 1.);
    }

    fn cup(&mut self, p: Vec2, turf: u32) {
        // Match the gap left by the three rows of turf around the pin.
        let corner = |i: usize| {
            let a = [
                vec2(-CUT, CUP_ROWS.start - p.y),
                vec2(CUT, CUP_ROWS.start - p.y),
                vec2(CUT, CUP_ROWS.end - p.y),
                vec2(-CUT, CUP_ROWS.end - p.y),
            ];
            let side = (i / 8) % 4;
            a[side].lerp(a[(side + 1) % 4], (i % 8) as f32 / 8.)
        };
        for i in 0..32 {
            let [a, b] = [corner(i), corner(i + 1)];
            let [u, v] = [a.normalize(), b.normalize()];
            let band = |r: f32, z: f32| [(p + u * r).extend(z), (p + v * r).extend(z)];
            let [c, d] = band(0.24, 0.012);
            let [e, f] = band(RIM, 0.022);
            let [j, k] = band(RIM, -0.05);
            let [l, m] = band(RIM, -CUP_DEPTH);
            self.quad(
                [(p + a).extend(0.01), (p + b).extend(0.01), d, c],
                turf,
                0.95,
            );
            self.quad([c, d, f, e], 0xfff9df, 1.);
            self.quad([e, f, k, j], 0x8ba3aa, 0.71 + u.x * 0.22);
            self.quad([j, k, m, l], 0x284055, 0.67 + u.x * 0.26);
            self.tri([p.extend(-CUP_DEPTH), l, m], 0x091321, 1.);
        }
    }
    fn green(&mut self, g: &Golf, h: &Hole, n: usize, vr: bool) {
        let active = g.n == n;
        let start = self.vertices.len();
        self.garden(h, g, n);
        let covered = active && g.phase != Phase::Choose && g.in_tunnel();
        self.playfield(g, h, n, vr, active, covered);
        for v in &mut self.vertices[start..] {
            let point = vec2(v.p[0], v.p[1]) - self.origin;
            v.p[2] += h.surface(point).0;
        }
        self.retaining_walls(h, g);
        if active {
            // Apply the slope at the centre only so the ball stays round.
            let menu = g.phase == Phase::Choose;
            let mut center = if menu {
                h.tee.extend(h.surface(h.tee).0 + 0.035 + R)
            } else {
                g.ball_center()
            };
            center += self.origin.extend(0.);
            let r = if g.phase == Phase::Play && g.delay > 0. {
                R * g.delay / SPLASH_TIME
            } else {
                R
            };
            let below = (h.surface(h.cup).0 - center.z).max(0.);
            let shade = if g.phase == Phase::Sunk {
                1. - 0.55 * below / (CUP_DEPTH - R)
            } else {
                1.
            };
            let start = self.vertices.len();
            if menu || (!covered && !g.portal.is_some_and(portal::Transit::underground)) {
                self.golf_ball(center, r, g.orientation, shade);
            }
            self.ball = start..self.vertices.len();
        }
        if vr {
            // Ease the virtual floor down towards the paths between holes.
            let floor = |p: Vec2| {
                let p = p - self.origin;
                let hgt = h.surface(p).0;
                hgt * ((4.45 - p.x.abs()) / 1.28).clamp(0., 1.)
                    * ((8. - (p.y - 6.).abs()) / 1.1).clamp(0., 1.)
            };
            self.eye_height = self.eye_height.max(floor(g.eye));
            if let Some(p) = g.teleport {
                self.marker_height = self.marker_height.max(floor(p));
            }
        }
    }
    fn golf_ball(&mut self, center: Vec3, radius: f32, rotation: Quat, shade: f32) {
        // Paint a blue alignment band and a red pip on the rotating shell.
        // Light stays fixed in world space as the marks turn past it.
        let sample = |i: usize, j: usize| {
            let (s, c) = (i as f32 * TAU / 40.).sin_cos();
            let local = (Vec2::from_angle(j as f32 * TAU / 32.) * s).extend(c);
            let normal = rotation * local;
            let light = normal.dot(vec3(-0.39, -0.48, 0.78)).max(0.);
            let paint = if local.y.abs() > 0.94 {
                0xff493c
            } else if i == 10 {
                0x1258c6
            } else {
                0xffffff
            };
            let color =
                rgb(paint).map(|x| shade * (x * (0.61 + 0.39 * light) + 0.06 * light.powi(12)));
            Vertex {
                p: (center + normal * radius).into(),
                color,
            }
        };
        let row = |i| std::array::from_fn::<_, 32, _>(|j| sample(i, j));
        let mut a = row(0);
        for i in 1..=20 {
            let b = row(i);
            for j in 0..32 {
                let k = (j + 1) % 32;
                self.vertices.extend([a[j], b[j], b[k], a[j], b[k], a[k]]);
            }
            a = b;
        }
    }
    fn playfield(&mut self, g: &Golf, h: &Hole, n: usize, vr: bool, active: bool, covered: bool) {
        let trim = COURSES[g.course].colors[2];
        self.dot(h.tee, 0.013, 0.25, 0x94e89f);
        for o in &h.objects {
            let p = o.at(g.time);
            let r = o.r;
            let c = if g.course == 8 && o.kind == Kind::Water {
                0xff532e
            } else {
                o.kind.color()
            };
            if matches!(o.kind, Kind::Portal | Kind::Exit) {
                let portal = if active && g.phase != Phase::Choose {
                    g.portal
                } else {
                    None
                };
                self.hatch(*o, portal, g.time);
            } else if o.kind == Kind::Sand {
                self.sand_disk(g, n, p, r);
            } else if o.kind.solid() {
                self.dot(p + vec2(0.055, 0.06), 0.014, r + 0.04, 0x255049);
                self.tower(p, 0.015, 0.33, [r, r * 0.93], c, 16);
                self.dot(p, 0.35, r * 0.73, 0xffefae);
                self.dot(p, 0.36, r * 0.54, c);
                if o.kind == Kind::Slider {
                    self.strip(
                        p - Vec2::X * r * 0.39,
                        p + Vec2::X * r * 0.39,
                        0.07,
                        0.37,
                        0xffffff,
                    )
                }
            } else {
                self.dot(p, 0.018, r, 0xfff1cb);
                self.dot(p, 0.02, r * 0.92, c);
                for i in -1..=1 {
                    let q = p + Vec2::Y * r * 0.35 * i as f32;
                    match o.kind {
                        Kind::Water if g.course != 8 => {
                            let phase = 2.6 * g.time + p.x + 2.1 * i as f32;
                            let center =
                                p + vec2(0.39 * i as f32 + 0.075 * phase.sin(), 0.08 * phase.cos())
                                    * r;
                            self.ripple(center, r * (0.42 + 0.1 * phase.cos()), phase, 0xacf3ff);
                        }
                        Kind::Boost => {
                            for s in [-1., 1.] {
                                self.strip(
                                    q + vec2(s * 0.38, -0.11) * r,
                                    q + Vec2::Y * 0.11 * r,
                                    0.042,
                                    0.023,
                                    0x336536,
                                )
                            }
                        }
                        Kind::Vortex => {
                            let d = Vec2::from_angle(g.time * 2. + i as f32 * TAU / 3.) * r * 0.61;
                            self.strip(p - d * 0.34, p + d, 0.06, 0.024, 0xffffff);
                        }
                        _ => self.strip(
                            q - Vec2::X * r * 0.35,
                            q + Vec2::X * r * 0.35,
                            0.032,
                            0.024,
                            0xffffff,
                        ),
                    }
                }
            }
        }
        for f in [Some(h.feature), h.second].into_iter().flatten() {
            let start = self.vertices.len();
            self.prop(f, g, covered);
            if active && f.animal() {
                self.animals = start..self.vertices.len();
            }
        }
        self.cup(h.cup, COURSES[g.course].colors[1]);
        let pole = h.cup + Vec2::Y * 0.22;
        let flag = if active { 0xff3858 } else { 0xffcb62 };
        if vr {
            // Numbered tee markers help visitors navigate the whole course.
            let marker = h.banks[0][0] - vec2(0.23, 0.24);
            self.tower(marker, 0., 0.51, [0.045; 2], trim, 6);
            let at = |x: f32, z: f32| (marker + Vec2::X * x).extend(z);
            self.quad(
                [
                    at(-0.21, 0.5),
                    at(0.21, 0.5),
                    at(0.21, 0.98),
                    at(-0.21, 0.98),
                ],
                0x182541,
                1.,
            );
            let digit = [0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f][n];
            for (i, (x, z, horizontal)) in [
                (0., 0.9, true),
                (0.09, 0.82, false),
                (0.09, 0.66, false),
                (0., 0.58, true),
                (-0.09, 0.66, false),
                (-0.09, 0.82, false),
                (0., 0.74, true),
            ]
            .into_iter()
            .enumerate()
            {
                if digit & (1 << i) == 0 {
                    continue;
                }
                let (w, h) = if horizontal {
                    (0.1, 0.019)
                } else {
                    (0.019, 0.08)
                };
                self.quad(
                    [
                        at(x - w, z - h),
                        at(x + w, z - h),
                        at(x + w, z + h),
                        at(x - w, z + h),
                    ]
                    .map(|v| v - Vec3::Y * 0.006),
                    0xffed98,
                    1.,
                );
            }
        }
        let overhead = !vr && (g.top || g.vr) && g.phase != Phase::Choose;
        if overhead {
            self.strip(pole, pole - Vec2::X * 0.935, 0.035, 1.48, 0xffffff);
        } else {
            self.tower(pole, 0., 1.68, [0.023; 2], 0xffffff, 6);
        }
        let time = g.time + n as f32 * 0.43;
        let cloth = |u: f32| {
            let wave = pennant(u, time);
            let half = 0.185 * (1. - u);
            if overhead {
                // A vertical flag is edge-on in the overhead view. Lay the
                // pennant out beside the pin, keeping the cup unobstructed.
                let p = (pole + vec2(-0.75 - wave.z, wave.x * 0.8)).extend(1.49);
                return [p + Vec3::X * half, p - Vec3::X * half];
            }
            let p = pole.extend(1.495) + wave;
            [p + Vec3::Z * half, p - Vec3::Z * half]
        };
        let mut edge = cloth(0.);
        for i in 1..=10 {
            let u = i as f32 / 10.;
            let next = cloth(u);
            let shade = 0.91 + 0.12 * (time * 3.25 - u * 6.2).cos();
            self.quad([edge[0], edge[1], next[1], next[0]], flag, shade);
            edge = next;
        }
        if !active {
            return;
        }
        if g.ready() {
            // Follow the aim with a putter head and shaft, behind the ball.
            let dir = g.direction();
            let side = dir.perp();
            let p = g.ball - dir * (0.21 + g.power * 0.25);
            self.strip(p - side * 0.24, p + side * 0.24, 0.11, 0.12, 0x192d48);
            self.strip(p - side * 0.22, p + side * 0.22, 0.074, 0.13, 0xdde8fa);
            self.strip(p - dir * 0.046, p + dir * 0.046, 0.028, 0.14, 0x172337);
            let heel = p - side * 0.18;
            self.tower(heel, 0.13, 0.73, [0.014; 2], 0xdde8fa, 7);
            self.tower(heel, 0.86, 0.28, [0.024; 2], 0x173648, 7);
            for i in 1..=24 {
                let p = g.ball + g.direction() * (0.16 + i as f32 * 0.125);
                if !(0.0..12.0).contains(&p.y) {
                    break;
                }
                let [left, right] = h.bounds(p.y);
                if p.x < left || p.x > right {
                    break;
                }
                let lit = i as f32 <= g.power * 24.;
                if let Some(height) = h.feature.ramp_height(p) {
                    // Outline the dots against the cream chevrons.
                    let start = self.vertices.len();
                    self.dot(p, height + 0.056, 0.046, 0x192641);
                    self.dot(
                        p,
                        height + 0.06,
                        0.035,
                        if lit { 0xffff80 } else { 0x607588 },
                    );
                    // Both desktop cameras and the headset use the same ramp.
                    for v in &mut self.vertices[start..] {
                        v.p[2] += (v.p[1] - self.origin.y - p.y) * stunts::LIP / stunts::RUN;
                    }
                } else {
                    self.dot(p, 0.06, 0.035, if lit { 0xffff80 } else { 0x316453 });
                }
            }
        }
        if g.delay > 0. && matches!(g.phase, Phase::Sunk | Phase::Play) {
            let sunk = g.phase == Phase::Sunk;
            let t = 1. - g.delay / if sunk { SUNK_TIME - 0.3 } else { SPLASH_TIME };
            if t < 0. {
                return;
            }
            let count = if sunk && g.score[g.n] == 1 { 60 } else { 26 };
            for i in 0..count {
                let a = i as f32 * 2.4;
                let spread = if sunk { 1. } else { 0.52 };
                let p = g.ball
                    + Vec2::from_angle(a) * (0.15 + t * spread * (1. + 0.35 * (a * 7.).cos()));
                let z = spread * (5.6 + (a * 4.).cos()) * t * (1. - t);
                let color = if sunk {
                    [0xffd844, 0xfd4480, 0x4affcc, 0xffffff][i % 4]
                } else if g.course == 8 {
                    0xffb024
                } else {
                    0x91ffff
                };
                let r = 0.047 * (1. - t * t);
                self.tower(p, z + 0.06, r * 1.6, [r, 0.], color, 4);
            }
        }
        if g.phase != Phase::Sunk && !g.in_portal() && !covered {
            let p = if g.phase == Phase::Choose {
                h.tee
            } else {
                g.ball
            };
            self.dot(p + vec2(0.026, 0.025), 0.035, R * 1.13, 0x1a3543);
            if vr && g.hop > 0. && g.hop < ARRIVAL {
                let t = 1. - g.hop / ARRIVAL;
                for i in 0..12 {
                    let dir = Vec2::from_angle(i as f32 * TAU / 12. + t * 0.5);
                    self.dot(
                        p + dir * (0.19 + t * 0.5),
                        0.08 + t * (1. - t),
                        0.045 * (1. - t),
                        if i % 2 == 0 { 0xffdc46 } else { 0x57ffec },
                    );
                }
            }
        }
    }
    // A short gauge beside the putter stays readable when the guide runs
    // over a crest or ends early at a wall. Keep it fixed as the aim turns.
    fn power_bar(&mut self, g: &Golf) {
        self.origin = g.eye;
        let center = vec3(0.70, 1.45, self.eye_height + 0.52);
        let up = vec3(0., 0.55, 0.835);
        let front = Vec3::X.cross(up);
        let mut rect = |left, right, h: f32, lift, color| {
            let point = |x: f32, y: f32| center + Vec3::X * x + up * y + front * lift;
            self.quad(
                [
                    point(left, -h),
                    point(right, -h),
                    point(right, h),
                    point(left, h),
                ],
                color,
                1.,
            );
        };
        rect(-0.27, 0.27, 0.04, 0., 0x192641);
        rect(-0.25, 0.25, 0.022, 0.002, 0x506480);
        rect(-0.25, 0.5 * g.power - 0.25, 0.022, 0.004, 0xffff80);
        for x in [-0.125, 0., 0.125] {
            rect(x - 0.004, x + 0.004, 0.022, 0.006, 0x192641);
        }
    }
    pub fn build(g: &Golf, vr: bool) -> Self {
        let [ground, _, _, _sky] = COURSES[g.course].colors;
        let mut m = Self {
            vertices: Vec::with_capacity(if vr { 180000 } else { 40000 }),
            ball: 0..0,
            animals: 0..0,
            origin: Vec2::ZERO,
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            eye: g.eye,
            eye_height: 0.,
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            blink: ((BLINK - (g.hop - ARRIVAL).abs()) / (0.85 * BLINK)).clamp(0., 1.),
            marker_height: 0.,
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            sky: rgb(_sky),
        };
        if vr {
            for (min, max) in [
                (vec2(-120., -100.), vec2(-13.5, 120.)),
                (vec2(13.5, -100.), vec2(120., 120.)),
                (vec2(-13.5, -100.), vec2(13.5, -2.)),
                (vec2(-13.5, 46.), vec2(13.5, 120.)),
            ] {
                m.ground(min, max, ground);
            }
            for i in 0..40 {
                let angle = i as f32 * TAU / 40.;
                let p = vec2(0., 21.) + Vec2::from_angle(angle) * 40.;
                m.tower(p, 0., 7. + 4. * (angle * 13.).sin(), [6., 0.], ground, 6);
            }
            for y in [-2., 14., 30., 46.] {
                m.strip(vec2(-14., y), vec2(14., y), 1.12, 0.003, 0xb79e77)
            }
            for x in [-13.5, -4.5, 4.5, 13.5] {
                m.strip(vec2(x, -2.), vec2(x, 46.), 1.12, 0.004, 0xb79e77)
            }
        }
        for n in 0..9 {
            if !vr && n != g.n {
                continue;
            }
            if vr {
                m.origin = offset(n)
            }
            let other;
            let h = if g.phase == Phase::Choose || n != g.n {
                other = Hole::new(g.course, if g.phase == Phase::Choose { 0 } else { n });
                &other
            } else {
                &g.hole
            };
            if g.phase != Phase::Choose {
                let (x, y0, y1) = if vr {
                    (4.5, -2., 14.)
                } else {
                    (60., -60., 60.)
                };
                let mut y = y0;
                for (rows, u, cut) in cutouts(h) {
                    m.ground(vec2(-x, y), vec2(x, rows.start), ground);
                    m.ground(vec2(-x, rows.start), vec2(u - cut, rows.end), ground);
                    m.ground(vec2(u + cut, rows.start), vec2(x, rows.end), ground);
                    y = rows.end;
                }
                m.ground(vec2(-x, y), vec2(x, y1), ground);
            }
            m.green(g, h, n, vr);
            if !vr {
                // Group the trees and props into groves around the apron.
                let mut rng = fastrand::Rng::with_seed((g.course * 113 + n * 73 + 7) as u64);
                for side in [-1., 1.] {
                    for j in 0..5 {
                        let x = (j as f32 - 2.) * 1.41 + 0.34 * (rng.f32() - 0.5);
                        let y = if side < 0. { -0.78 } else { 12.68 } + 0.43 * (rng.f32() - 0.5);
                        let p = vec2(x, y);
                        if (j + n + usize::from(side > 0.)) % 2 == 1 {
                            for _ in 0..5 {
                                let q = p + vec2(rng.f32() - 0.5, 0.91 * (rng.f32() - 0.5));
                                m.rock(q, 0.14 + rng.f32() * 0.22, 0.34, 0x918975);
                                m.plant(q + vec2(0.24, 0.17), 0.19, 0xffcf46, g.time);
                            }
                            continue;
                        }
                        let start = m.vertices.len();
                        m.landmark(p, g);
                        let scale = 0.60 + rng.f32() * 0.39;
                        for v in &mut m.vertices[start..] {
                            let q = p.extend(0.) + (Vec3::from(v.p) - p.extend(0.)) * scale;
                            v.p = q.into()
                        }
                    }
                }
                if g.phase == Phase::Choose {
                    continue;
                }
                // Break up the open ground with low patches of rough and
                // clusters of the same landmarks as the far side of the green.
                for _ in 0..500 {
                    let p = vec2(rng.f32() * 16. - 11., rng.f32() * 24. - 6.);
                    if p.x.abs() < 3.6 && (-0.2..12.2).contains(&p.y) {
                        continue;
                    }
                    let size = 0.03 + 0.40 * rng.f32().powi(4);
                    let light = 0.89 + 0.22 * rng.f32();
                    let mut a = Vec2::X * size;
                    for i in 1..=6 {
                        let b = Vec2::from_angle(i as f32 * TAU / 6.) * size;
                        m.tri([p, p + a, p + b].map(|q| q.extend(0.002)), ground, light);
                        a = b;
                    }
                }
                for i in 0..6 {
                    let p = vec2(-6.1 - rng.f32() * 2.6, -1. + 3. * i as f32 + rng.f32());
                    m.landmark(p, g);
                    m.rock(p + vec2(0.72, 0.38), 0.34, 0.42, 0x918975);
                    m.plant(p + vec2(0.85, -0.18), 0.34, 0xffcf46, g.time);
                }
            }
            for x in [-3.8, 3.8] {
                for y in [0.4, 4.1, 8.2, 11.7] {
                    let jitter = (y * 87.0_f32 + x * 31. + n as f32).sin();
                    if matches!(g.hole.terrain,Terrain::Creek(c) if n==g.n && (c.y-y).abs()<1.45) {
                        continue;
                    }
                    let p = vec2(x, y + jitter * 0.85);
                    if jitter > -0.2 && (vr || x < 0.) {
                        let start = m.vertices.len();
                        m.landmark(p, g);
                        let base = (p + m.origin).extend(0.);
                        for v in &mut m.vertices[start..] {
                            v.p = (base + (Vec3::from(v.p) - base) * (0.64 + 0.41 * jitter)).into();
                        }
                    } else {
                        m.rock(p, 0.42, 0.62, 0x998d77);
                        m.plant(p - Vec2::Y * 0.48, 0.37, 0xffcc57, g.time);
                    }
                }
            }
        }
        if vr {
            if let Some(p) = g.teleport {
                m.origin = Vec2::ZERO;
                let marker_start = m.vertices.len();
                for i in 0..24 {
                    let unit = |j| Vec2::from_angle(j as f32 * TAU / 24.);
                    m.strip(
                        p + unit(i) * 0.31,
                        p + unit(i + 1) * 0.31,
                        0.07,
                        0.18,
                        0x45ffff,
                    );
                }
                m.tower(p, 0.18, 0.48, [0.08, 0.], 0xffffff, 8);
                for v in &mut m.vertices[marker_start..] {
                    v.p[2] += m.marker_height;
                }
            }
            // A sign above the current green reuses the score strip on the desktop mirror.
            let p = g.eye + vec2(0., 4.6);
            let scale = 0.54;
            let sign = |u: f32, v: f32| Vertex {
                p: [
                    p.x + (u - 0.4) * 11. * scale,
                    p.y,
                    1.48 + m.eye_height + (2.12 - v * 7.33) * scale,
                ],
                color: [-1., u, v],
            };
            let a = sign(0.063, 0.01);
            let b = sign(0.74, 0.01);
            let c = sign(0.74, 0.10);
            let d = sign(0.063, 0.10);
            m.vertices.extend([a, b, c, a, c, d]);
            if g.ready() {
                m.power_bar(g);
            }
        }
        m
    }
}
