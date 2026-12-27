use super::*;
use crate::racing::{
    hazards::{Kind, Surface},
    race::GAP_CENTER,
    tracks::Obstacle,
    trails::{POCKET_X, POCKET_Y, SPEAKERS},
};

// The large set pieces use the same centres, rotations and physical scales
// as the illustration. Their tops pick up the clock, record and lamp animation.
pub(super) fn landmarks(mesh: &mut Vec<WorldVertex>, track: &Track, size: Vec2) {
    let scale = track.location.scale();
    let mut p = Prop {
        mesh,
        size,
        pos: Vec2::ZERO,
        axis: Vec2::X,
    };
    let place = |p: &mut Prop, x, y, a: f32, k| {
        p.pos = vec2(x, y) * scale;
        p.axis = Vec2::from_angle(a.to_radians()) * k;
    };
    match track.location {
        Desktop => {}
        Dining => {
            place(&mut p, 486., 350., -9., mm(250.) / 178.);
            p.at(-4., -6.).block(300., 170., 2.);
            for x in [-115., 108.] {
                p.at(x, 9.).block(13., 103., 6.);
            }
            for dx in [-10., -3., 4., 10.] {
                p.at(-115. + dx, -48.).block(4., 30., 6.);
            }
            p.at(0., -4.)
                .round(89., &[(0.72, 2.), (1., 15.), (0.88, 15.), (0.72, 8.)]);
            p.at(0., -12.).layers(
                &[vec2(-55., -29.), vec2(41., -40.), vec2(14., 67.)],
                &[(1., 9.), (1., 18.)],
            );
            for (x, y) in [
                (590., 655.),
                (527., 688.),
                (648., 695.),
                (76., 143.),
                (1123., 686.),
            ] {
                place(&mut p, x, y, 0., mm(55.) / 58.);
                p.dome(29., 9.);
            }
            // A saucer covers the entire top-down cup including its handle.
            place(&mut p, 770., 344., 0., mm(78.) / 116.);
            let start = p.mesh.len();
            p.round(83., &[(0.87, 0.), (1., 4.), (0.91, 5.), (0.78, 2.)]);
            for v in &mut p.mesh[start..] {
                v.color = if v.p[2] > mm(3.) {
                    [0.18, 0.53, 0.58]
                } else {
                    [0.93, 0.90, 0.78]
                };
            }
        }
        Bedroom => {
            place(&mut p, 630., 635., 12., scale);
            p.at(-6., 18.).block(236., 286., 14.);
            p.at(-8., -64.).block(194., 99., 34.);
            p.at(-6., 71.).block(236., 194., 25.);
            place(&mut p, 314., 417., -16., scale);
            for x in [-49., 49.] {
                for y in [-98., -1., 54.] {
                    p.at(x, y).dome(30., 46.);
                }
            }
            p.at(0., 12.).dome(56., 72.);
            p.at(0., -60.).dome(65., 94.);
            p.at(0., -44.).dome(27., 106.);
            for (x, y, a, n) in [
                (402., 515., 22., 3),
                (902., 508., -22., 4),
                (73., 696., 14., 3),
                (1138., 152., 29., 4),
            ] {
                place(&mut p, x, y, a, mm(8.) / 22.);
                p.brick(n);
            }
            place(&mut p, 900., 356., 0., mm(120.) / 134.);
            for x in [-42., 42.] {
                p.at(x, -45.).dome(26., 29.);
                p.bar((0., 5.), (x, 66.), 13., 12.);
            }
            p.round(67., &[(1., 0.), (1., 32.), (0.91, 37.)]);
        }
        Snooker => {
            for x in POCKET_X {
                for y in POCKET_Y {
                    place(&mut p, x, y, 0., scale);
                    p.round(32., &[(1., 0.), (1., 7.), (0.81, 7.), (0.81, 0.1)]);
                }
            }
            let diameter = mm(52.5) / scale;
            let mut ball = |x, y| {
                place(&mut p, x, y, 0., mm(52.5) / 38.);
                p.ball(19., [0.04, 0.22, 0.15]);
            };
            for i in 0..5 {
                for j in 0..=i {
                    ball(
                        652. + diameter * 0.87 * i as f32,
                        398. + diameter * (j as f32 - i as f32 * 0.5),
                    );
                }
            }
            for (x, y) in [
                (390., 310.),
                (390., 415.),
                (410., 500.),
                (500., 364.),
                (551., 415.),
                (609., 398.),
                (901., 330.),
            ] {
                ball(x, y);
            }
            place(&mut p, 597., 268., -3., mm(1220.) / 285.);
            p.layers(
                &[
                    vec2(-151., -2.),
                    vec2(134., -1.),
                    vec2(134., 0.1),
                    vec2(-151., 0.5),
                ],
                &[(1., 0.), (1., 9.), (0.9, 12.)],
            );
        }
        Vinyl => {
            for x in SPEAKERS {
                place(&mut p, x, 483., 0., scale);
                p.at(0., -40.).block(120., 180., 43.);
                for (y, r) in [(0., 43.), (-81., 32.)] {
                    p.at(0., y)
                        .round(r, &[(1., 43.), (1., 49.), (0.5, 45.), (0.31, 51.)]);
                }
            }
            place(&mut p, 573., 471., 0., mm(305.) / 222.);
            p.at(28., 4.).block(315., 177., 19.);
            p.round(111., &[(1., 19.), (1., 24.)]);
            p.at(146., -52.).dome(17., 35.);
            p.bar((146., -52.), (115., 33.), 9., 32.);
            p.bar((115., 33.), (73., 44.), 9., 32.);
            p.at(74., 42.).block(32., 20., 35.);
        }
        Backseat => {
            for (x, y, a) in [(449., 379., 18.), (896., 464., -26.)] {
                place(&mut p, x, y, a, mm(62.) / 112.);
                p.at(0., -33.).block(90., 98., 5.);
                p.at(0., 51.).block(112., 120., 24.);
                p.at(0., 26.).block(82., 51., 28.);
            }
            place(&mut p, 614., 361., -12., scale);
            for i in 0..3 {
                p.at(-67. + i as f32 * 64., 3.)
                    .block(64., 168., if i == 1 { 5. } else { 3. });
            }
            place(&mut p, 938., 216., 13., mm(145.) / 180.);
            p.at(0., -26.).block(180., 11., 12.);
            for x in [-45., 45.] {
                p.at(x, 3.).block(80., 69., 10.);
            }
        }
        Beach => {
            place(&mut p, 740., 394., 16., scale);
            p.at(-6., -10.).block(180., 210., 3.);
            place(&mut p, 548., 366., 0., scale);
            let rim = std::array::from_fn::<_, 24, _>(|i| {
                Vec2::from_angle(i as f32 * TAU / 24.) * if i % 2 == 0 { 120. } else { 112. }
            });
            p.layers(&rim, &[(1., 0.), (1., 16.), (0.6, 58.), (0.1, 83.)]);
            for (x, y) in [
                (863., 327.),
                (73., 130.),
                (1061., 661.),
                (936., 585.),
                (314., 295.),
            ] {
                place(&mut p, x, y, (x * 0.04).to_degrees(), mm(29.));
                p.star(5, 1., 8.);
            }
        }
        Blackboard => {
            for (x, y, a) in [(584., 593., 17.), (628., 631., 15.), (530., 673., -16.)] {
                place(&mut p, x, y, a, mm(1.));
                p.block(80., 10., 10.);
            }
            place(&mut p, 909., 413., 83., mm(PENCIL) / 80.);
            p.pencil();
        }
        Candy => {
            for (i, (x, y)) in crate::racing::scenery::SWEETS.into_iter().enumerate() {
                place(&mut p, x, y, i as f32 * 41. + 13., mm(55.) / 160.);
                p.candy(51.);
            }
        }
        Space => {
            place(&mut p, 512., 333., -19., scale);
            p.dome(88., 95.);
            let ring = std::array::from_fn::<_, 32, _>(|i| {
                Vec2::from_angle(i as f32 * TAU / 32.) * vec2(147., 25.)
            });
            p.layers(&ring, &[(1., 50.), (1., 54.), (0.9, 54.), (0.9, 50.)]);
            for (x, y, r) in [
                (804., 449., 43.),
                (547., 662., 62.),
                (88., 690., 39.),
                (1060., 162., 30.),
            ] {
                place(&mut p, x, y, 0., scale);
                p.ball(r, [0.04, 0.065, 0.15]);
            }
            place(&mut p, 346., 441., 33., scale);
            p.at(0., -6.).block(48., 77., 31.);
            p.at(0., -9.).dome(16., 37.);
            p.at(0., -45.).layers(
                &[vec2(-23., 13.), vec2(0., -22.), vec2(23., 13.)],
                &[(1., 0.), (1., 20.)],
            );
            for d in [-1., 1.] {
                p.bar((d * 16., -5.), (d * 44., 34.), 15., 12.);
            }
        }
    }
}

impl Prop<'_> {
    // Follow the same curved crest as the sand artwork. The original print
    // supplies grit, moon dust, ripple colours and tyre marks in world UVs.
    fn bank(&mut self, dune: bool) {
        let point = |i, j| {
            let x = i as f32 * 8. - 40.;
            let y = j as f32 * 6. - 48.;
            let edge = ((x + 39. - 0.012 * y * y).min(43. - y.abs()) / 18.).clamp(0., 1.)
                * ((112. - x) / 50.).clamp(0., 1.);
            let crest = y - 0.004 * (x - 18.).powi(2) + 2.5 * (x * 0.078).sin() + 2.;
            let h = if dune {
                8. * (1. - crest.abs() / 30.).max(0.)
            } else {
                0.7
            };
            let p = self.pos + self.axis.rotate(vec2(x, y));
            let uv = p / self.size;
            WorldVertex {
                p: p.extend(edge * (h + 0.6 + 0.5 * (x * 0.2 + y * 0.3).sin()))
                    .into(),
                color: [-1., uv.x, uv.y],
            }
        };
        for i in 0..19 {
            for j in 0..16 {
                let [a, b, c, d] = [
                    point(i, j),
                    point(i + 1, j),
                    point(i + 1, j + 1),
                    point(i, j + 1),
                ];
                if [a, b, c, d].iter().any(|v| v.p[2] > 0.) {
                    self.mesh.extend([a, b, c, a, c, d]);
                }
            }
        }
    }
    fn liquid(&mut self) {
        let point = |x, y, z| {
            let p = self.pos + self.axis.rotate(vec2(x, y));
            let uv = p / self.size;
            WorldVertex {
                p: p.extend(z).into(),
                color: [-3., uv.x, uv.y],
            }
        };
        for edge in crate::racing::hazards::spill_outline().windows(2) {
            let [(x, y), (u, v)] = [edge[0], edge[1]];
            // Collapse the tail at the kerb. Beyond that point the stream
            // rises over the rail and is modelled with the vessel.
            let (x, u) = (x.min(43.), u.min(43.));
            let a = point(x, y, 0.14);
            let b = point(u, v, 0.14);
            let c = point(u * 0.92, v * 0.92, 0.85);
            let d = point(x * 0.92, y * 0.92, 0.85);
            self.mesh
                .extend([a, b, c, a, c, d, d, c, point(0., 0., 0.85)]);
        }
    }
}

pub(super) fn obstacles(mesh: &mut Vec<WorldVertex>, track: &Track, size: Vec2) {
    for pad in &track.pads {
        Prop {
            mesh,
            size,
            pos: pad.center,
            axis: pad.dir,
        }
        .round(19., &[(1., 0.), (0.9, 1.4)]);
    }
    for item in &track.hazards {
        let mut p = Prop {
            mesh,
            size,
            pos: item.pos,
            axis: item.dir,
        };
        match item.kind {
            Kind::Hole => p.round(26., &[(1., 0.), (1., 2.), (0.77, 2.), (0.77, 0.1)]),
            Kind::Bumper => p.dome(22., 15.),
            Kind::Boost => p.block(60., 44., 1.4),
            Kind::Area(Surface::Dune | Surface::Sand) => {
                p.bank(item.kind == Kind::Area(Surface::Dune))
            }
            Kind::Area(Surface::Chalk) => {
                if track.location == Snooker {
                    p.at(90., 12.).block(34., 34., 22.);
                } else {
                    p.at(69. + mm(40.), 13.).block(mm(80.), 14., 10.);
                }
            }
            Kind::Area(area) => {
                p.liquid();
                match area {
                    Surface::Oil => {
                        p.at(108., 2.).block(43., 43., 24.);
                        p.bar((63., -2.), (99., -12.), 10., 10.);
                        p.at(115., -19.).block(19., 21., 9.);
                    }
                    Surface::Juice => {
                        p.at(130., 0.).block(79., 63., 39.);
                        p.at(82., 0.).block(18., 31., 22.);
                        p.at(71., 0.).block(10., 19., 14.);
                    }
                    Surface::Syrup | Surface::Chocolate => {
                        p.at(125., 0.).block(82., 67., 33.);
                        p.at(82., 0.).block(16., 44., 20.);
                    }
                    _ => {} // Open containers are built separately.
                }
            }
        }
    }
    for ramp in &track.ramps {
        let (pos, dir) = track.sample(ramp.s + GAP_CENTER);
        let mut p = Prop {
            mesh,
            size,
            pos,
            axis: -dir.perp(),
        };
        match ramp.over {
            Obstacle::Fork => {
                p.at(-91., 0.).block(97., 28., 5.);
                p.at(32., 0.).block(149., 14., 4.);
                p.at(98., 0.).block(20., 44., 4.);
                for y in [-19., -6., 6., 19.] {
                    p.at(135., y).block(62., 7., 3.);
                }
            }
            Obstacle::Books => {
                for x in [-121., 121.] {
                    for y in [-122., 122.] {
                        p.at(x, y).block(84., 205., 12.);
                    }
                }
            }
            Obstacle::Train => {
                for y in [-13., 13.] {
                    p.at(0., y).block(412., 5., 2.);
                }
                for i in 0..4 {
                    p.at(i as f32 * 75. - 112.5, 0.).block(64., 35., 11.);
                }
            }
            Obstacle::Bricks => {
                for i in -2..=2 {
                    p.at(i as f32 * mm(40.), 0.).block(mm(40.) - 1., 34., 9.6);
                }
            }
            Obstacle::Pencils => {
                for (x, y) in [(-12., -12.), (10., 0.), (-18., 12.)] {
                    p.at(x, y).block(mm(PENCIL), 10., 7.);
                }
            }
            Obstacle::Belt => {
                p.at(-57., 0.).block(334., 35., 3.);
                p.at(133., 0.).block(68., 62., 7.);
                p.at(185., 4.).block(91., 90., 19.);
            }
            Obstacle::Inlet => p.block(310., 38., 1.),
            Obstacle::Spade => {
                p.block(223., 28., 9.);
                p.at(-181., 0.).block(15., 78., 9.);
                for y in [-39., 39.] {
                    p.bar((-181., y), (-152., y), 16., 9.);
                    p.bar((-152., y), (-108., 0.), 16., 9.);
                }
                p.at(163., 0.).block(105., 94., 10.);
            }
            Obstacle::Chocolate => {
                p.block(272., 38., 6.);
                for i in 0..5 {
                    p.at(i as f32 * 35. - 117., 0.).block(32., 33., 9.);
                }
                p.at(93., 0.).block(96., 48., 10.);
            }
        }
    }
}
