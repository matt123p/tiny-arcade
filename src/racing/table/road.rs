use super::*;
use crate::racing::race::{GAP_END, GAP_START, WIDTH};

// Follow both collision boundaries with continuous bevelled rails. Smooth
// the tangent across spline joints so neighbouring cross sections meet.
pub(super) fn rails(mesh: &mut Vec<WorldVertex>, track: &Track) {
    let count = (track.length / 14.).ceil() as usize;
    let step = track.length / count as f32;
    for side in [-1., 1.] {
        let section = |s: f32| {
            let center = track.sample(s).0;
            let normal = (track.sample(s + 7.).0 - track.sample(s - 7.).0)
                .normalize()
                .perp()
                * side;
            [
                (0., 0.),
                (0., 9.),
                (1.5, 11.),
                (6., 11.),
                (8., 8.),
                (8., 0.),
            ]
            .map(|(x, z)| (center + normal * (WIDTH + x)).extend(z))
        };
        let mut a = section(0.);
        for i in 1..=count {
            let s = i as f32 * step;
            let b = section(s);
            if !track
                .ramps
                .iter()
                .any(|r| s > r.s + GAP_START && s - step < r.s + GAP_END)
            {
                let stripe = if (i / 3) % 2 == 0 { 0xff4936 } else { 0xfff3ce };
                for (j, rgb) in [0x263656, stripe, stripe, 0xdbc4a2, 0x2b3650]
                    .into_iter()
                    .enumerate()
                {
                    let [r, g, b0, _] = crate::model::tint(rgb, if j == 1 { 0.77 } else { 1. }, 0.);
                    mesh.extend([a[j], b[j], b[j + 1], a[j], b[j + 1], a[j + 1]].map(|p| {
                        WorldVertex {
                            p: p.into(),
                            color: [r, g, b0],
                        }
                    }));
                }
            }
            a = b;
        }
    }
}
