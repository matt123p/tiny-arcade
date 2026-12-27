//! A tilted ribbon of solid track, viewed from a stationary seat.
//! Coordinates are metres, with +Y pointing away from the player and +Z up.
use super::*;
use crate::{model::tint, render::WorldVertex};
use glam::{Vec3, vec3};
use std::f32::consts::{FRAC_1_SQRT_2, PI, TAU};

const TILE: f32 = 0.116;
const UP: Vec3 = vec3(0., -0.6, 0.8);
const DOWN: Vec3 = vec3(0., -0.8, -0.6);
const ORIGIN: Vec3 = vec3(0., 1.45, -0.14);

fn plane(p: Vec2) -> Vec3 {
    let d = screen_direction(p) * FRAC_1_SQRT_2;
    (Vec3::X * d.x + DOWN * d.y) * TILE
}

struct Mesh(Vec<WorldVertex>);
impl Mesh {
    fn face(&mut self, points: [Vec3; 4], color: u32, light: f32) {
        let [r, g, b, _] = tint(color, light, 0.);
        self.0.extend([0, 1, 2, 0, 2, 3].map(|i| WorldVertex {
            p: points[i].to_array(),
            color: [r, g, b],
        }));
    }
    fn square(&mut self, p: Vec3, size: f32, color: u32) {
        let x = plane(Vec2::X) * size * 0.5;
        let y = plane(Vec2::Y) * size * 0.5;
        self.face([p - x - y, p + x - y, p + x + y, p - x + y], color, 1.);
    }
    fn line(&mut self, a: Vec3, b: Vec3, width: f32, color: u32) {
        let side = (b - a).cross(UP).normalize() * width * 0.5;
        self.face([a - side, b - side, b + side, a + side], color, 1.);
    }
    fn ball(&mut self, center: Vec3, radius: f32, angle: f32, enemy: bool) {
        let sun = vec3(-0.45, -0.55, 0.85).normalize();
        let half = (sun - center.normalize()).normalize();
        let axis = Vec3::X * angle.cos() + UP * angle.sin();
        let vertex = |i: usize, j: usize| {
            let (s, c) = (i as f32 * TAU / 24.).sin_cos();
            let (h, r) = ((j as f32 / 14. - 0.5) * PI).sin_cos();
            let n = vec3(c * r, s * r, h);
            let light = 0.38 + 0.66 * n.dot(sun).max(0.);
            let shine = n.dot(half).max(0.).powi(48);
            let col = if n.dot(axis).abs() > 0.94 {
                0xe3ffff
            } else if enemy {
                0xff3353
            } else {
                0x099eff
            };
            let [r, g, b, _] = tint(col, light, shine);
            WorldVertex {
                p: (center + n * radius).to_array(),
                color: [r, g, b],
            }
        };
        for j in 0..14 {
            let mut a = vertex(0, j);
            let mut b = vertex(0, j + 1);
            for i in 1..=24 {
                let c = vertex(i, j);
                let d = vertex(i, j + 1);
                self.0.extend([a, b, c, c, b, d]);
                (a, b) = (c, d);
            }
        }
    }
    fn clock(&mut self, p: Vec3) {
        for i in 0..24 {
            let rim = |j| {
                let (s, c) = (j as f32 * TAU / 24.).sin_cos();
                (Vec3::X * c + DOWN * s) * 0.032
            };
            let (a, b) = (rim(i), rim(i + 1));
            self.face(
                [p + a, p + b, p + b - UP * 0.012, p + a - UP * 0.012],
                0xcb752e,
                1.,
            );
            self.face([p, p + a, p + b, p], GOLD, 1.);
            let q = p + UP * 0.001;
            self.face([q, q + a * 0.73, q + b * 0.73, q], 0xfff4bf, 1.);
        }
        let q = p + UP * 0.002;
        self.line(q, q - DOWN * 0.018, 0.005, 0x652343);
        self.line(q, q + Vec3::X * 0.013, 0.005, 0x652343);
    }
}

impl Race {
    pub(in crate::cabinets) fn mesh(&self, t: f32, hit: Option<Impact<Vec2>>) -> Vec<WorldVertex> {
        let mut mesh = Mesh(Vec::with_capacity(18000));
        let at = |p| ORIGIN + plane(p - self.pos);
        let visible = |p: Vec2| p.distance(self.pos) < 1.4 / TILE;
        let end = *self.turns.last().unwrap();
        for tile in self.tiles.iter().filter(|tile| visible(tile.p)) {
            let p = at(tile.p);
            let top = p + UP * 0.001;
            let finish = tile.p == end;
            mesh.square(p, 1., 0x183152);
            mesh.square(
                top,
                0.96,
                if finish {
                    GOLD
                } else if tile.ice {
                    0x94e3fa
                } else {
                    self.course.color
                },
            );
            for d in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                if self.tiles.iter().any(|other| other.p == tile.p + d) {
                    continue;
                }
                let a = p + plane((d - d.perp()) * 0.5);
                let b = p + plane((d + d.perp()) * 0.5);
                let base = UP * 0.087;
                mesh.face(
                    [a, b, b - base, a - base],
                    self.course.color,
                    if d.x == 0. { 0.45 } else { 0.29 },
                );
                mesh.line(
                    a + UP * 0.002,
                    b + UP * 0.002,
                    0.008,
                    if finish { GOLD } else { MINT },
                );
                let inset = plane(d) * 0.008;
                mesh.face(
                    [
                        a + inset - base * 0.7,
                        b + inset - base * 0.7,
                        b + inset - base * 0.78,
                        a + inset - base * 0.78,
                    ],
                    MINT,
                    0.65,
                );
            }
            let q = p + UP * 0.003;
            if finish {
                for x in -2..=2 {
                    for y in -2..=2 {
                        mesh.square(
                            q + plane(vec2(x as f32, y as f32) * 0.2),
                            0.2,
                            if (x + y) % 2 == 0 { 0xffffff } else { 0x13112e },
                        );
                    }
                }
            } else if let Some(dir) = tile.arrow {
                for sign in [-1., 1.] {
                    mesh.line(
                        q + plane(dir * 0.18),
                        q + plane(dir.perp() * sign * 0.24 - dir * 0.14),
                        0.008,
                        if tile.ice { 0x327aaf } else { 0xb3ffff },
                    );
                }
            }
        }
        for &p in &self.clocks {
            if visible(p) {
                mesh.clock(at(p) + UP * (0.043 + 0.006 * (t * 4.).sin()));
            }
        }
        for &patrol in &self.guards {
            let (mid, axis) = patrol;
            if !visible(mid) {
                continue;
            }
            let p = at(mid) + UP * 0.004;
            mesh.line(p - plane(axis), p + plane(axis), 0.004, 0xff5b62);
            let center = at(self.guard(patrol));
            mesh.square(center + UP * 0.005, 0.41, 0x391d42);
            mesh.ball(center + UP * 0.032, 0.03, t * 5., true);
        }
        let u = hit.map_or(0., |h| h.progress);
        if hit.is_none() {
            mesh.square(ORIGIN + UP * 0.005, 0.46, 0x17264c);
        }
        if u < 0.99 {
            mesh.ball(
                ORIGIN + UP * 0.036 - Vec3::Z * u * u * 0.65,
                0.034,
                self.spin,
                false,
            );
        }
        mesh.0
    }
}
