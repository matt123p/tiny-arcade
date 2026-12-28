use super::*;
use KeyCode::*;

fn play(course: usize, hole: usize) -> Golf {
    let mut g = Golf::new();
    g.rebounds = fastrand::Rng::with_seed((course * 9 + hole) as u64);
    g.course = course;
    g.begin(hole);
    g
}

#[test]
fn round_result_allows_retry_courses_and_quit() {
    let mut g = play(3, 1);
    g.enter(Phase::Result);
    g.pointer(vec2(480., 669.));
    assert!(!g.press(true));
    assert_eq!((g.course, g.n, g.phase), (3, 0, Phase::Play));
    g.enter(Phase::Result);
    g.pointer(vec2(600., pause::EXTRA));
    assert!(!g.press(true));
    assert_eq!(g.phase, Phase::Choose);
    g.enter(Phase::Result);
    g.pointer(vec2(720., 669.));
    assert!(g.press(true));
    assert_eq!(g.phase, Phase::Choose);
}

#[test]
fn last_putt_resolves_before_limits_and_pause_stops_clock() {
    let mut g = play(0, 8);
    g.save_records = false;
    g.score[0] = BALLS - 1;
    g.ticks_left = 2;
    g.pause();
    g.tick(10., None);
    assert_eq!(g.ticks_left, 2);
    g.key(Enter, true);
    g.ball = g.hole.cup - Vec2::Y * 0.26;
    g.aim = 0.;
    g.power = 0.15;
    g.shoot();
    g.tick(1.6, None);
    assert_eq!(g.phase, Phase::Result);
    assert!(!g.failed);
    g.begin(0);
    assert_eq!((g.total(), g.seconds()), (0, SECONDS));
    g.score[0] = BALLS - 1;
    g.power = 0.1;
    g.shoot();
    g.tick(4., None);
    assert!(g.failed && g.phase == Phase::Result);
    g.begin(0);
    g.tick(SECONDS as f32 + 0.1, None);
    assert!(g.failed && g.phase == Phase::Result);
}

#[test]
fn roll_and_return_follow_the_settled_ball() {
    let mut g = play(0, 0);
    let seat = g.eye;
    g.power = 0.23;
    g.shoot();
    g.tick(0.1, None);
    assert_ne!(g.orientation, Quat::IDENTITY);
    while !g.ready() {
        g.step();
    }
    assert_eq!(seat, g.eye);
    g.tick(HOP + 0.1, None);
    assert_ne!(seat, g.eye);
    let after = g.eye;
    g.recall();
    assert_eq!(g.eye, after);
}

#[test]
fn pause_freezes_the_shot_and_cancels_pointer_capture() {
    let mut g = play(0, 0);
    g.pointer(g.ball_screen() + vec2(240., 0.));
    g.press(false);
    g.pause();
    g.release();
    assert_eq!(g.total(), 0);
    g.key(Enter, true);
    g.key(Space, true);
    g.key(Space, true);
    assert_eq!(g.total(), 1);
    g.tick(0.22, None);
    g.pause();
    let p = g.ball;
    g.tick(0.8, None);
    assert_eq!(p, g.ball);
    g.key(Enter, true);
    g.tick(0.1, None);
    assert!(g.ball.y > p.y);
    g.pause();
    g.key(KeyR, true);
    assert_eq!(g.total(), 0);
}
#[test]
fn out_of_play_preserves_the_stroke() {
    let mut g = play(1, 0);
    let Terrain::Creek(c) = g.hole.terrain else {
        panic!("Coral Keys starts on the creek")
    };
    let x = (c.decks[0].0 + c.decks[1].0) * 0.5;
    g.ball = vec2(x, c.channel(x) - c.span - 0.37);
    g.aim = 0.;
    g.shoot();
    g.tick(0.25, None);
    assert!(g.delay > 0.);
    g.tick(1., None);
    assert_eq!(g.ball, g.start);
    assert_eq!(g.total(), 1);
    assert!(g.ready())
}
#[test]
fn round_persists_only_lower_scores() {
    let mut g = play(2, 8);
    for strokes in [4, 5, 3] {
        g.begin(8);
        g.score = [strokes; 9];
        g.ball = g.hole.cup - Vec2::Y * 0.26;
        g.velocity = Vec2::Y;
        g.tick(0.1, None);
        assert_eq!(g.phase, Phase::Sunk);
        g.tick(1.3, None);
        assert_eq!(g.phase, Phase::Result);
        assert_eq!(Golf::new().best[2], 9 * strokes.min(4));
    }
}
#[test]
fn walk_and_return_do_not_move_the_ball() {
    let mut g = play(1, 4);
    let eye = g.eye;
    g.vr = true;
    g.key(KeyX, true);
    g.key(ArrowUp, true);
    g.tick(1., None);
    assert!(g.eye.y > eye.y + 3.);
    g.key(KeyX, false);
    g.key(ArrowUp, false);
    g.key(KeyY, true);
    assert_eq!(g.eye, eye);
    assert_eq!(g.ball, g.hole.tee);
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    {
        g.teleport(true, Some(vec2(1., 3.)));
        assert_eq!(g.eye, eye);
        g.teleport(false, None);
        assert_eq!(g.eye, eye + vec2(1., 3.));
    }
}

// Search playable shots using the actual simulation, including moving
// gates, banks and time to stop. Keep the closest finish for the next putt.
fn route(mut g: Golf) -> bool {
    let mut rng = fastrand::Rng::with_seed((g.course * 9 + g.n) as u64);

    for _ in g.score[g.n]..g.hole.par {
        let mut best = None;
        let mut distance = f32::MAX;
        let target = g.hole.cup - g.ball;
        let entry = g.hole.feature.entry() - g.ball;
        let direct = (
            target.x.atan2(target.y),
            ((target.length() * 2.6).sqrt() / 7.).clamp(0.05, 1.),
        );
        // On a sloped green the level-ground estimate can run well short.
        let putts = (-2..=2).flat_map(|i| {
            (5..=100)
                .step_by(2)
                .map(move |p| (direct.0 + i as f32 * 0.035, p as f32 / 100.))
        });
        let banks = (1..100).map(|i| {
            let angle = (rng.f32() - 0.5) * if i % 3 == 0 { 5. } else { 1.6 };
            (direct.0 + angle, 0.19 + 0.81 * rng.f32())
        });
        let approaches = (-2..=2).flat_map(|i| {
            let aim = entry.x.atan2(entry.y) + i as f32 * 0.035;
            (0..9).map(move |j| (aim, 1. - j as f32 * 0.04))
        });
        // Try wider bank angles around rock gardens.
        let island = matches!(g.hole.terrain, Terrain::Garden(_)) && g.ball == g.hole.tee;
        let around_island = (-46..=46).step_by(2).filter(|_| island).flat_map(|deg| {
            (64..=100)
                .step_by(3)
                .map(move |p| ((deg as f32).to_radians(), p as f32 / 100.))
        });
        for (aim, power) in std::iter::once(direct)
            .chain(banks)
            .chain(approaches)
            .chain(around_island)
            .chain(putts)
        {
            let mut shot = g.clone();
            shot.aim = aim;
            shot.power = power;
            shot.shoot();
            while !shot.ready() && shot.phase == Phase::Play && shot.delay <= 0. {
                shot.step()
            }
            if shot.phase == Phase::Sunk {
                return true;
            }
            if shot.delay > 0. {
                continue;
            }
            let d = shot.ball.distance(g.hole.cup);
            if d < distance {
                best = Some(shot);
                distance = d;
            }
        }
        let Some(next) = best else { return false };
        g = next
    }
    false
}
#[test]
fn paced_rounds() {
    // Model a practised player at 60 Hz. Allow inspection time and input
    // latency before every putt. Scout a small set of lines, then actually
    // play it with a minimum 83 ms tap and up to two frames of error.
    let mut wins = 0;
    for course in 0..10 {
        let mut g = play(course, 0);
        g.save_records = false;
        let mut rng = fastrand::Rng::with_seed(course as u64);
        while g.phase == Phase::Play {
            g.tick(2.5 + rng.f32() * 1.5, None);
            if g.phase != Phase::Play {
                break;
            }
            let distance = g.ball.distance(g.hole.cup);
            let power = ((2.6 * distance).sqrt() / 7.).clamp(0.05, 1.);
            let putt = |s: &mut Golf, x: i32, y: i32, delay: f32| {
                for (frames, key) in [
                    (x, if x < 0 { ArrowLeft } else { ArrowRight }),
                    (y, if y < 0 { ArrowDown } else { ArrowUp }),
                ] {
                    if frames == 0 {
                        continue;
                    }
                    s.key(key, true);
                    s.tick(frames.abs().max(5) as f32 / 60., None);
                    s.key(key, false);
                }
                s.tick(delay, None);
                if s.phase != Phase::Play {
                    return;
                }
                s.key(Space, true);
                while s.phase == Phase::Play && !s.ready() {
                    s.tick(1. / 60., None);
                }
            };
            let mut best = (f32::MAX, 0, 0);
            'lines: for x in [
                0, 5, -5, 8, -8, 12, -12, 20, -20, 32, -32, 48, -48, 70, -70, 104, -104, 139,
            ] {
                for delta in [0., 0.05, -0.05, 0.12, -0.12, 0.25, 0.5, -0.25] {
                    let y = (((power + delta).clamp(0.05, 1.) - g.power) * 120.).round() as i32;
                    let mut trial = g.clone();
                    putt(&mut trial, x, y, 0.35);
                    let d = trial.ball.distance(g.hole.cup);
                    if d < best.0 {
                        best = (d, x, y);
                    }
                    if trial.phase == Phase::Sunk {
                        break 'lines;
                    }
                }
            }
            let (_, x, y) = best;
            let jitter = rng.i32(-2..=2);
            let aim = if x == 0 { 0 } else { x + rng.i32(-2..=2) };
            putt(&mut g, aim, y + jitter, 0.25 + 0.20 * rng.f32());
            while g.phase == Phase::Sunk {
                g.tick(1. / 60., None);
            }
        }
        eprintln!(
            "Course {}: hole {}, {} balls used, {}s left, failed {}",
            course + 1,
            g.n + 1,
            g.total(),
            g.seconds(),
            g.failed
        );
        wins += usize::from(!g.failed);
    }
    assert_eq!(wins, 10);
}

#[test]
fn every_hole_can_be_sunk_at_par() {
    let mut failed = Vec::new();
    for c in 0..10 {
        for n in 0..9 {
            // Try different release times for moving gates, sails and animals.
            if ![0., 0.4, 0.8, 1.2].into_iter().any(|wait| {
                let mut g = play(c, n);
                g.tick(wait, None);
                route(g)
            }) {
                failed.push((c + 1, n + 1))
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn menu_wraps_and_pointer_plays_one_stroke() {
    let mut g = Golf::new();
    g.pointer(vec2(159., 398.));
    g.press(false);
    g.release();
    assert_eq!(g.course, 9);
    g.key(ArrowRight, true);
    g.pointer(vec2(600., 671.));
    g.press(false);
    g.release();
    assert!(g.ready());
    let p = g.ball_screen();
    g.pointer(p);
    g.press(false);
    // Aim up the centre of the projected hillside, through the open sails.
    let target = g.ball + Vec2::Y * 3.2;
    g.pointer(Camera::new(&g).screen(target.extend(g.hole.surface(target).0 + R + 0.035)));
    assert!(g.aim.abs() < 0.001);
    assert!((g.power - 0.8).abs() < 0.001);
    g.release();
    assert_eq!(g.score[0], 1);
    g.tick(6., None);
    assert_eq!(g.n, 1);
    assert_eq!(g.total(), 1);
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
#[test]
#[ignore = "needs a graphics adapter"]
fn stereo_and_walk_change_the_course_view() {
    use crate::{
        Gpu, Screen,
        vr::{self, Preview, View},
    };
    use glam::{Quat, Vec3};
    let [w, h] = vr::BOARD;
    let gpu = futures_lite::future::block_on(Gpu::new(&wgpu::Instance::default(), None, w, h));
    let preview = Preview::new(&gpu, 640, 480);
    let frame = |g: &mut Golf, x| {
        let scene = g.render(&gpu, w, h, true);
        assert!(scene.fits_vertex_buffer());
        let mesh = scene.layers.golf.as_ref().unwrap();
        assert!(std::mem::size_of_val(mesh.vertices.as_slice()) < 8 * 1024 * 1024);
        preview.frame(
            &gpu,
            scene,
            Screen::Golf,
            View {
                eye: Vec3::X * x,
                rotation: Quat::from_rotation_x(-0.35),
                half_height: 0.78,
                time: 0.,
                level: 0.,
            },
        )
    };
    let mut g = play(4, 8);
    let left = frame(&mut g, -0.032);
    let right = frame(&mut g, 0.032);
    assert_ne!(left.data(), right.data());
    g.eye = world::offset(0);
    assert_ne!(left.data(), frame(&mut g, -0.032).data());

    // Turning the stripe must change the open shot, but no pixels through
    // the roof. Keep the tunnel lights and the camera fixed.
    let mut g = play(0, 5);
    let open = frame(&mut g, 0.);
    g.orientation = Quat::from_rotation_x(1.5);
    assert!(open != frame(&mut g, 0.));
    g.ball = g.hole.feature.bend(0.5);
    g.velocity = Vec2::Y * 3.;
    g.motion.tunnel = Some((0.5, 3.));
    let covered = frame(&mut g, 0.);
    covered.save_png("target/golf-tunnel.png").unwrap();
    g.orientation = Quat::IDENTITY;
    assert!(covered == frame(&mut g, 0.));
    g.ball = g.hole.feature.bend(0.2);
    g.motion.tunnel = Some((0.2, 3.));
    assert!(covered != frame(&mut g, 0.), "tunnel light did not move");

    // The last quarter of the guide runs up the ramp on Pine Hollow 4.
    // Check for visible changes on both the ramp and the separate gauge.
    let mut g = play(0, 3);
    g.power = 0.75;
    let partial = frame(&mut g, 0.);
    g.power = 1.;
    let full = frame(&mut g, 0.);
    full.save_png("target/golf-ramp.png").unwrap();
    for (x, y, w, h) in [(306, 175, 28, 74), (383, 261, 141, 106)] {
        let rect = tiny_skia::IntRect::from_xywh(x, y, w, h).unwrap();
        let before = partial.clone_rect(rect).unwrap();
        let after = full.clone_rect(rect).unwrap();
        let changed = before
            .pixels()
            .iter()
            .zip(after.pixels())
            .filter(|(a, b)| a != b)
            .count();
        assert!(changed > 12, "power obscured at {rect:?}: {changed} pixels");
    }
}

#[test]
fn windmill_sail_deflects_a_shot_only_when_it_covers_the_door() {
    for (angle, open) in [(0., false), (0.77, true)] {
        let mut g = play(0, 0);
        let f = g.hole.feature;
        g.time = angle / f.rate;
        g.ball = f.p - Vec2::Y * 1.2;
        g.aim = 0.;
        g.shoot();
        g.tick(0.11, None);
        assert_eq!(g.velocity.y > 0., open);
    }
}

#[test]
fn cottage_tunnel_carries_the_ball_but_brickwork_bounces_it() {
    for (x, pass) in [(0., true), (0.77, false)] {
        let mut g = play(0, 2);
        g.hole.objects.clear();
        let f = g.hole.feature;
        g.ball = f.p + vec2(x, -1.12);
        g.aim = 0.;
        g.power = 0.25;
        g.shoot();
        g.tick(1.13, None);
        assert_eq!(g.ball.y > f.p.y + stunts::FRONT, pass)
    }
}

#[test]
fn loop_guides_steer_from_both_sides_before_the_track() {
    for side in [-1., 1.] {
        let mut g = play(5, 0);
        let entry = g.hole.feature.entry();
        g.aim = side * 0.12;
        g.power = 1.;
        g.shoot();
        let mut widest = 0_f32;
        for _ in 0..240 {
            let old = g.ball;
            g.step();
            // No sideways jump when the ball reaches the track.
            assert!(g.ball.distance(old) <= 7. * STEP + 0.0001);
            widest = widest.max((g.ball.x - entry.x) * side);
            if g.motion.rail.is_some() {
                break;
            }
            if g.ball.y > entry.y - 0.2 {
                assert!((g.ball.x - entry.x).abs() < 0.001);
            }
        }
        assert!(widest > 0.2 && g.motion.rail.is_some());
        // A shot outside the guide cannot be caught by the old wide trigger.
        g.begin(0);
        g.ball = entry + vec2(0.31 * side, -0.01);
        g.aim = 0.;
        g.shoot();
        g.tick(0.02, None);
        assert!(g.motion.rail.is_none() && g.ball.y > entry.y);
    }
}

#[test]
fn slow_climbs_roll_back_and_falls_land_without_sideways_jumps() {
    for power in [0.5, 0.7, 0.8, 0.81, 0.82, 0.83] {
        let mut g = play(5, 0);
        g.power = power;
        g.shoot();
        let mut rode = false;
        let mut fell = false;
        for _ in 0..1200 {
            let old = g.ball_center();
            g.step();
            rode |= g.motion.rail.is_some();
            fell |= g.motion.vertical.is_some();
            // Includes landings on top of the red spring bumper.
            assert!(old.distance(g.ball_center()) < 0.035);
            if g.ready() {
                break;
            }
        }
        assert!(rode && g.ready());
        assert_eq!(fell, power > 0.5);
        if !fell {
            assert!(g.ball.y < g.hole.feature.entry().y);
        }
    }
}

#[test]
fn loop_needs_momentum_and_freezes_mid_ride() {
    for (power, success) in [(0.67, false), (1., true)] {
        let mut g = play(5, 0);
        g.power = power;
        g.shoot();
        let mut peak = 0f32;
        let mut riding = false;
        for _ in 0..1100 {
            g.step();
            if g.motion.rail.is_some() {
                if !riding {
                    let p = g.ball;
                    g.pause();
                    g.tick(0.3, None);
                    assert_eq!(p, g.ball);
                    g.key(Enter, true);
                }
                riding = true;
                peak = peak.max(g.motion.height)
            } else if riding {
                break;
            }
        }
        assert!(riding && g.motion.rail.is_none());
        if success {
            assert!((peak - 2. * (stunts::RADIUS - R)).abs() < 0.001);
            assert!(g.velocity.y > 0. && g.motion.vertical.is_none());
            assert_eq!(g.motion.height, 0.);
        } else {
            assert!(g.motion.height > 0.8 && g.velocity.y < 0.);
            assert!(g.motion.vertical.unwrap() > 0.);
            let release = g.ball_center();
            g.tick(0.1, None);
            assert!(g.ball_center().y < release.y);
            assert!(g.motion.vertical.unwrap() < 0.);
            g.tick(1., None);
            assert!(g.motion.vertical.is_none() && g.ready());
        }
    }
}

#[test]
fn strong_ramp_shot_clears_water_and_lands() {
    let mut g = play(2, 0);
    g.power = 1.;
    g.shoot();
    g.tick(0.8, None);
    assert!(g.motion.height > 0.5);
    // Check the first touchdown, before the ball can bank back over the hill.
    for _ in 0..240 {
        g.step();
        if g.motion.vertical.is_none() {
            break;
        }
    }
    assert!(g.ball.y > 6.);
    assert_eq!(g.motion.height, 0.);
    assert_eq!(g.delay, 0.);
}

#[test]
fn pipe_changes_lanes_in_both_directions() {
    for (u, dir) in [(0., 1.), (1., -1.)] {
        let mut g = play(0, 5);
        let f = g.hole.feature;
        g.ball = f.bend(u) - Vec2::Y * dir * 0.16;
        g.velocity = Vec2::Y * dir * 3.;
        g.set_roll();
        g.tick(0.2, None);
        assert!(g.motion.tunnel.is_some());
        for _ in 0..480 {
            if g.motion.tunnel.is_none() {
                break;
            }
            g.step();
        }
        assert!(g.motion.tunnel.is_none());
        assert!((g.ball.x - f.bend(1. - u).x).abs() < 0.01);
    }
}

#[test]
fn hopping_rabbit_clears_a_low_shot() {
    for (phase, clear) in [(0., false), (0.65, true)] {
        let mut g = play(0, 1);
        let f = g.hole.feature;
        g.time = phase / f.rate;
        g.ball = f.animal_pose(g.time, 0).0 - Vec2::Y * 0.43;
        g.velocity = Vec2::Y * 2.;
        g.step();
        assert_eq!(g.velocity.y > 0., clear);
    }
}

#[test]
fn all_courses_fit_the_stereo_vertex_buffer() {
    for c in 0..10 {
        for n in 0..9 {
            let world = world::World::build(&play(c, n), true);
            let bytes = std::mem::size_of_val(world.vertices.as_slice());
            assert!(
                bytes < 8 * 1024 * 1024,
                "course {c} hole {n}: {bytes} bytes"
            );
        }
    }
}

#[test]
fn both_bridges_have_playable_approaches_and_a_wet_gap() {
    for course in 0..COURSES.len() {
        for n in 0..9 {
            let h = Hole::new(course, n);
            for p in [h.tee, h.cup] {
                let [left, right] = h.bounds(p.y);
                assert!(p.x > left + R && p.x < right - R);
            }
            let Terrain::Creek(c) = h.terrain else {
                continue;
            };
            let [(x, w), (u, v)] = c.decks;
            let gap = (x + u + (u - x).signum() * (w - v)) * 0.5;
            assert!(c.wet(vec2(gap, c.channel(gap))));
            for (x, w) in c.decks {
                for i in -10..=10 {
                    let y = c.y + c.half_length() * i as f32 / 10.;
                    let [left, right] = h.bounds(y);
                    assert!(left < x - w && right > x + w, "{course} {n} {x} {y}");
                    assert!(!c.wet(vec2(x, y)));
                }
            }
        }
    }
}

#[test]
fn striped_gate_intercepts_only_the_timed_route() {
    for (bridge, time, blocked) in [(0, 1.8, true), (0, 0.5, false), (1, 1.8, false)] {
        let mut g = play(1, 3);
        let Terrain::Creek(c) = g.hole.terrain else {
            panic!()
        };
        assert!(c.gated);
        g.time = time;
        g.ball = vec2(c.decks[bridge].0, c.y - 0.31);
        g.velocity = Vec2::Y * 3.;
        g.tick(0.17, None);
        assert_eq!(g.velocity.y < 0., blocked);
        assert_eq!(g.ball.y < c.y, blocked);
        assert_eq!(g.delay, 0.);
    }
}
#[test]
fn hill_breaks_a_putt_and_rock_island_reflects_it() {
    let mut g = play(0, 0);
    let center = vec2(0., 3.);
    g.hole.objects.clear();
    g.hole.terrain = Terrain::Ridge(center);
    g.ball = center + Vec2::X * 0.45;
    g.velocity = Vec2::Y;
    g.step();
    assert!(g.velocity.x > 0.);
    g.hole.terrain = Terrain::Garden(center);
    g.ball = center - Vec2::Y * (0.75 + R);
    g.velocity = Vec2::Y;
    g.step();
    assert!(g.velocity.y < 0.);
}

#[test]
fn every_hole_changes_height_and_guards_both_bypasses() {
    for c in 0..COURSES.len() {
        for n in 0..9 {
            let h = Hole::new(c, n);
            let heights = [0.85, 6., 11.15].map(|y| h.elevation(y).0);
            let max = heights.into_iter().fold(0f32, f32::max);
            let min = heights.into_iter().fold(f32::INFINITY, f32::min);
            assert!(max - min > 0.9);
            let f = h.feature;
            let y = f.p.y
                + match f.kind {
                    Stunt::Jump => -0.6,
                    Stunt::Loop => 0.4,
                    _ => 0.,
                };
            let [left, right] = h.bounds(y);
            assert!(
                h.bunker(vec2(left + R, y)) && h.bunker(vec2(right - R, y)),
                "{c} {n}"
            );
        }
    }
}

#[test]
fn weak_climb_rolls_back_and_a_descent_accelerates() {
    let mut g = play(0, 0);
    g.ball = vec2(0., 3.);
    g.velocity = Vec2::Y * 0.4;
    g.set_roll();
    g.tick(0.35, None);
    assert!(g.velocity.y < 0. && g.ball.y < 3.);
    g.ball = vec2(0., 8.8);
    g.velocity = Vec2::Y;
    g.set_roll();
    g.tick(0.1, None);
    assert!(g.velocity.y > 1.);
}

#[test]
fn maximum_speed_windmill_detour_needs_a_recovery_putt() {
    for side in [-1., 1.] {
        let mut g = play(0, 0);
        g.ball = vec2(1.6 * side, 5.);
        g.velocity = Vec2::Y * 8.;
        g.tick(1., None);
        assert!(g.ready() && g.hole.bunker(g.ball));
        g.aim = 0.;
        g.power = 0.8;
        g.shoot();
        g.tick(0.31, None);
        assert!(g.ball.y > 6.75 && !g.hole.bunker(g.ball));
    }
}

// A shortcut counts only after the ball uses the stunt and comes to rest
// on the far side, with enough strokes left to finish at par.
fn clear_approach(mut g: Golf, angle: f32, power: f32, wait: f32) -> bool {
    let f = g.hole.feature;
    g.time = wait;
    g.power = power;
    g.aim = angle;
    g.shoot();
    while !g.ready() && g.delay <= 0. && g.ball.y < f.p.y + stunts::FRONT {
        let velocity = g.velocity;
        g.step();
        match f.kind {
            Stunt::Tunnel if g.motion.tunnel.is_some() => return true,
            Stunt::Loop if g.motion.rail.is_some() => return true,
            Stunt::Jump if g.motion.vertical.is_some() => return g.ball.y >= f.p.y,
            _ => {}
        }
        // The loop guides redirect a clean shot. Check for a loss of
        // speed there, and for any abrupt deflection on other approaches.
        let change = if f.kind == Stunt::Loop {
            (g.velocity.length() - velocity.length()).abs()
        } else {
            g.velocity.distance(velocity)
        };
        if change > 0.2 || g.inside != 0 {
            return false;
        }
    }
    matches!(f.kind, Stunt::Mill | Stunt::Cottage)
        && g.ball.y >= f.p.y + stunts::FRONT
        && (g.ball.x - f.p.x).abs() < stunts::HALF - R
}

#[test]
fn tee_shots_have_room_for_aim_and_power_errors_at_every_entrance() {
    for (c, course) in COURSES.iter().enumerate() {
        for n in 0..9 {
            let g = play(c, n);
            let f = g.hole.feature;
            if f.animal() {
                continue;
            }
            let entry = f.entry() - g.ball;
            let direction = entry.normalize();
            for o in g.hole.objects.iter().filter(|o| o.center.y < f.entry().y) {
                // Check the entire slider sweep, including between simulated releases.
                let distance = direction.perp_dot(o.center - g.ball).abs();
                let clearance = distance - o.r - direction.y * o.travel();
                assert!(
                    clearance >= 2. * R,
                    "{} hole {} blocked by {:?}",
                    course.name,
                    n + 1,
                    o.kind
                );
            }
            let aim = entry.x.atan2(entry.y);
            // Test a full blade interval. The same release must work across
            // a two-degree spread instead of relying on a perfect ricochet.
            let timings = if f.kind == Stunt::Mill { 12 } else { 1 };
            let powers = [0.85, 0.90, 0.95, 1.]
                .into_iter()
                .filter(|&power| {
                    (0..timings).any(|i| {
                        let wait =
                            std::f32::consts::FRAC_PI_2 * i as f32 / (f.rate * timings as f32);
                        [-1_f32, 0., 1.].into_iter().all(|degrees| {
                            clear_approach(g.clone(), aim + degrees.to_radians(), power, wait)
                        })
                    })
                })
                .count();
            assert!(
                powers >= 2,
                "{} hole {} has a narrow approach to {:?}",
                course.name,
                n + 1,
                f.kind
            );
        }
    }
}

fn through_stunt(mut g: Golf, aim: f32, power: f32) -> bool {
    g.aim = aim;
    g.power = power;
    g.shoot();
    let mut used = false;
    while !g.ready() && g.phase == Phase::Play && g.delay <= 0. {
        g.step();
        used |= match g.hole.feature.kind {
            Stunt::Jump => g.motion.height > 0. && g.ball.y > 5.6,
            Stunt::Loop => g.motion.rail.is_some_and(|(angle, _)| angle > 5.),
            Stunt::Tunnel => g.motion.tunnel.is_some_and(|(u, _)| u > 0.95),
            Stunt::Mill | Stunt::Cottage => {
                let d = g.ball - g.hole.feature.p;
                d.y.abs() < R && d.x.abs() < stunts::HALF
            }
            _ => unreachable!(),
        };
    }
    used && (g.phase == Phase::Sunk || (g.ready() && g.ball.y > 6.2 && route(g)))
}

#[test]
fn every_fixed_feature_has_a_playable_route_to_the_cup() {
    for (c, course) in COURSES.iter().enumerate() {
        for n in 0..9 {
            let g = play(c, n);
            let f = g.hole.feature;
            if f.animal() {
                continue;
            }
            let entry = f.entry() - g.ball;
            let aim = entry.x.atan2(entry.y).to_degrees().round();
            // Try whole degrees and a few release times for moving obstacles.
            let playable = [0., 0.5, 1.].into_iter().any(|wait| {
                let mut tee = g.clone();
                tee.tick(wait, None);
                (-6..=6).any(|offset| {
                    let angle = (aim + offset as f32).to_radians();
                    (64..=100)
                        .rev()
                        .step_by(4)
                        .any(|power| through_stunt(tee.clone(), angle, power as f32 / 100.))
                })
            });
            assert!(playable, "{} hole {} via {:?}", course.name, n + 1, f.kind);
        }
    }
}

#[test]
fn jump_power_selects_water_sand_or_far_green() {
    for (power, water, sand) in [(0.65, true, false), (0.84, false, true), (1., false, false)] {
        let mut g = play(0, 3);
        g.power = power;
        g.shoot();
        while g.velocity != Vec2::ZERO {
            g.step();
        }
        assert_eq!(g.delay > 0., water);
        assert_eq!(g.hole.bunker(g.ball), sand);
        if !water {
            assert!(g.ball.y > 6.2 && route(g));
        }
    }
}

#[test]
fn loop_entry_steers_the_exit() {
    for side in [-1., 1.] {
        let mut g = play(0, 4);
        g.aim = side * 0.06;
        g.power = 0.96;
        g.shoot();
        g.tick(1.9, None);
        assert!(g.ball.y > 5. && g.velocity.x * side > 0.3);
    }
}

#[test]
fn a_soft_putt_can_drop_where_a_hard_or_grazing_shot_runs_past() {
    for (offset, power, sunk) in [(0., 0.23, true), (0.17, 0.23, false), (0., 1., false)] {
        let mut g = play(0, 0);
        g.ball = g.hole.cup + vec2(offset, -0.35);
        g.aim = 0.;
        g.power = power;
        g.shoot();
        while g.phase == Phase::Play && g.ball.y < g.hole.cup.y + 0.2 && g.velocity != Vec2::ZERO {
            g.step();
        }
        assert_eq!(g.phase == Phase::Sunk, sunk);
        if !sunk {
            assert!(g.ball.y > g.hole.cup.y);
        }
    }
}

#[test]
fn only_hard_banks_vary_with_luck() {
    let bank = |speed, seed| {
        let mut g = play(0, 0);
        g.rebounds = fastrand::Rng::with_seed(seed);
        g.ball = vec2(0., 12. - R);
        g.velocity = Vec2::Y * speed;
        g.step();
        -g.velocity.y
    };
    assert_eq!(bank(2., 1), bank(2., 2));
    assert_ne!(bank(6., 1), bank(6., 2));
    for seed in 0..20 {
        assert!((4.6..5.4).contains(&bank(6., seed)));
    }
}

#[test]
fn covered_passages_are_downhill_and_drain_even_from_rest() {
    for (c, course) in COURSES.iter().enumerate() {
        for n in 0..9 {
            let mut g = play(c, n);
            let f = g.hole.feature;
            let point = |u| match f.kind {
                Stunt::Tunnel => f.bend(u),
                _ => f.p + Vec2::Y * ((2. * u - 1.) * stunts::FRONT),
            };
            if !matches!(f.kind, Stunt::Mill | Stunt::Cottage | Stunt::Tunnel) {
                continue;
            }
            for i in 0..20 {
                let u = i as f32 / 20.;
                assert!(g.hole.surface(point(u)).0 > g.hole.surface(point(u + 0.05)).0);
            }
            g.ball = point(0.05);
            if f.kind == Stunt::Tunnel {
                g.motion.tunnel = Some((0.05, 0.));
            }
            assert!(g.in_tunnel() && !g.ready());
            for _ in 0..240 * 8 {
                g.step();
                if !g.in_tunnel() {
                    break;
                }
            }
            assert!(
                !g.in_tunnel() && g.ball.y >= point(1.).y,
                "{} {}",
                course.name,
                n + 1
            );
            assert!(g.velocity.y > 0. && g.spin.x < 0.);
        }
    }
}

#[test]
fn weak_backwards_entry_rolls_back_out_of_the_pipe() {
    let mut g = play(0, 5);
    let end = g.hole.feature.bend(1.);
    g.ball = end + Vec2::Y * 0.005;
    g.velocity = -Vec2::Y * 0.35;
    g.set_roll();
    g.tick(0.25, None);
    assert!(g.in_tunnel() && g.velocity.y < 0.);
    g.tick(2., None);
    assert!(!g.in_tunnel() && g.ball.y >= end.y);
}

#[test]
fn glancing_rails_exchange_sidespin_and_sideways_speed() {
    let bank = |spin| {
        let mut g = play(0, 0);
        g.ball = vec2(0., 12. - R);
        g.velocity = vec2(1., 2.8);
        g.set_roll();
        g.spin.z = spin;
        g.step();
        assert!(g.velocity.y < 0.);
        g
    };
    let plain = bank(0.);
    assert!(plain.spin.z > 0. && plain.velocity.x < 1.);
    assert!(bank(15.).velocity.x > plain.velocity.x && bank(-15.).velocity.x < plain.velocity.x);
}

#[test]
fn ice_preserves_slip_and_sand_brakes_a_spinning_ball() {
    let on = |kind| {
        let mut g = play(0, 0);
        g.hole.objects = vec![Obstacle {
            kind,
            center: g.ball,
            r: 0.4,
        }];
        g.velocity = Vec2::Y * 3.;
        g.spin.z = 8.;
        g.tick(0.1, None);
        g
    };
    let ice = on(Kind::Ice);
    let sand = on(Kind::Sand);
    assert!(ice.velocity.y > sand.velocity.y && ice.spin.z > sand.spin.z);
    let slip = |g: &Golf| (g.velocity + g.spin.truncate().perp() * R).length();
    assert!(slip(&ice) > 1. && slip(&sand) < 0.01);
}

#[test]
fn fast_crests_launch_and_spin_is_conserved_in_flight() {
    for (speed, launch) in [(2., false), (7., true)] {
        let mut g = play(0, 0);
        g.ball = vec2(0., 4.1);
        g.velocity = Vec2::Y * speed;
        g.set_roll();
        g.spin.z = 12.;
        g.step();
        assert_eq!(g.motion.vertical.is_some(), launch);
        if launch {
            let vz = g.motion.vertical.unwrap();
            assert!(vz > 0.);
            let spin = g.spin;
            g.tick(0.08, None);
            assert!(g.motion.height > 0. && g.motion.vertical.unwrap() < vz);
            assert_eq!(g.spin, spin);
            g.tick(0.6, None);
            assert!(g.motion.vertical.is_none());
        }
    }
}

#[test]
fn ball_and_shadow_hide_only_during_passage_in_both_views() {
    for hole in [0, 2, 5] {
        let mut g = play(0, hole);
        let f = g.hole.feature;
        let pipe = f.kind == Stunt::Tunnel;
        let point = |u| {
            if pipe {
                f.bend(u)
            } else {
                f.p + Vec2::Y * ((2. * u - 1.) * stunts::FRONT)
            }
        };
        g.velocity = Vec2::Y * 3.;
        for vr in [false, true] {
            let open = |g: &Golf| {
                let mesh = world::World::build(g, vr);
                let origin = if vr { world::offset(g.n) } else { Vec2::ZERO };
                let center = g.ball_center() + origin.extend(0.);
                assert!(!mesh.ball.is_empty());
                for v in &mesh.vertices[mesh.ball.clone()] {
                    assert!((Vec3::from(v.p).distance(center) - R).abs() < 0.0001);
                    assert!(v.color[0] < 2.);
                }
                mesh.vertices.len() - mesh.ball.len()
            };
            g.ball = point(0.) - Vec2::Y * 0.2;
            let before = open(&g);
            g.ball = point(0.5);
            g.motion.tunnel = pipe.then_some((0.5, 3.));
            let covered = world::World::build(&g, vr);
            assert!(covered.ball.is_empty());
            assert!(covered.vertices.len() < before, "shadow still present");
            assert!(
                covered
                    .vertices
                    .iter()
                    .any(|v| v.color == [1., 196. / 255., 72. / 255.])
            );
            g.motion.tunnel = None;
            g.ball = point(1.) + Vec2::Y * 0.2;
            assert_eq!(open(&g), before);
        }
    }
}

#[test]
fn breeze_moves_water_and_cloth_without_moving_the_pole() {
    let mut g = play(0, 3);
    let frame = |g: &Golf| {
        let mesh = world::World::build(g, false);
        let mut water = Vec::new();
        let mut flag = Vec::new();
        for v in mesh.vertices {
            // Sample the water between the bridges, away from the waterfall.
            if v.p[0].abs() < 0.9 && (4.35..5.95).contains(&v.p[1]) {
                water.push(v.p);
            }
            if (g.hole.cup.y..12.).contains(&v.p[1]) && v.color[0] > 0.8 && v.color[1] < 0.3 {
                flag.push(v.p);
            }
        }
        (water, flag)
    };
    let first = frame(&g);
    g.tick(0.55, None);
    let next = frame(&g);
    assert_ne!(first.0, next.0);
    assert_ne!(first.1, next.1);
    assert_eq!(world::pennant(0., g.time), Vec3::ZERO);
    g.pause();
    g.tick(1., None);
    assert!(frame(&g) == next);
}

#[test]
fn apron_foliage_moves_a_few_pixels_and_freezes_on_pause() {
    for course in [0, 1, 3] {
        let mut g = play(course, 0);
        let before = world::World::build(&g, false);
        g.tick(1., None);
        let after = world::World::build(&g, false);
        // The apron is built last. Follow the same vertices even if a
        // moving leaf crosses the edge of the sampling area.
        let movement = before
            .vertices
            .iter()
            .rev()
            .zip(after.vertices.iter().rev())
            .filter(|(a, _)| a.p[1] < -0.1 && a.p[0].abs() < 3.5)
            .map(|(a, b)| Vec3::from(a.p).distance(Vec3::from(b.p)))
            .fold(0., f32::max);
        assert!(
            (0.001..0.09).contains(&movement),
            "{course} moved {movement} m"
        );
        g.pause();
        let time = g.time;
        g.tick(1., None);
        assert_eq!(g.time, time);
    }
}

#[test]
fn desktop_flights_keep_the_ball_clear_of_hud_and_scenery() {
    for course in 0..10 {
        for hole in 0..9 {
            let tee = play(course, hole);
            let mesh = world::World::build(&tee, false);
            let roof = mesh.vertices.iter().map(|v| v.p[2]).fold(0., f32::max);
            let entry = tee.hole.feature.entry() - tee.ball;
            let aim = entry.x.atan2(entry.y);
            // Include direct approaches, rollbacks, side banks and recoveries.
            for (angle, power) in [
                (aim, 1.),
                (aim, 0.67),
                (-0.56, 1.),
                (0.47, 0.92),
                (tee.aim, 0.8),
            ]
            .into_iter()
            .chain((-14..=14).map(|a| (a as f32 * 0.07, 1.)))
            {
                let mut g = tee.clone();
                g.save_records = false;
                g.aim = angle;
                g.power = power;
                let mut last = Camera::new(&g);
                for _ in 0..2 {
                    g.key(Space, true);
                    for _ in 0..720 {
                        g.tick(1. / 60., None);
                        let ball = g.ball_center();
                        let camera = Camera::new(&g);
                        assert!(camera.eye.z > roof + 0.35 && camera.eye.z > ball.z + 1.);
                        assert!(
                            camera.eye.distance(last.eye) < 0.48,
                            "flight {course}/{hole} from {} to {}",
                            last.eye,
                            camera.eye
                        );
                        let anchor = g.hole.feature.p.extend(1.);
                        let pan = camera.screen(anchor).distance(last.screen(anchor));
                        assert!(pan < 80., "pan {course}/{hole} {pan} at {ball}");
                        assert!(camera.project(ball).w > 2.);
                        last = camera;
                        for top in [true, false] {
                            g.top = top;
                            let p = g.ball_screen();
                            assert!(
                                (30.0..1170.).contains(&p.x) && (118.0..673.).contains(&p.y),
                                "{course}/{hole} ball {ball} at {p}"
                            );
                            assert!(
                                p.y < 630. || (375.0..980.).contains(&p.x),
                                "{course}/{hole} under controls at {p}"
                            );
                        }
                        if g.ready() || g.phase == Phase::Sunk {
                            break;
                        }
                    }
                    if g.phase == Phase::Sunk {
                        break;
                    }
                    g.power = 0.85;
                }
            }
        }
    }
}

#[test]
fn camera_waits_for_halfway_then_flies_to_either_exit() {
    for (u, direction) in [(0., 1.), (1., -1.)] {
        let mut g = play(0, 5);
        let f = g.hole.feature;
        g.ball = f.bend(u);
        g.motion.tunnel = Some((u, direction * 5.6));
        g.follow = Follow::new(&g);
        let start = Camera::new(&g).eye;
        let mut moving = false;
        while let Some((progress, _)) = g.motion.tunnel {
            let eye = Camera::new(&g).eye;
            let travel = (eye.y - start.y) * direction;
            if (progress - u).abs() < 0.5 {
                assert!(travel.abs() < 0.001);
            } else if travel > 0.05 && travel < 3. {
                moving = true;
            }
            g.tick(1. / 60., None);
        }
        assert!(moving);
        let end = Camera::new(&g).eye;
        assert!((end.y - f.p.y) * direction > 1.5);
        g.pause();
        g.tick(1., None);
        assert_eq!(Camera::new(&g).eye, end);
    }
}

#[test]
fn switch_view_and_drag_in_both_projections() {
    let mut g = play(0, 0);
    for top in [true, false] {
        if top {
            g.pointer(vec2(1082., 670.));
            g.press(false);
            g.release();
        } else {
            g.key(KeyV, true);
        }
        assert_eq!(g.top, top);
        g.pointer(g.ball_screen());
        g.press(false);
        let target = g.ball + vec2(0.68, 2.9);
        g.pointer(Camera::new(&g).screen(target.extend(g.hole.surface(target).0 + R + 0.035)));
        assert!((g.direction() * g.power * 4. + g.ball).distance(target) < 0.001);
        g.pointer(g.ball_screen());
        g.release();
        assert_eq!(g.total(), 0);
    }
    g.key(KeyX, true);
    assert!(g.top && !g.walk);
    g.key(Space, true);
    g.tick(0.2, None);
    g.key(KeyV, true);
    assert!(!g.top);
    assert_eq!(g.total(), 1);
}

#[test]
fn a_captured_ball_rolls_over_the_rim_and_falls_to_the_floor() {
    let mut g = play(0, 0);
    g.ball = g.hole.cup - Vec2::Y * 0.26;
    g.velocity = Vec2::Y;
    g.tick(0.1, None);
    assert_eq!(g.phase, Phase::Sunk);
    let z = g.hole.surface(g.hole.cup).0;
    let lip = g.ball_center();
    assert!(lip.y < g.ball.y && lip.z > z);
    g.tick(0.2, None);
    let mid = g.ball_center();
    assert_eq!(mid.truncate(), g.hole.cup);
    assert!(mid.z < lip.z);
    g.tick(0.28, None);
    assert!(mid.z > g.ball_center().z);
    assert!((g.ball_center().z - R - (z - CUP_DEPTH)).abs() < 0.0001);
}

#[test]
#[ignore = "needs a graphics adapter"]
fn desktop_depth_hides_the_ball_under_roofs_and_reveals_it_in_the_open() {
    use crate::Gpu;
    let gpu = futures_lite::future::block_on(Gpu::new(&wgpu::Instance::default(), None, 1200, 800));
    let capture = |g: &mut Golf, name: &str| {
        let scene = g.render(&gpu, 1200, 800, false);
        assert!(scene.fits_vertex_buffer());
        let image = gpu.screenshot(scene, 1200, 800);
        image.save_png(format!("target/golf-{name}.png")).unwrap();
        // Render the same view without the sphere. Changes around the
        // projected ball measure actual visibility, even against white trim.
        let camera = Camera::new(g);
        let mut mesh = world::World::build(g, false);
        mesh.vertices.drain(mesh.ball.clone());
        let mut background = crate::render::Scene::flat_arcade(1200, 800);
        background.projected_mesh(&mesh.vertices, |p| camera.project(p));
        let empty = gpu.screenshot(background, 1200, 800);
        let p = g.ball_screen().round().as_ivec2();
        let mut changed = 0;
        for y in p.y - 18..=p.y + 18 {
            for x in p.x - 18..=p.x + 18 {
                if image.pixel(x as u32, y as u32) != empty.pixel(x as u32, y as u32) {
                    changed += 1;
                }
            }
        }
        changed
    };
    let advance = |g: &mut Golf| {
        Follow::check_view(g, &world::World::build(g, false));
        g.tick(1. / 60., None);
    };
    let mut g = play(0, 2);
    g.ball = g.hole.feature.p - Vec2::X * 1.5;
    g.follow = Follow::new(&g);
    assert_eq!(capture(&mut g, "behind-cottage"), 0);
    for _ in 0..65 {
        advance(&mut g);
    }
    assert!(capture(&mut g, "beside-cottage") > 100);
    for n in [0, 2, 5] {
        let mut g = play(0, n);
        let entry = g.hole.feature.entry() - g.ball;
        g.aim = entry.x.atan2(entry.y);
        g.power = 0.9;
        g.shoot();
        for _ in 0..180 {
            advance(&mut g);
            if g.in_tunnel() && g.ball.y > 5.85 {
                break;
            }
        }
        assert!(g.in_tunnel(), "missed passage {n}");
        for top in [false, true] {
            if g.top != top {
                g.key(KeyV, true);
            }
            assert_eq!(capture(&mut g, &format!("covered-{n}-{top}")), 0);
        }
        g.key(KeyV, true);
        for _ in 0..120 {
            advance(&mut g);
            if !g.in_tunnel() {
                break;
            }
        }
        assert!(!g.in_tunnel());
        for _ in 0..12 {
            advance(&mut g);
        }
        assert!(capture(&mut g, &format!("exit-{n}")) > 20);
    }
    let mut g = play(5, 0);
    g.aim = 0.09;
    g.power = 0.82;
    g.shoot();
    for _ in 0..25 {
        advance(&mut g);
    }
    assert!(capture(&mut g, "guide") > 20);
    for _ in 0..120 {
        if g.motion.vertical.is_some() {
            break;
        }
        advance(&mut g);
    }
    assert!(g.motion.vertical.is_some());
    assert!(capture(&mut g, "release") > 20);
    for _ in 0..25 {
        advance(&mut g);
    }
    assert!(capture(&mut g, "fall") > 20);

    let mut g = play(0, 0);
    g.ball = g.hole.cup - Vec2::Y * 0.26;
    g.follow = Follow::new(&g);
    g.score[0] = 2;
    g.velocity = Vec2::Y;
    g.tick(0.1, None);
    let rim = capture(&mut g, "rim");
    assert!(rim > 100);
    g.tick(0.25, None);
    capture(&mut g, "drop");
    g.tick(0.18, None);
    // The near wall hides part of the ball at the bottom.
    let bottom = capture(&mut g, "bottom");
    assert!(
        bottom > 0 && bottom < rim * 3 / 4,
        "rim {rim} bottom {bottom}"
    );
}

#[test]
fn side_camera_recovers_from_obstructions() {
    for course in 0..10 {
        for n in 0..9 {
            let mut g = play(course, n);
            let f = g.hole.feature;
            let tee = world::World::build(&g, false);
            assert!(
                !tee.obscures(g.ball_center(), Camera::new(&g).eye),
                "tee {course}/{n}"
            );
            let x = match f.kind {
                Stunt::Mill | Stunt::Cottage => -1.32,
                Stunt::Tunnel => -0.82,
                _ => continue,
            };
            for y in [-0.55, 0., 0.55] {
                g.ball = f.p + vec2(x, y);
                if f.kind == Stunt::Tunnel {
                    g.ball.x = x + f.bend(0.5 + y / 4.).x;
                }
                g.follow = Follow::new(&g);
                let mesh = world::World::build(&g, false);
                let mut last = Camera::new(&g);
                if !mesh.obscures(g.ball_center(), last.eye) {
                    continue;
                }
                for i in 0..72 {
                    if i % 12 == 0 {
                        Follow::check_view(&mut g, &mesh);
                    }
                    g.tick(1. / 60., None);
                    let view = Camera::new(&g);
                    assert!(last.eye.distance(view.eye) < 0.3);
                    assert!(
                        last.screen(g.ball_center())
                            .distance(view.screen(g.ball_center()))
                            < 20.
                    );
                    last = view;
                }
                assert!(
                    !mesh.obscures(g.ball_center(), last.eye),
                    "blocked {course}/{n} {} {}",
                    g.ball,
                    last.eye
                );
            }
        }
    }
}

#[test]
#[ignore = "rebuilds animated scenery for 360 complete shots"]
fn side_flights_keep_up_with_banks_crossings_and_recoveries() {
    for (course, n) in (0..90).map(|i| (i / 9, i % 9)) {
        for dx in [-1.8, -1.5, 0., 1.65] {
            let mut g = play(course, n);
            let aim = if dx == 0. {
                g.hole.feature.entry()
            } else {
                g.hole.feature.p + Vec2::X * dx
            } - g.ball;
            g.aim = aim.x.atan2(aim.y);
            g.power = 0.99;
            g.shoot();
            let mut last = Camera::new(&g);
            let mut blocked = 0;
            let mut settled = 0;
            for _ in 0..720 {
                let mesh = world::World::build(&g, false);
                Follow::check_view(&mut g, &mesh);
                let view = Camera::new(&g);
                let ball = g.ball_center();
                let hidden = !g.in_tunnel()
                    && !g.in_portal()
                    && g.delay <= 0.
                    && mesh.obscures(ball, view.eye);
                blocked = if hidden { blocked + 1 } else { 0 };
                assert!(
                    blocked < 24,
                    "obstructed {course}/{n} offset {dx} at {ball}"
                );
                assert!(
                    last.eye.distance(view.eye) < 0.48,
                    "flight {course}/{n} offset {dx}"
                );
                assert!(view.eye.z > ball.z + 1.);
                let p = view.screen(ball);
                assert!((149.9..=1050.1).contains(&p.x) && (169.9..=590.1).contains(&p.y));
                last = view;
                if g.ready() {
                    settled += 1;
                    if settled >= 70 && !hidden {
                        break;
                    }
                }
                g.tick(1. / 60., None);
                if g.phase != Phase::Play {
                    break;
                }
            }
            assert!(g.phase != Phase::Play || (settled >= 70 && blocked == 0));
        }
    }
}

#[test]
fn only_ground_contact_leaves_a_sand_track() {
    let mut g = play(0, 0);
    g.ball = vec2(1.6, 5.);
    g.velocity = Vec2::Y * 8.;
    g.tick(1., None);
    assert!(g.ready());
    assert!(g.sand_track.len() > 8);
    assert!(g.sand_track.iter().all(|&p| g.hole.bunker(p)));
    let first = g.sand_track.clone();
    g.tick(0.4, None);
    assert_eq!(first, g.sand_track);
    g.aim = 0.;
    g.power = 0.8;
    g.shoot();
    g.tick(0.31, None);
    assert!(!g.hole.bunker(g.ball));
    assert!(g.sand_track.starts_with(&first));
    assert!(g.sand_track.last().unwrap().y > 6.7);
    assert!(g.sand_track.iter().all(|&p| g.hole.bunker(p)));

    g.begin(3);
    assert!(g.sand_track.is_empty());
    g.power = 1.;
    g.shoot();
    while g.ball.y < 7. && !g.ready() && g.delay <= 0. {
        g.step();
    }
    assert!(g.ball.y >= 7.);
    assert!(g.sand_track.is_empty());
}

#[test]
fn round_sand_trap_deforms_in_both_meshes() {
    let mut g = play(0, 3);
    let pit = *g
        .hole
        .objects
        .iter()
        .find(|o| o.kind == Kind::Sand)
        .unwrap();
    g.ball = pit.center - Vec2::Y * (pit.r + 0.1);
    g.velocity = Vec2::Y * 4.;
    g.set_roll();
    g.tick(0.25, None);
    assert!(g.sand_track.len() > 6);
    assert!(g.sand_track.iter().all(|p| p.distance(pit.center) < pit.r));
    for vr in [false, true] {
        let after = world::World::build(&g, vr);
        let mut clean = g.clone();
        clean.sand_track.clear();
        let before = world::World::build(&clean, vr);
        let mut pressed = 0;
        let mut raised = 0;
        let origin = if vr { world::offset(g.n) } else { Vec2::ZERO };
        for (a, b) in before.vertices.iter().zip(&after.vertices) {
            let dz = b.p[2] - a.p[2];
            if dz != 0. {
                let p = vec2(a.p[0], a.p[1]) - origin;
                assert!(p.distance(pit.center) <= pit.r + 0.0001);
                assert!(g.sand_track.iter().any(|q| q.distance(p) <= R + 0.0001));
                pressed += usize::from(dz < -0.005);
                raised += usize::from(dz > 0.003);
            }
        }
        assert!(pressed > 10 && raised > 10);
    }
}

#[test]
#[ignore = "needs a graphics adapter"]
fn sand_track_is_visible_after_a_recovery_putt() {
    use crate::Gpu;
    let gpu = futures_lite::future::block_on(Gpu::new(&wgpu::Instance::default(), None, 1200, 800));
    let capture = |g: &mut Golf, name: &str| {
        let scene = g.render(&gpu, 1200, 800, false);
        assert!(scene.fits_vertex_buffer());
        let image = gpu.screenshot(scene, 1200, 800);
        image
            .save_png(format!("target/golf-sand-{name}.png"))
            .unwrap();
        image
    };
    let mut g = play(0, 2);
    let aim = g.hole.feature.p - Vec2::X * 1.8 - g.ball;
    g.aim = aim.x.atan2(aim.y);
    g.power = 0.99;
    g.shoot();
    for _ in 0..120 {
        let mesh = world::World::build(&g, false);
        Follow::check_view(&mut g, &mesh);
        g.tick(1. / 60., None);
    }
    assert!(g.ready() && !g.sand_track.is_empty());
    capture(&mut g, "stopped");
    g.aim = 0.;
    g.power = 0.8;
    g.shoot();
    g.tick(0.30, None);
    assert!(!g.hole.bunker(g.ball));
    for top in [false, true] {
        if g.top != top {
            g.key(KeyV, true);
        }
        let track = capture(&mut g, if top { "top" } else { "out" });
        let mut clean = g.clone();
        clean.sand_track.clear();
        let control = gpu.screenshot(clean.render(&gpu, 1200, 800, false), 1200, 800);
        assert!(
            track
                .pixels()
                .iter()
                .zip(control.pixels())
                .filter(|(a, b)| a != b)
                .count()
                > 300
        );
    }
}

#[test]
fn animals_cross_the_view_without_steering_the_camera() {
    for (course, n) in [(1, 0), (3, 0), (0, 6)] {
        let mut g = play(course, n);
        let crossing = g.hole.second.unwrap_or(g.hole.feature);
        assert!(crossing.animal());
        g.ball = crossing.animal_pose(0., 0).0 - Vec2::X * 0.52;
        g.follow = Follow::new(&g);
        let eye = Camera::new(&g).eye;
        let mut crossed = false;
        for _ in 0..100 {
            let mut mesh = world::World::build(&g, false);
            Follow::check_view(&mut g, &mesh);
            // Confirm this shot really is blocked with the animals included.
            mesh.animals = 0..0;
            crossed |= mesh.obscures(g.ball_center(), eye);
            g.tick(1. / 30., None);
            assert_eq!(Camera::new(&g).eye, eye);
        }
        assert!(crossed, "{course}/{n}");
    }
}

#[test]
fn portals_close_before_transfer_and_open_before_launch() {
    let mut pairs = 0;
    for course in [6, 9] {
        for n in 0..9 {
            let mut g = play(course, n);
            let Some(inlet) = g
                .hole
                .objects
                .iter()
                .copied()
                .find(|o| o.kind == Kind::Portal)
            else {
                continue;
            };
            let exit = g
                .hole
                .objects
                .iter()
                .find(|o| o.kind == Kind::Exit)
                .unwrap()
                .center;
            pairs += 1;
            g.ball = inlet.center - Vec2::Y * (inlet.r + 0.01);
            g.follow = Follow::new(&g);
            g.aim = 0.;
            g.power = 0.6;
            g.shoot();
            g.tick(1. / 60., None);
            assert!(g.in_portal());
            let mut closed = false;
            let mut opening = false;
            let mut peak = 0f32;
            for _ in 0..240 {
                let old = Camera::new(&g).eye;
                g.tick(1. / 60., None);
                let camera = Camera::new(&g);
                assert!(old.distance(camera.eye) < 0.48);
                let Some(transit) = g.portal else { break };
                assert!(!g.ready());
                let a = transit.opening(Kind::Portal);
                let b = transit.opening(Kind::Exit);
                if transit.underground() {
                    assert_eq!((a, b), (0., 0.));
                    if !closed {
                        let pos = g.ball_center();
                        g.pause();
                        g.tick(0.8, None);
                        assert_eq!(g.ball_center(), pos);
                        assert_eq!(Camera::new(&g).eye, camera.eye);
                        g.key(Enter, true);
                        g.shoot();
                        assert_eq!(g.total(), 1);
                    }
                    closed = true;
                } else if transit.held() && b > 0. {
                    assert!(closed);
                    let p = camera.screen(exit.extend(g.hole.surface(exit).0));
                    assert!(p.distance(vec2(600., 400.)) < 275., "{course}/{n} {p}");
                    assert_eq!(g.ball, exit);
                    if b < 1. {
                        let mesh = world::World::build(&g, false);
                        assert!(
                            !mesh.obscures(
                                exit.extend(g.hole.surface(exit).0 + R + 0.035),
                                camera.eye
                            ),
                            "blocked exit {course}/{n}"
                        );
                        assert!(g.motion.height < -2. * R);
                        opening = true;
                    }
                } else if !transit.held() {
                    assert!(opening);
                    assert!(g.motion.vertical.is_some());
                    peak = peak.max(g.motion.height);
                }
            }
            assert!(g.portal.is_none() && peak > 0.35, "{course}/{n} {peak}");
            assert_eq!(g.total(), 1);
        }
    }
    assert_eq!(pairs, 7);
}

#[test]
#[ignore = "needs a graphics adapter"]
fn play_a_full_portal_shot() {
    use crate::Gpu;
    let gpu = futures_lite::future::block_on(Gpu::new(&wgpu::Instance::default(), None, 1200, 800));
    let mut g = play(6, 4);
    let inlet = g
        .hole
        .objects
        .iter()
        .find(|o| o.kind == Kind::Portal)
        .unwrap()
        .center;
    let v = inlet - g.ball;
    g.aim = v.x.atan2(v.y);
    g.power = 0.81;
    g.shoot();
    let frame = |g: &mut Golf| {
        let mesh = world::World::build(g, false);
        Follow::check_view(g, &mesh);
        g.tick(1. / 60., None);
    };
    for _ in 0..60 {
        frame(&mut g);
        if g.in_portal() {
            break;
        }
    }
    assert!(g.in_portal());
    for i in 0..=172 {
        let name = match i {
            0 => "entry",
            17 => "drop",
            33 => "closing",
            78 => "flight",
            120 => "closed",
            129 => "opening",
            144 => "emerging",
            155 => "launch",
            172 => "arc",
            _ => {
                frame(&mut g);
                continue;
            }
        };
        for top in [false, true] {
            let mut view = g.clone();
            if top {
                view.key(KeyV, true);
            }
            let scene = view.render(&gpu, 1200, 800, false);
            assert!(scene.fits_vertex_buffer());
            let suffix = if top { "-top" } else { "" };
            gpu.screenshot(scene, 1200, 800)
                .save_png(format!("target/golf-portal-{name}{suffix}.png"))
                .unwrap();
        }
        for vr in [false, true] {
            let mesh = world::World::build(&g, vr);
            assert_eq!(
                mesh.ball.is_empty(),
                g.portal.is_some_and(portal::Transit::underground)
            );
        }
        frame(&mut g);
    }
    assert!(g.motion.height > 0.);
}

#[test]
fn touch_hint_starts_on_the_real_ball_and_pulls_against_the_aim() {
    let mut g = play(0, 0);
    g.tick(0.6, None);
    for top in [false, true] {
        g.top = top;
        for pos in [g.hole.tee, g.hole.cup - Vec2::Y] {
            g.ball = pos;
            g.follow = Follow::new(&g);
            g.reset_aim();
            let (start, pull) = g.putt_hint().unwrap();
            assert_eq!(start, g.ball_screen());
            assert!(pull.x < 0.);
            assert!(pull.length() > DEAD_ZONE && pull.length() <= FULL_PULL);
            if top {
                assert!(pull.y.abs() < 0.01);
            } else {
                assert!(pull.y > 0.);
            }
            let mut demo = g.clone();
            demo.pointer(start);
            demo.press(true);
            demo.pointer(start + pull);
            assert!((demo.power - g.power).abs() < 0.001);
            assert!(demo.direction().dot(g.direction()) > 0.95);
        }
    }
}

#[test]
fn first_tee_and_idle_hints_never_move_the_ball_or_interrupt_a_pull() {
    let mut g = play(0, 0);
    let tee = (g.ball, g.aim, g.power);
    g.tick(0.6, None);
    assert!(g.putt_hint().is_some());
    g.tick(3., None);
    assert!(g.putt_hint().is_none());
    assert_eq!((g.ball, g.aim, g.power), tee);
    g.pointer(vec2(700., 410.));
    g.press(true);
    g.tick(31., None);
    assert!(g.putt_hint().is_none());
    g.release();
    g.tick(29.9, None);
    assert!(g.putt_hint().is_none());
    g.tick(0.2, None);
    assert!(g.putt_hint().is_some());
    g.press(true);
    assert!(g.putt_hint().is_none());
    g.release();
    assert_eq!(g.total(), 0);
    g.begin(1);
    g.tick(1., None);
    assert!(g.putt_hint().is_none());
    g.pause();
    g.tick(31., None);
    g.key(Enter, true);
    assert!(g.putt_hint().is_none());
    g.tick(30.1, None);
    assert!(g.putt_hint().is_some());
}

#[test]
fn touch_pulls_aim_from_the_ball_with_power_independent_of_view() {
    for top in [false, true] {
        let mut g = play(0, 0);
        g.top = top;
        let start = vec2(720., 360.);
        let view = Camera::new(&g);
        let target = g.ball + vec2(0.38, 1.5);
        let line =
            view.screen(target.extend(g.hole.surface(target).0 + R + 0.035)) - g.ball_screen();
        let dir = line.normalize();
        g.pointer(start);
        g.press(true);
        g.pointer(start - dir * (FULL_PULL + DEAD_ZONE) * 0.5);
        assert!((g.power - 0.5).abs() < 0.001);
        assert!(g.direction().dot((target - g.ball).normalize()) > 0.995);
        let aim = g.direction();
        g.tick(0.15, None);
        assert_eq!(Camera::new(&g).eye, view.eye);
        g.pointer(start - dir * 300.);
        assert_eq!(g.power, 1.);
        assert!(g.direction().distance(aim) < 0.001);
        assert_eq!(g.total(), 0);
        g.release();
        assert_eq!(g.total(), 1);
        assert!(g.velocity.distance(aim * 7.) < 0.001);
        g.release();
        assert_eq!(g.total(), 1);
    }
}

#[test]
fn touch_taps_cancelled_pulls_and_controls_never_putt() {
    let mut g = play(0, 0);
    let start = vec2(680., 420.);
    let original = (g.aim, g.power);
    let check_cancel = |g: &mut Golf, gesture: &dyn std::ops::Fn(&mut Golf)| {
        g.pointer(start);
        g.press(true);
        gesture(g);
        g.release();
        assert_eq!(g.total(), 0);
        assert_eq!((g.aim, g.power), original);
        assert!(g.drag.is_none());
    };
    let pull = |g: &mut Golf| g.pointer(start - Vec2::X * 130.);
    check_cancel(&mut g, &|g| g.pointer(start + vec2(3., 4.)));
    check_cancel(&mut g, &|g| {
        pull(g);
        g.pointer(start);
    });
    check_cancel(&mut g, &|g| {
        pull(g);
        g.cancel_drag();
    });
    check_cancel(&mut g, &|g| {
        pull(g);
        g.key(KeyV, true);
    });
    check_cancel(&mut g, &|g| {
        pull(g);
        g.pause();
    });
    g.key(Enter, true);
    g.pointer(vec2(1082., 670.));
    g.press(true);
    g.pointer(start);
    g.release();
    assert!(!g.top && g.ready() && g.total() == 0);
}

#[test]
fn touch_pull_from_the_ball_putts_opposite_the_finger() {
    let mut g = play(0, 0);
    g.top = true;
    let p = g.ball_screen();
    g.pointer(p);
    g.press(true);
    g.pointer(p - Vec2::X * FULL_PULL);
    g.release();
    assert!(g.velocity.distance(Vec2::Y * 7.) < 0.001);
    g.tick(0.25, None);
    assert!(g.ball.y > g.hole.tee.y + 1.);
}

#[test]
#[ignore = "needs a graphics adapter"]
fn preview_touch_pull_in_both_views() {
    use crate::{Gpu, prompts::Prompts};
    let mut gpu =
        futures_lite::future::block_on(Gpu::new(&wgpu::Instance::default(), None, 1200, 800));
    gpu.prompts = Prompts::Touch;
    for top in [false, true] {
        let mut g = play(0, 0);
        g.top = top;
        let start = g.ball_screen();
        let target = g.ball + Vec2::Y * 1.55;
        let projected = Camera::new(&g).screen(target.extend(g.hole.surface(target).0 + R + 0.035));
        g.pointer(start);
        g.press(true);
        g.pointer(start - (projected - start).normalize() * 145.);
        for moment in ["pull", "putt"] {
            let scene = g.render(&gpu, 1200, 800, false);
            gpu.screenshot(scene, 1200, 800)
                .save_png(format!("target/golf-touch-{moment}-{top}.png"))
                .unwrap();
            g.release();
            g.tick(0.27, None);
        }
        assert_eq!(g.total(), 1);
    }
}
