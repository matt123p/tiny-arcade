//! Mugs, paint tins and tumblers. Local Z runs from base to open rim.
//! On their sides, the mouth points back down the stream onto the road.
use super::*;
use crate::racing::{
    hazards::{Kind, Surface},
    tracks::Location,
};
use std::f32::consts::TAU;

struct Vessel<'a> {
    mesh: &'a mut Vec<WorldVertex>,
    center: Vec3,
    axes: Mat3,
}
impl Vessel<'_> {
    fn face(&mut self, points: [Vec3; 4], rgb: u32) {
        let [a, b, c, d] = points.map(|p| self.center + self.axes * p);
        let n = (c - a).cross(d - b).normalize_or_zero();
        let light = n.dot(vec3(-0.46, 0.57, 0.68)).max(0.);
        let [r, g, b0, _] = crate::model::tint(rgb, 0.62 + 0.46 * light, 0.23 * light.powi(10));
        self.mesh.extend([a, b, c, a, c, d].map(|p| WorldVertex {
            p: p.into(),
            color: [r, g, b0],
        }));
    }
    fn shell(&mut self, [r, base, h]: [f32; 3], [color, rim, liquid]: [u32; 3], upright: bool) {
        let profile = [
            (0., 0., color),
            (base, 0., color),
            (r, h - 4., color),
            (r + 1., h - 2., rim),
            (r, h, rim),
            (r - 3., h, rim),
            (r - 4., h - 3., rim),
            (base - 4., 4., color),
            (0., 4., color),
        ];
        for i in 0..28 {
            let dir = |j| Vec2::from_angle(j as f32 * TAU / 28.);
            let a = dir(i);
            let b = dir(i + 1);
            for pair in profile.windows(2) {
                let [(x, z, _), (y, w, tint)] = [pair[0], pair[1]];
                self.face(
                    [
                        (a * x).extend(z),
                        (b * x).extend(z),
                        (b * y).extend(w),
                        (a * y).extend(w),
                    ],
                    tint,
                );
            }
            if upright {
                let z = h - 9.;
                self.face(
                    [
                        (a * (r - 4.)).extend(z),
                        (b * (r - 4.)).extend(z),
                        (b * (r - 7.)).extend(z),
                        (a * (r - 7.)).extend(z),
                    ],
                    0xd88f51,
                );
                self.face(
                    [
                        (a * (r - 7.)).extend(z),
                        (b * (r - 7.)).extend(z),
                        Vec3::Z * z,
                        Vec3::Z * z,
                    ],
                    liquid,
                );
            }
        }
        if !upright {
            // A shallow, level pool remains along the bottom of the cup.
            self.face(
                [
                    vec3(-13., -r + 8., h),
                    vec3(13., -r + 8., h),
                    vec3(9., -r + 8., 5.),
                    vec3(-9., -r + 8., 5.),
                ],
                liquid,
            );
        }
    }
    fn handle(&mut self, r: f32, h: f32, color: u32) {
        let point = |i, j| {
            let (s, c) = (i as f32 * TAU / 32.).sin_cos();
            let (u, v) = (j as f32 * TAU / 8.).sin_cos();
            vec3(
                r - 4. + (21. + 5. * v) * s,
                5. * u,
                h * 0.51 + (22. + 5. * v) * c,
            )
        };
        for i in 0..16 {
            for j in 0..8 {
                self.face(
                    [
                        point(i, j),
                        point(i + 1, j),
                        point(i + 1, j + 1),
                        point(i, j + 1),
                    ],
                    color,
                );
            }
        }
    }
}

pub(super) fn draw(mesh: &mut Vec<WorldVertex>, track: &Track) {
    if track.location == Location::Dining {
        let mut mug = |p: Vec2, angle, color| {
            // A darkened copy of the cloth anchors the base to the table.
            let size = vec2(1200., 800.) * track.location.scale();
            let center = p + vec2(12., -13.);
            let shadow = |d: Vec2| {
                let point = center + d * mm(41.);
                let uv = point / size;
                WorldVertex {
                    p: point.extend(0.16).into(),
                    color: [-0.74, uv.x, uv.y],
                }
            };
            for i in 0..20 {
                let edge = |k| shadow(Vec2::from_angle(k as f32 * TAU / 20.));
                mesh.extend([shadow(Vec2::ZERO), edge(i), edge(i + 1)]);
            }
            let mut v = Vessel {
                mesh,
                center: p.extend(0.),
                axes: Mat3::from_rotation_z(angle) * mm(1.),
            };
            v.shell([39., 36., 79.], [color, 0xfffae6, 0x622c1f], true);
            v.handle(39., 79., color);
        };
        mug(vec2(770., 344.) * track.location.scale(), 0., 0xfff4de);
        for prop in &track.props {
            let (i, p, dir) = prop.placement();
            if i >= 3 {
                mug(p, dir.to_angle(), if i == 3 { 0x63d69d } else { 0xd689ff });
            }
        }
    }
    for hazard in &track.hazards {
        let (radius, base, height, color, rim, liquid, handle) = match hazard.kind {
            Kind::Area(Surface::Water) => (32., 25., 72., 0x80cee5, 0xddffff, 0x1198d9, false),
            Kind::Area(Surface::Coffee) => (39., 36., 79., 0xffedcf, 0xffffff, 0x824224, true),
            Kind::Area(Surface::Paint(rgb)) => (34., 34., 71., rgb, 0xb8cadc, rgb, false),
            _ => continue,
        };
        let dir = hazard.dir;
        let lip = hazard.pos + dir * 74.;
        let mut v = Vessel {
            mesh,
            center: (lip + dir * mm(height)).extend(mm(radius)),
            axes: Mat3::from_cols((-dir.perp()).extend(0.), Vec3::Z, (-dir).extend(0.)) * mm(1.),
        };
        v.shell([radius, base, height], [color, rim, liquid], false);
        if handle {
            v.handle(radius, height, color);
        }
        // The spill runs out of the lower lip, over the kerb and onto the road.
        let point = |x: f32, y: f32, z: f32| (hazard.pos + dir * x + dir.perp() * y).extend(z);
        for [(x, z, w), (u, t, b)] in [
            (27., 1., 8.),
            (38., 12., 6.),
            (56., 12., 6.),
            (66., 3., 8.),
            (76., mm(8.), mm(13.)),
        ]
        .windows(2)
        .map(|p| [p[0], p[1]])
        {
            let mut stream = Vessel {
                mesh,
                center: Vec3::ZERO,
                axes: Mat3::IDENTITY,
            };
            stream.face(
                [
                    point(x, -w, z),
                    point(u, -b, t),
                    point(u, b, t),
                    point(x, w, z),
                ],
                liquid,
            );
            for side in [-1., 1.] {
                stream.face(
                    [
                        point(x, w * side, 0.),
                        point(u, b * side, 0.),
                        point(u, b * side, t),
                        point(x, w * side, z),
                    ],
                    liquid,
                );
            }
        }
    }
}
