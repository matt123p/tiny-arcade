//! Lift the existing artwork into the room. Sample the same print on the
//! tops and bevels so labels, patterns and the animated lighting line up.
use super::*;
#[path = "details.rs"]
mod details;
use crate::racing::{scenery::PENCIL, tracks::Location::*};
use std::f32::consts::TAU;

struct Prop<'a> {
    mesh: &'a mut Vec<WorldVertex>,
    size: Vec2,
    pos: Vec2,
    axis: Vec2,
}

impl Prop<'_> {
    // Each pair describes the relative radius and height in millimetres.
    fn layers(&mut self, outline: &[Vec2], profile: &[(f32, f32)]) {
        let vertex = |i: usize, (scale, height): (f32, f32), light: f32| {
            let point = self.pos + self.axis.rotate(outline[i] * scale);
            let uv = point / self.size;
            WorldVertex {
                p: point.extend(mm(height)).into(),
                color: [-light, uv.x, uv.y],
            }
        };
        for i in 0..outline.len() {
            let j = (i + 1) % outline.len();
            let edge = self.axis.rotate(outline[j] - outline[i]);
            let side = 0.68 + 0.18 * edge.normalize().dot(vec2(0.8, -0.6));
            for pair in profile.windows(2) {
                let light = side + ((pair[0].0 - pair[1].0) * 3.).clamp(-0.22, 0.22);
                let a = vertex(i, pair[0], light);
                let b = vertex(j, pair[0], light);
                let c = vertex(j, pair[1], light);
                let d = vertex(i, pair[1], light);
                self.mesh.extend([a, b, c, a, c, d]);
            }
            let top = *profile.last().unwrap();
            self.mesh.extend([
                vertex(i, (0., top.1), 1.),
                vertex(i, top, 1.),
                vertex(j, top, 1.),
            ]);
        }
    }

    fn block(&mut self, w: f32, h: f32, height: f32) {
        let half = vec2(w, h) * 0.5;
        let outline =
            [vec2(-1., -1.), vec2(1., -1.), vec2(1., 1.), vec2(-1., 1.)].map(|p| half * p);
        self.layers(&outline, &[(1., 0.), (1., height * 0.83), (0.92, height)]);
    }

    fn round(&mut self, r: f32, profile: &[(f32, f32)]) {
        let ring = std::array::from_fn::<_, 16, _>(|i| Vec2::from_angle(i as f32 * TAU / 16.) * r);
        self.layers(&ring, profile);
    }

    fn ball(&mut self, r: f32, shadow: [f32; 3]) {
        // Cover the printed disc outside the contact patch of the sphere.
        let radius = r * self.axis.length();
        let base = |a: f32| WorldVertex {
            p: (self.pos + Vec2::from_angle(a) * radius).extend(0.1).into(),
            color: shadow,
        };
        for i in 0..16 {
            let a = i as f32 * TAU / 16.;
            self.mesh.extend([
                WorldVertex {
                    p: self.pos.extend(0.1).into(),
                    color: shadow,
                },
                base(a),
                base(a + TAU / 16.),
            ]);
        }
        let h = radius * METRES * 1000.;
        self.round(
            r,
            &[
                (0.45, 0.),
                (0.87, h * 0.5),
                (1., h),
                (0.87, h * 1.5),
                (0.5, h * 1.87),
                (0.22, h * 1.98),
            ],
        );
    }

    fn at(&mut self, x: f32, y: f32) -> Prop<'_> {
        Prop {
            mesh: self.mesh,
            size: self.size,
            pos: self.pos + self.axis.rotate(vec2(x, y)),
            axis: self.axis,
        }
    }
    fn bar(&mut self, a: (f32, f32), b: (f32, f32), w: f32, h: f32) {
        let d = Vec2::from(b) - Vec2::from(a);
        let mid = Vec2::from(a) + d * 0.5;
        let mut bar = self.at(mid.x, mid.y);
        bar.axis = bar.axis.rotate(d.normalize());
        bar.block(d.length(), w, h);
    }
    fn dome(&mut self, r: f32, h: f32) {
        self.round(
            r,
            &[(1., 0.), (0.98, h * 0.35), (0.76, h * 0.82), (0.41, h)],
        );
    }
    fn star(&mut self, n: usize, r: f32, h: f32) {
        let pts: Vec<_> = (0..n * 2)
            .map(|i| {
                Vec2::from_angle(i as f32 * TAU / (n * 2) as f32)
                    * if i % 2 == 0 { r } else { r * 0.4 }
            })
            .collect();
        self.layers(&pts, &[(1., 0.), (0.86, h * 0.42), (0.31, h)]);
    }
    fn candy(&mut self, r: f32) {
        for side in [-1., 1.] {
            let x = side * r * 1.65;
            self.layers(
                &[vec2(0., 0.), vec2(x, -r * 0.7), vec2(x, r * 0.7)],
                &[(1., 0.), (0.98, 6.)],
            );
        }
        self.dome(r, 16.);
    }
    fn brick(&mut self, n: usize) {
        self.block(22. * n as f32, 44., 9.6);
        for i in 0..n {
            for y in [-11., 11.] {
                self.at((i as f32 - (n - 1) as f32 * 0.5) * 22., y)
                    .round(7., &[(1., 9.6), (1., 11.5)]);
            }
        }
    }
    fn pencil(&mut self) {
        self.layers(
            &[
                vec2(-39., -1.65),
                vec2(30., -1.65),
                vec2(40., 0.),
                vec2(30., 1.65),
                vec2(-39., 1.65),
            ],
            &[(1., 0.), (1., 5.5), (0.99, 7.5)],
        );
    }
}

pub(super) fn draw(mesh: &mut Vec<WorldVertex>, track: &Track, size: Vec2) {
    use crate::racing::scenery::props::{Item::*, placements};
    for (_, item, pos, axis) in placements(track.location) {
        let mut p = Prop {
            mesh,
            size,
            pos,
            axis,
        };
        match item {
            Pencil(_) => p.pencil(),
            Note(_) => p.block(60., 60., 1.),
            // Start the food at the height of the plate beneath it.
            Cookie => p.round(25., &[(1., 4.), (1., 11.), (0.85, 13.)]),
            Egg => {
                p.round(26., &[(1., 8.), (0.92, 11.)]);
                p.at(-3., 1.).dome(14., 19.);
            }
            Toast => p.block(49., 49., 20.),
            Brick(_, n) => p.brick(n),
            Die => p.block(47., 47., 16.),
            CueChalk => p.block(36., 36., 22.),
            Rock => p.ball(27., [0.04, 0.065, 0.15]),
            Single => p.round(31., &[(1., 0.), (1., 2.)]),
            Satellite => {
                p.block(74., 28., 5.);
                p.block(26., 36., 24.);
                p.dome(9., 29.);
            }
            Adapter => p.round(24., &[(1., 0.), (1., 6.)]),
            Tape(_) => p.block(67., 42., 12.),
            Ticket => p.block(72., 37., 0.5),
            Starfish => p.star(5, 34., 9.),
            Grass => p.star(7, 37., 29.),
            Square => {
                for (a, b) in [
                    ((-28., -22.), (-28., 22.)),
                    ((-28., 22.), (28., 22.)),
                    ((28., 22.), (-28., -22.)),
                ] {
                    p.bar(a, b, 8., 4.);
                }
            }
            Eraser => p.block(62., 27., 25.),
            Sweet(_) => p.candy(21.),
            Chocolate => p.block(62., 39., 9.),
            Doughnut(_) => p.round(
                29.,
                &[
                    (0.95, 4.),
                    (1., 11.),
                    (0.88, 19.),
                    (0.47, 19.),
                    (0.31, 13.),
                    (0.31, 4.1),
                ],
            ),
        }
    }
    details::landmarks(mesh, track, size);
    details::obstacles(mesh, track, size);
    if track.location == Desktop {
        let scale = track.location.scale();
        let mut p = Prop {
            mesh,
            size,
            pos: vec2(519., 467.) * scale,
            axis: Vec2::from_angle(-5f32.to_radians()) * (mm(18.) / 17.),
        };
        p.block(268., 116., 13.);
        for row in 0..5 {
            for col in 0..13 {
                if row == 4 && (4..9).contains(&col) {
                    continue;
                }
                let w = if row == 4 && col == 3 { 117. } else { 17. };
                p.at(col as f32 * 19.8 - 128. + w * 0.5, row as f32 * 21. - 45.)
                    .block(w, 16., 18.);
            }
        }
        p.pos = vec2(1004., 606.) * scale;
        p.axis = Vec2::from_angle(22f32.to_radians()) * (mm(145.) / 216.);
        p.block(194., 15., 16.);
        p.pos = vec2(707., 457.) * scale;
        p.axis = Vec2::from_angle(14f32.to_radians()) * (mm(110.) / 82.);
        let mouse = std::array::from_fn::<_, 16, _>(|i| {
            Vec2::from_angle(i as f32 * TAU / 16.) * vec2(26., 38.)
        });
        p.layers(&mouse, &[(1., 0.), (0.97, 15.), (0.8, 30.), (0.44, 36.)]);
        p.axis = Vec2::X * scale;
        p.pos = vec2(573.5, 315.) * scale;
        // Keep the monitor low enough to see the grid from the near rail.
        p.block(220., 111., 22.);
        p.pos = Vec2::ZERO;
        for edge in [(710., 455.), (742., 394.), (728., 348.), (671., 343.)].windows(2) {
            p.bar(edge[0], edge[1], 4., 4.);
        }
        p.pos = vec2(572., 382.) * scale;
        p.block(138., 22., 9.);
        for (x, y, angle, lift) in [(512., 532., -4f32, 0.), (1007., 671., 23., 6.)] {
            p.pos = vec2(x, y) * scale;
            p.axis = Vec2::from_angle(angle.to_radians()) * (mm(PENCIL) / 80.);
            let start = p.mesh.len();
            p.pencil();
            for v in &mut p.mesh[start..] {
                v.p[2] += mm(lift);
            }
        }
    }
}
