// The two sliding doors, camera target and launch share one simulation clock.
use super::*;

const DROP: f32 = 0.42;
const SLIDE: f32 = 0.26;
const CLOSED: f32 = DROP + SLIDE;
const LIFT: f32 = 0.16;
const DEPTH: f32 = 0.53;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Clone, Copy)]
pub(super) struct Transit {
    start: Vec2,
    inlet: Vec2,
    exit: Vec2,
    elapsed: f32,
    arrival: f32,
}

impl Transit {
    pub(super) fn new(start: Vec2, inlet: Vec2, exit: Vec2) -> Self {
        Self {
            start,
            inlet,
            exit,
            elapsed: 0.,
            // Allow the side camera to settle even on the longest transfer.
            arrival: CLOSED + 0.38 + inlet.distance(exit) * 0.12,
        }
    }

    fn release(self) -> f32 {
        self.arrival + SLIDE + LIFT
    }

    pub(super) fn held(self) -> bool {
        self.elapsed < self.release()
    }

    pub(super) fn underground(self) -> bool {
        (CLOSED..self.arrival).contains(&self.elapsed)
    }

    // The inlet starts open and the outlet closed. Both reset while
    // the ball is safely above the outlet on the free-flight arc.
    pub(super) fn opening(self, kind: Kind) -> f32 {
        let reset = ease((self.elapsed - self.release()) / SLIDE);
        if kind == Kind::Portal {
            1. - ease((self.elapsed - DROP) / SLIDE) + reset
        } else {
            ease((self.elapsed - self.arrival) / SLIDE) - reset
        }
    }
}

impl Golf {
    pub(super) fn in_portal(&self) -> bool {
        self.portal.is_some_and(Transit::held)
    }

    // Return true while the mechanism has control of the ball.
    pub(super) fn advance_portal(&mut self) -> bool {
        let Some(portal) = &mut self.portal else {
            return false;
        };
        let held = portal.held();
        portal.elapsed += STEP;
        let t = portal.elapsed;
        if !held {
            if t >= portal.release() + SLIDE {
                self.portal = None;
            }
            return false;
        }

        if t < DROP {
            // Pull across the lip before accelerating down the shaft.
            self.ball = portal.start.lerp(portal.inlet, ease(t / 0.25));
            self.motion.height = -DEPTH * ((t - 0.19).max(0.) / (DROP - 0.19)).powi(2);
        } else if t < portal.arrival {
            let progress = ease((t - CLOSED) / (portal.arrival - CLOSED));
            self.ball = portal.inlet.lerp(portal.exit, progress);
            self.motion.height = -DEPTH;
            if t - STEP < DROP {
                self.sound = Some((380., 95., SLIDE));
            }
        } else {
            self.ball = portal.exit;
            let lift = ((t - portal.arrival - SLIDE) / LIFT).clamp(0., 1.);
            self.motion.height = -DEPTH * (1. - lift);
            if t - STEP < portal.arrival {
                self.sound = Some((120., 410., SLIDE));
            }
            if !portal.held() {
                // Resume the incoming line at reduced speed. The ordinary
                // airborne physics handles gravity, banks and touchdown.
                self.dirty = true;
                self.motion.height = 0.;
                self.motion.vertical = Some(DEPTH / LIFT);
                self.velocity *= 0.55;
                self.spin *= 0.55;
                self.sound = Some((280., 1100., 0.18));
            }
        }
        true
    }
}
