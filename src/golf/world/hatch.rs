use super::*;

pub(super) const HALF: f32 = 0.19;
const LENGTH: f32 = terrain::DY;

impl World {
    pub(super) fn hatch(&mut self, o: Obstacle, transit: Option<portal::Transit>, time: f32) {
        let p = o.center;
        let inlet = o.kind == Kind::Portal;
        let open = transit.map_or(f32::from(inlet), |t| t.opening(o.kind));
        let corners = [
            vec2(-HALF, -LENGTH),
            vec2(HALF, -LENGTH),
            vec2(HALF, LENGTH),
            vec2(-HALF, LENGTH),
        ];
        let edge = |i: usize| {
            let side = i / 8;
            corners[side % 4].lerp(corners[(side + 1) % 4], (i % 8) as f32 / 8.)
        };
        // Bevel the rectangular shaft into a glowing circular bezel.
        for i in 0..32 {
            let [a, b] = [edge(i), edge(i + 1)];
            let [u, v] = [a.normalize(), b.normalize()];
            let band = |r: f32, z: f32| [(p + u * r).extend(z), (p + v * r).extend(z)];
            let [outer, next] = band(o.r, 0.025);
            // Narrow the rim at the corners of a small outlet.
            let [rim, end] = [a, b].map(|q| {
                let radius = (o.r * 0.88).max(q.length());
                (p + q.normalize() * radius).extend(0.045)
            });
            let [left, right] = [a, b].map(|q| (p + q).extend(0.032));
            let [bottom, far] = [a, b].map(|q| (p + q).extend(-0.57));
            self.quad(
                [outer, next, end, rim],
                if i % 8 == 0 { 0xfff5c1 } else { o.kind.color() },
                1.,
            );
            self.quad([rim, end, right, left], 0x692f84, 0.85 + 0.15 * u.x);
            self.quad([left, right, far, bottom], 0x352659, 0.75 + 0.25 * u.y);
            self.tri([bottom, far, p.extend(-0.57)], 0x0c102a, 1.);
        }
        // Chase lights draw the eye into the open well.
        for i in 0..3 {
            let phase = (time * 1.6 + i as f32 / 3.).fract();
            let z = -0.09 - (if inlet { phase } else { 1. - phase }) * 0.44;
            for k in 0..4 {
                let [a, b] = [corners[k], corners[(k + 1) % 4]].map(|q| p + q * 0.97);
                self.quad(
                    [
                        a.extend(z),
                        b.extend(z),
                        b.extend(z - 0.027),
                        a.extend(z - 0.027),
                    ],
                    0xff76e9,
                    1. - 0.8 * phase,
                );
            }
        }

        // A full-sized plate slides under the turf. Its star, ribs and
        // leading edge all move with it and are clipped by the frame.
        let plate = p - Vec2::Y * (2. * LENGTH + 0.03) * open;
        self.block(
            plate.extend(-0.052),
            vec3(2. * HALF + 0.01, 2. * LENGTH + 0.01, 0.048),
            0x503662,
        );
        for y in [-0.22, -0.175, 0.175, 0.22] {
            let mid = plate + Vec2::Y * y;
            self.strip(
                mid - Vec2::X * HALF,
                mid + Vec2::X * HALF,
                0.025,
                -0.016,
                if y > 0.2 { 0xffca55 } else { 0x946ab2 },
            );
        }
        for i in 0..10 {
            let point = |j: usize| {
                let radius = if j.is_multiple_of(2) { 0.153 } else { 0.069 };
                (plate + Vec2::from_angle(j as f32 * TAU / 10.) * radius).extend(-0.013)
            };
            self.tri([plate.extend(-0.013), point(i), point(i + 1)], 0xfff3b6, 1.);
        }
    }
}
