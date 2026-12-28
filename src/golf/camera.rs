// The desktop camera flies above the hole in local metres. Even the top of
// a spinning sail on the highest platform is below 4.7 m. Keeping the whole
// flight above that envelope also clears jumps, animals and moving gates.
use super::*;
use glam::{Vec2Swizzles, Vec4, vec3};

#[derive(Clone, Copy, Default)]
pub(super) struct Follow {
    lead: Vec3,
    focus: Vec3,
    pullback: f32,
    slide: Vec2,
    goal: Vec2,
    last_blocked: f32,
}

impl Follow {
    fn target(g: &Golf) -> Vec3 {
        let f = g.hole.feature;
        // Hold the approach until halfway, then fly to the other mouth.
        // Position works in both directions, including a weak shot rolling back.
        let p = if let Some((u, _)) = g.motion.tunnel {
            f.bend(f32::from(u >= 0.5))
        } else if g.delay > 0. && g.phase == Phase::Play {
            // Drift back during the splash so the lie is in frame by the
            // time the replacement ball appears.
            g.ball.lerp(g.start, 1. - g.delay / SPLASH_TIME)
        } else if g.in_tunnel() {
            f.p + Vec2::Y * stunts::FRONT * (g.ball.y - f.p.y).signum()
        } else {
            g.ball
        };
        let y = (p.y + 2.1).clamp(2.9, 10.8);
        let mut z = g.hole.surface(p).0 + 0.6;
        if matches!(f.kind, Stunt::Mill | Stunt::Cottage) {
            // Allow headroom for the sails when looking uphill from the tee.
            z = z.max(g.hole.surface(f.p).0 + 1.08 - (p.y - 3.).max(0.) * 0.35);
        }
        // Share the frame with the pin on the approach to the green.
        let pin = ((p.y - 6.) / 2.).clamp(0., 1.) * 0.4;
        vec3(p.x * (0.76 - pin) + g.hole.cup.x * pin, y, z)
    }

    pub(super) fn new(g: &Golf) -> Self {
        let focus = Self::target(g);
        Self {
            lead: focus,
            focus,
            ..Self::default()
        }
    }

    // Use the same triangles as the renderer, except for the ball
    // and passing animals. Only change the destination here. Flight is clocked
    // by the simulation, and aiming always uses the actual eye position.
    pub(super) fn check_view(g: &mut Golf, world: &world::World) {
        if g.top || g.vr || g.drag.is_some() || g.phase != Phase::Play {
            return;
        }
        if g.in_tunnel() || g.in_portal() || g.delay > 0. {
            // Follow the scripted route while the ball is under cover.
            g.follow.goal = Vec2::ZERO;
            return;
        }
        let ball = g.ball_center();
        let follow = g.follow;
        let eye = follow.eye(Vec2::ZERO);
        // A fast bank past the far wall needs most of a second to change
        // sides. Check the upcoming bypass as well as the current lie.
        let ahead = g.ball + g.velocity * 0.55;
        let anticipate = matches!(
            g.hole.feature.kind,
            Stunt::Cottage | Stunt::Mill | Stunt::Tunnel
        ) && g.velocity.length_squared() > 0.25
            && g.hole
                .fairway(ahead.y)
                .is_some_and(|[left, _]| ahead.x < left)
            && !world.obscures(ball, eye);
        let blocked = |slide| {
            let from = follow.eye(slide);
            world.obscures(ball, from)
                || (anticipate
                    && world.obscures(
                        ahead.extend(g.hole.surface(ahead).0 + R + 0.035),
                        from + (ahead - g.ball).extend(0.),
                    ))
        };
        if !blocked(Vec2::ZERO) {
            // Avoid rocking back and forth between the gaps in a moving prop.
            if g.follow.goal != Vec2::ZERO
                && (g.time - g.follow.last_blocked > 0.45 || blocked(g.follow.goal))
            {
                g.follow.goal = Vec2::ZERO;
            }
            return;
        }
        g.follow.last_blocked = g.time;
        if g.follow.goal != Vec2::ZERO && !blocked(g.follow.goal) {
            return;
        }
        // Go all the way across on a bypass. Looking obliquely past
        // the first corner can leave the ball hidden at the next one.
        let above = ball.truncate() - eye.truncate();
        let near = [vec2(4., -3.5), vec2(4., 2.5), vec2(2., -1.)];
        let far = [vec2(-2.5, -1.), vec2(-2.5, 2.), vec2(0., -3.)];
        let overhead = [vec2(0., 3.), Vec2::ZERO];
        let (first, second) = if anticipate { (far, near) } else { (near, far) };
        for offset in first.into_iter().chain(second).chain(overhead) {
            let slide = above + offset;
            if !blocked(slide) {
                g.follow.goal = slide;
                break;
            }
        }
    }

    pub(super) fn advance(g: &mut Golf) {
        if g.drag.is_some() {
            return;
        }
        let target = Self::target(g);
        // Two low-pass stages ease both ends of a flight, without overshoot.
        let k = 13. * STEP;
        let camera = &mut g.follow;
        let old = *camera;
        camera.lead = camera.lead.lerp(target, k);
        camera.slide += ((camera.goal - camera.slide) * k).clamp_length_max(11. * STEP);
        // Widen the view on the flight back from water so both ends of
        // a long shot fit when the ball reappears.
        let pullback = if g.delay > 0. && g.phase == Phase::Play {
            g.ball.distance(g.start) * (1. - g.delay / SPLASH_TIME) * 0.8
        } else {
            0.
        };
        camera.pullback += (pullback - camera.pullback) * (5. * STEP);
        // Limit the speed of a long return from water or a portal.
        camera.focus += ((camera.lead - camera.focus) * k).clamp_length_max(12. * STEP);
        // A swing, zoom and follow can coincide after a portal or splash.
        // Limit their combined speed, preserving the direction of travel.
        let travel = camera.eye(camera.slide).distance(old.eye(old.slide));
        if travel > 26. * STEP {
            let t = 26. * STEP / travel;
            camera.focus = old.focus.lerp(camera.focus, t);
            camera.slide = old.slide.lerp(camera.slide, t);
            camera.pullback = old.pullback + (camera.pullback - old.pullback) * t;
        }
    }

    fn offset(&self) -> Vec3 {
        // Swing alongside the exit so the camera sees past the last arch,
        // then close in on the cup for the final putt.
        let y = self.focus.y;
        let side = ((y - 5.) / 4.).clamp(0., 1.);
        let close = ((y - 9.) / 1.8).clamp(0., 1.);
        vec3(6.15 - close * 2.7, -3.2 + side * 1.95, 5.55 - close * 0.8)
    }

    fn eye(&self, slide: Vec2) -> Vec3 {
        let base = self.offset();
        let distance = base.truncate().length();
        let lift = (distance - (base.truncate() + slide).length()).max(0.) * 0.45;
        let offset = base + slide.extend(lift);
        self.focus + offset + offset.normalize() * self.pullback
    }
}

pub(super) struct Camera {
    pub(super) eye: Vec3,
    forward: Vec3,
    right: Vec3,
    down: Vec3,
    shift: Vec2,
    top: bool,
}

const CENTER: Vec2 = vec2(600., 400.);
const FOCAL: f32 = 825.;
const SCALE: f32 = 80.;

impl Camera {
    pub(super) fn new(g: &Golf) -> Self {
        let eye = g.follow.eye(g.follow.slide);
        let forward = (g.follow.focus - eye).normalize();
        // Transport the screen axes from overhead so they never flip when
        // flying directly above the green to the other side.
        let right = Quat::from_rotation_arc(Vec3::Z, -forward)
            * Vec3::Z.cross(g.follow.offset()).normalize();
        let mut view = Self {
            eye,
            forward,
            right,
            down: forward.cross(right),
            shift: Vec2::ZERO,
            top: g.top || g.vr,
        };
        if view.top {
            // Leave the lower strip clear for the profile and controls.
            view.eye = vec3(0.35, 6., 16.);
        } else {
            // A portal or a water reset can move the ball across the hole
            // instantly. Pan the framing while the eye catches up in flight.
            let p = view.screen(g.ball_center());
            view.shift = p.clamp(vec2(150., 170.), vec2(1050., 590.)) - p;
        }
        view
    }

    // Homogeneous screen coordinates, in logical pixels about the centre.
    // Keep W until rasterisation so triangles crossing the eye clip correctly.
    pub(super) fn project(&self, p: Vec3) -> Vec4 {
        let d = p - self.eye;
        if self.top {
            return (d.truncate().yx() * SCALE)
                .extend(0.66 - 0.006 * p.z)
                .extend(1.);
        }
        let w = d.dot(self.forward);
        let xy = vec2(d.dot(self.right), d.dot(self.down)) * FOCAL + self.shift * w;
        xy.extend(0.78 * w - 0.24).extend(w)
    }

    pub(super) fn screen(&self, p: Vec3) -> Vec2 {
        let clip = self.project(p);
        CENTER + clip.truncate().truncate() / clip.w
    }

    // Intersect the pointer ray with the same raised surface as the ball.
    // Bisect along the ray to handle steep downhill putts as well as ridges.
    pub(super) fn aim_point(&self, p: Vec2, h: &Hole) -> Vec2 {
        let d = p - CENTER - self.shift;
        if self.top {
            return self.eye.truncate() + d.yx() / SCALE;
        }
        let ray = self.forward + (self.right * d.x + self.down * d.y) / FOCAL;
        let mut near = 0.;
        let mut far = self.eye.z / (-ray.z).max(0.01);
        for _ in 0..18 {
            let t = (near + far) * 0.5;
            let q = self.eye + ray * t;
            if q.z > h.surface(q.truncate()).0 + R + 0.035 {
                near = t;
            } else {
                far = t;
            }
        }
        (self.eye + ray * far).truncate()
    }
}

// Intersect the segment from the surface of the ball to the eye with
// double-sided triangles. Reject triangles outside the segment bounds
// before doing the barycentric intersection test.
impl world::World {
    pub(super) fn obscures(&self, ball: Vec3, eye: Vec3) -> bool {
        let start = ball + (eye - ball).normalize() * R;
        let ray = eye - start;
        let lo = start.min(eye);
        let hi = start.max(eye);
        // Animals are drawn with normal depth. Let them pass without
        // sending the camera around the green to dodge them.
        let ranges = [
            0..self.animals.start,
            self.animals.end..self.ball.start,
            self.ball.end..self.vertices.len(),
        ];
        ranges
            .into_iter()
            .flat_map(|range| self.vertices[range].as_chunks::<3>().0.iter())
            .any(|t| {
                let [a, b, c] = t.map(|v| Vec3::from(v.p));
                if a.max(b).max(c).cmplt(lo).any() || a.min(b).min(c).cmpgt(hi).any() {
                    return false;
                }
                let ab = b - a;
                let ac = c - a;
                let p = ray.cross(ac);
                let det = ab.dot(p);
                if det.abs() < 1e-8 {
                    return false;
                }
                let d = start - a;
                let u = d.dot(p) / det;
                let q = d.cross(ab);
                let v = ray.dot(q) / det;
                let distance = ac.dot(q) / det;
                u >= 0. && v >= 0. && u + v <= 1. && distance > 0. && distance < 1.
            })
    }
}
