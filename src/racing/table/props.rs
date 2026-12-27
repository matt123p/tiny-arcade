//! Lift the existing artwork into the room. Sample the same print on the
//! tops and bevels so labels, patterns and the animated lighting line up.
use super::*;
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
    for prop in &track.props {
        let (i, pos, axis) = prop.placement();
        let mut p = Prop {
            mesh,
            size,
            pos,
            axis,
        };
        match (track.location, i) {
            (Desktop, 0 | 1) | (Blackboard, 0) => p.pencil(),
            (Desktop, 3 | 4) => p.block(43., 43., 10.),
            (Dining, 0) => p.round(25., &[(1., 0.), (1., 7.), (0.85, 9.)]),
            (Dining, 2) => p.block(49., 49., 12.),
            (Dining, 3 | 4) => p.round(24., &[(0.89, 0.), (1., 77.), (0.89, 79.)]),
            (Bedroom, 0..=2) => p.block(if i == 0 { 65. } else { 43. }, 43., 9.6),
            (Bedroom, _) => p.block(47., 47., 16.),
            (Snooker, 4) => p.block(36., 36., 22.),
            (Snooker, _) => p.ball(24., [0.035, 0.24, 0.18]),
            (Space, 0..=2) => p.ball(if i == 2 { 27. } else { 24. }, [0.04, 0.065, 0.15]),
            (Vinyl, 0) => p.round(31., &[(1., 0.), (1., 2.)]),
            (Vinyl, 2) => p.block(37., 58., 30.),
            (Vinyl, 3 | 4) => p.block(67., 42., 12.),
            (Backseat, 0 | 1) => p.block(44., 56., 25.),
            (Backseat, 3 | 4) => p.round(26., &[(1., 0.), (1., 10.)]),
            (Beach, 0 | 1) => p.round(31., &[(1., 0.), (0.12, 23.)]),
            (Blackboard, 3) => p.block(62., 27., 25.),
            (Candy, 0 | 1) => p.round(21., &[(1., 0.), (1., 7.), (0.7, 16.)]),
            (Candy, 2) => p.block(62., 39., 9.),
            _ => {}
        }
    }
    if track.location == Desktop {
        let scale = track.location.scale();
        let mut p = Prop {
            mesh,
            size,
            pos: vec2(519., 467.) * scale,
            axis: Vec2::from_angle(-5f32.to_radians()) * (mm(18.) / 17.),
        };
        p.block(268., 116., 18.);
        p.pos = vec2(707., 457.) * scale;
        p.axis = Vec2::from_angle(14f32.to_radians()) * (mm(110.) / 82.);
        let mouse = std::array::from_fn::<_, 16, _>(|i| {
            Vec2::from_angle(i as f32 * TAU / 16.) * vec2(26., 38.)
        });
        p.layers(&mouse, &[(1., 0.), (0.97, 15.), (0.8, 30.), (0.44, 36.)]);
        p.axis = Vec2::X * scale;
        p.pos = vec2(573.5, 315.) * scale;
        p.block(220., 111., 22.);
        p.pos = vec2(572., 382.) * scale;
        p.block(138., 22., 9.);
        for (x, y, angle) in [(512., 532., -4f32), (1007., 671., 23.)] {
            p.pos = vec2(x, y) * scale;
            p.axis = Vec2::from_angle(angle.to_radians()) * (mm(PENCIL) / 80.);
            p.pencil();
        }
    }
}
