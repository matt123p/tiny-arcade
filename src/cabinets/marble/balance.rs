use super::*;

// Simulate a cautious player using only the normal steering and brake inputs.
// Assumptions at 120 Hz, without human playtest data:
// 600–1200 ms to start, 450–900 ms after a fall. Update steering every
// 200–325 ms and think for 350–700 ms at bends. The slower profile uses
// 250–375 ms and 500–900 ms respectively.
fn drive(race: &mut Race, mut seed: u32, slower: bool) -> bool {
    let mut delay = |lo: u32, hi: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        lo + (seed >> 16) % (hi - lo + 1)
    };
    let mut e = Events::default();
    let mut action = Input::default();
    let mut hold = delay(72, 144);
    let mut turn = 0;

    loop {
        if hold == 0 {
            let delta = race.turns[race.checkpoint + 1] - race.pos;
            let speed = race.velocity.length();
            // Read the next arrow and steady the ball after reaching a bend.
            if turn != race.checkpoint {
                turn = race.checkpoint;
                action = Input {
                    fire: true,
                    ..Input::default()
                };
                hold = if slower {
                    delay(60, 108)
                } else {
                    delay(42, 84)
                };
            } else {
                hold = if slower { delay(30, 45) } else { delay(24, 39) };
                // Check for an approaching patrol before leaving a safe bend.
                // Estimate where it will be after the run-up, with timing error.
                let start = race.turns[turn];
                let leg = race.turns[turn + 1] - start;
                let wait = race.course.guards.contains(&turn)
                    && (race.pos - start).dot(leg.normalize()) < 0.25
                    && ((race.elapsed + delay(78, 114) as f32 / HZ as f32) * race.patrol_speed)
                        .sin()
                        .abs()
                        < 0.65;
                let aim = screen_direction(delta - race.velocity * 0.32);
                let brake = wait || speed > 2. && delta.length() < speed * 0.28 + 0.45;
                action = Input {
                    left: !brake && aim.x < -0.28,
                    right: !brake && aim.x > 0.28,
                    up: !brake && aim.y < -0.28,
                    down: !brake && aim.y > 0.28,
                    fire: brake,
                    ..Input::default()
                };
            }
        }
        hold -= 1;
        let outcome = race.step(&action, &mut e);
        match outcome {
            Outcome::Crash(_) if race.ticks == 0 => return false,
            Outcome::Crash(_) => {
                race.respawn();
                hold = delay(54, 108);
                action = Input::default();
            }
            Outcome::Clear => return true,
            Outcome::Play => {}
        }
    }
}

// Each level starts on its own allowance. Use the same course transitions,
// pickups, respawns and two-second penalties as a normal run.
fn finish_level(first: u32, run: u32, slower: bool) -> bool {
    let mut race = Race::new(first);
    for stage in first..first + PER_LEVEL {
        if stage != first {
            race = race.next(stage);
        }
        if !drive(&mut race, run * 3571 + stage * 103, slower) {
            return false;
        }
    }
    true
}

#[test]
#[ignore = "plays 12,000 simulated levels"]
fn delayed_input_difficulty_curve() {
    const RUNS: u32 = 1000;
    for slower in [false, true] {
        let rates: Vec<_> = (0..LEVELS.len() as u32)
            .map(|i| {
                (1..=RUNS)
                    .filter(|&run| finish_level(i * PER_LEVEL + 1, run, slower))
                    .count()
            })
            .collect();
        println!("Level completions out of {RUNS} (slower={slower}): {rates:?}");
        assert!(rates[1] * 100 >= 85 * RUNS as usize);
        assert!(rates.windows(2).all(|pair| pair[0] >= pair[1]));
        assert!(rates[5] * 100 >= 15 * RUNS as usize);
    }
}
