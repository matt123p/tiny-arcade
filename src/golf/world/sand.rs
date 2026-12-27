// Raked sand and ball tracks share a surface. All coordinates here are
// local to the hole. Apply the course offset here and the slope in World::green.
use super::*;

#[derive(Clone, Copy, Default)]
struct Sample {
    p: Vec3,
    color: Vec3,
}

impl Sample {
    fn new(p: Vec2, marks: &[Vec2]) -> Self {
        // Shallow curved ripples with small, fixed variations in the grains.
        let grain = ((p.x * 137. + p.y * 239.).sin() * 4375.5).fract().abs();
        let rake = (p.x * 26. + p.y * 12. + 1.65 * (p.y * 3.5 + p.x).sin()).sin();
        let mut z = 0.028 + 0.005 * rake + 0.005 * (grain - 0.5);
        let mut light = 0.97 + 0.13 * (grain - 0.5) + 0.035 * rake;
        if !marks.is_empty() {
            // Compact a rounded furrow and push a little loose sand up
            // along either side. Crossing an old track never deepens it.
            let d = marks
                .iter()
                .map(|q| p.distance_squared(*q))
                .fold(R * R, f32::min)
                .sqrt()
                / R;
            let groove = (1. - (d / 0.62).powi(2)).max(0.);
            let edge = (1. - ((d - 0.74) / 0.26).powi(2)).max(0.);
            z += (0.014 - z) * groove + 0.006 * edge;
            light += 0.12 * edge - 0.39 * groove;
        }
        Self {
            p: p.extend(z),
            color: Vec3::from(rgb(Kind::Sand.color())) * light,
        }
    }
}

impl World {
    fn sand_face(&mut self, a: Sample, b: Sample, c: Sample) {
        let normal = (b.p - a.p).cross(c.p - a.p).normalize_or_zero();
        let light = 1. - normal.z.signum() * normal.truncate().dot(vec2(0.53, 0.36));
        self.vertices.extend([a, b, c].map(|s| Vertex {
            p: (s.p + self.origin.extend(0.)).into(),
            color: (s.color * light).into(),
        }));
    }

    // A row is a horizontal span. Use the same subdivisions at both ends
    // of each strip so neighbouring strips meet even on curved banks.
    fn sand_patch<const WIDTH: usize>(
        &mut self,
        g: &Golf,
        n: usize,
        rows: usize,
        span: impl Fn(f32) -> [Vec2; 2],
    ) {
        // Keep the full grid on the current hole. The eight other VR
        // greens need only coarse relief and never inherit its tracks.
        let active = n == g.n && g.phase != Phase::Choose;
        let step = if active { 1 } else { 5 };
        let cols = (WIDTH - 1) / step;
        let rows = (rows / step).max(1);
        let mut previous = [Sample::default(); WIDTH];
        let mut nearby = Vec::new();
        for i in 0..=rows {
            let [a, b] = span(i as f32 / rows as f32);
            nearby.clear();
            if active {
                nearby.extend(g.sand_track.iter().copied().filter(|q| {
                    (q.y - a.y).abs() < R && q.x >= a.x.min(b.x) - R && q.x <= a.x.max(b.x) + R
                }));
            }
            let mut left = Sample::new(a, &nearby);
            for j in 0..cols {
                let t = (j + 1) as f32 / cols as f32;
                let right = Sample::new(a.lerp(b, t), &nearby);
                if i > 0 {
                    self.sand_face(previous[j], previous[j + 1], left);
                    self.sand_face(left, previous[j + 1], right);
                }
                previous[j] = left;
                left = right;
            }
            previous[cols] = left;
        }
    }

    pub(super) fn sand_strip(&mut self, g: &Golf, n: usize, [a, b]: [Vec2; 2], [d, c]: [Vec2; 2]) {
        self.sand_patch::<51>(g, n, 6, |t| [a.lerp(d, t), b.lerp(c, t)]);
    }

    pub(super) fn sand_disk(&mut self, g: &Golf, n: usize, center: Vec2, r: f32) {
        self.sand_patch::<31>(g, n, 30, |t| {
            let (s, c) = (t * std::f32::consts::PI).sin_cos();
            [center + vec2(-s, -c) * r, center + vec2(s, -c) * r]
        });
    }
}
