//! Room-scale Pocket Rally. Build one printed playfield and one solid mesh
//! per frame. Both eyes look at the same objects from tracked poses.
use super::{
    Rally, models,
    race::{Driver, PAINT, Track},
    scenery::mm,
    views,
};
use crate::{
    model::Model,
    render::{Scene, WorldVertex},
};
use glam::{Mat3, Vec2, Vec2Swizzles, Vec3, vec2, vec3};
mod props;
mod road;
mod vessels;

const METRES: f32 = 1. / mm(1000.);
const NEAR: f32 = 0.43;
const TOP: f32 = -0.60;
const RUN: f32 = 44.;
const RISE: f32 = 9.;

// Snap to another side or step towards the centre without drifting when
// the stick is held. Head and hand tracking stay one-to-one between steps.
#[derive(Default)]
pub(crate) struct Viewpoint {
    side: i32,
    step: i32,
    held: bool,
}

impl Viewpoint {
    pub fn move_stick(&mut self, stick: Vec2) {
        if stick.length() < 0.35 {
            self.held = false;
        }
        if self.held || stick.abs().max_element() < 0.72 {
            return;
        }
        self.held = true;
        if stick.x.abs() > stick.y.abs() {
            self.side = (self.side + stick.x.signum() as i32).rem_euclid(4);
        } else {
            self.step = (self.step - stick.y.signum() as i32).clamp(-2, 4);
        }
    }

    fn orientation(&self) -> Vec2 {
        [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y][self.side as usize]
    }
}

pub(crate) struct Table {
    pub surface: Scene,
    pub vertices: Vec<WorldVertex>,
    pub size: Vec2,
    near: f32,
    pub players: usize,
    pub countdown: bool,
}

impl Table {
    // Position of the timing strip on the far rail and its physical width.
    pub fn scoreboard(&self) -> [f32; 4] {
        let width = self.size.x.clamp(1.98, 2.4);
        [
            0.,
            -0.08 - width / 3.,
            -self.near - self.size.y - 0.06,
            width,
        ]
    }

    pub fn player_panel(&self, i: usize) -> [f32; 4] {
        let (center, size) = views::panel(self.players, i);
        let corner = center - size * 0.5 + vec2(11., 11.);
        [corner.x, corner.y, center.x, corner.y + 26.]
    }
}

pub(super) fn build(r: &Rally) -> Box<Table> {
    let track = &r.race.track;
    let scale = track.location.scale();
    let page = vec2(1200., 800.);
    let extent = page * scale;
    let [w, h] = crate::vr::BOARD;
    let mut surface = Scene::arcade(w, h, true);
    surface.model_mesh = Some(Vec::with_capacity(96_000));
    r.draw_course(&mut surface, false, 0.);
    surface.camera(page * 0.5, page, extent * 0.5, scale.recip());
    let vertices = surface.model_mesh.as_mut().unwrap();
    printed_quad(
        vertices,
        extent,
        [
            Vec3::ZERO,
            Vec3::X * extent.x,
            extent.extend(0.),
            Vec3::Y * extent.y,
        ],
    );
    props::draw(vertices, track, extent);
    road::rails(vertices, track);
    vessels::draw(vertices, track);
    for ramp in &track.ramps {
        let (pos, axis) = track.sample(ramp.s);
        let point = |x: f32, y: f32, z: f32| (pos + axis * x + axis.perp() * y).extend(z);
        let [a, b, c, d] = [
            point(-RUN, -54., 0.),
            point(0., -54., RISE),
            point(0., 54., RISE),
            point(-RUN, 54., 0.),
        ];
        printed_quad(vertices, extent, [a, b, c, d]);
        let e = point(0., -54., 0.);
        let f = point(0., 54., 0.);
        for p in [a, e, b, d, c, f, b, e, f, f, c, b] {
            vertices.push(WorldVertex {
                p: p.into(),
                color: [0.58, 0.18, 0.05],
            });
        }
    }
    // Race coordinates are Y down. The stereo renderer expects +Y away,
    // +Z up. Keep a fixed front edge as courses grow, never resize the toys.
    let direction = r.viewpoint.orientation();
    let size = if r.viewpoint.side % 2 == 0 {
        extent
    } else {
        extent.yx()
    } * METRES;
    let near = NEAR - r.viewpoint.step as f32 * 0.25;
    for v in vertices {
        let [x, y, z] = v.p;
        let xy = direction.rotate(vec2(x, y) - extent * 0.5) * METRES;
        v.p = [xy.x, near + size.y * 0.5 - xy.y, TOP + z * METRES];
    }
    cabinet(&mut surface, size, near);
    let vertices = surface.model_mesh.take().unwrap();
    Box::new(Table {
        surface,
        vertices,
        size,
        near,
        players: r.players,
        countdown: r.race.time < 1.,
    })
}

fn printed_quad(mesh: &mut Vec<WorldVertex>, size: Vec2, [a, b, c, d]: [Vec3; 4]) {
    mesh.extend([a, b, c, a, c, d].map(|p| {
        let uv = p.truncate() / size;
        WorldVertex {
            p: p.into(),
            color: [-1., uv.x, uv.y],
        }
    }));
}

// Sample both axles so the nose climbs first and the back wheels follow.
fn ramp_height(track: &Track, p: Vec2) -> f32 {
    for ramp in &track.ramps {
        let (at, axis) = track.sample(ramp.s);
        let along = (p - at).dot(axis);
        if (-RUN..=RUN).contains(&along) && (p - at).dot(axis.perp()).abs() < 54. {
            return RISE * (1. - along.abs() / RUN);
        }
    }
    0.
}

pub(super) fn driver(s: &mut Scene, track: &Track, driver: &Driver, id: usize, human: bool) {
    let mut d = *driver;
    let axle = Vec2::from_angle(d.yaw()) * 13.;
    let front = ramp_height(track, d.pos + axle);
    let rear = ramp_height(track, d.pos - axle);
    d.height += (front + rear) * 0.5;
    if driver.height == 0. && d.height > 0. {
        models::pitched_toy(s, &d, id, 1., ((front - rear) / 26.).atan());
    } else {
        models::racing_toy(s, &d, id, 1.);
    }
    if human {
        // A coloured pointer with a white rim remains legible on every side.
        let mut model = Model {
            scene: s,
            origin: d.pos.extend(d.height + 31.),
            matrix: Mat3::IDENTITY,
        };
        let tip = model.origin;
        for i in 0..4 {
            let point = |k: usize| {
                tip + (Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_2) * 20.).extend(26.)
            };
            model.triangle(
                [tip, point(i), point(i + 1)],
                crate::model::tint(PAINT[id], 1., 0.),
            );
        }
        model.drum([0., 0., 26.], 20., 4., Vec3::Z, 0xfff9db);
        model.drum([0., 0., 29.], 15., 3., Vec3::Z, PAINT[id]);
    }
}

fn cabinet(scene: &mut Scene, size: Vec2, near: f32) {
    let mut m = Model {
        scene,
        matrix: Mat3::IDENTITY,
        origin: vec3(0., near + size.y * 0.5, TOP),
    };
    let (w, h) = (size.x, size.y);
    let ink = 0x21314d;
    let maple = 0xdb8a4b;
    let gold = 0xffc958;
    // Laminated apron, inset gold band and raised wooden lip around the print.
    for (z, extra, thick, color) in [
        (-0.076, 0.042, 0.028, ink),
        (-0.044, 0.062, 0.044, 0x91442d),
        (-0.024, 0.064, 0.007, gold),
        (-0.012, 0.064, 0.020, maple),
    ] {
        m.body([0., 0., z], [w + extra, h + extra, thick], 0.012, color);
    }
    for side in [-1., 1.] {
        // Backboard stanchions run from the apron to the timing strip.
        let board_width = w.clamp(1.98, 2.4);
        let post = side * board_width * 0.31;
        let height = -TOP - 0.08 - board_width * (173. / 1200.);
        m.body(
            [post, h * 0.5 + 0.042, -0.04],
            [0.045, 0.10, 0.05],
            0.006,
            ink,
        );
        m.body(
            [post, h * 0.5 + 0.06, height * 0.5],
            [0.033, 0.026, height],
            0.004,
            ink,
        );
        m.body(
            [post, h * 0.5 + 0.06, 0.055],
            [0.037, 0.03, 0.02],
            0.003,
            gold,
        );
        m.body(
            [0., side * (h * 0.5 + 0.015), 0.005],
            [w + 0.06, 0.03, 0.016],
            0.008,
            maple,
        );
        m.body(
            [side * (w * 0.5 + 0.015), 0., 0.005],
            [0.03, h, 0.016],
            0.008,
            maple,
        );
        for end in [-1., 1.] {
            let (x, y) = (side * (w * 0.5 - 0.092), end * (h * 0.5 - 0.092));
            m.body([x, y, -0.356], [0.078, 0.078, 0.57], 0.01, ink);
            m.body([x, y, -0.122], [0.084, 0.084, 0.023], 0.009, gold);
            m.body([x, y, -0.626], [0.09, 0.09, 0.048], 0.009, 0x152534);
            m.drum(
                [side * (w * 0.5 + 0.015), end * (h * 0.5 + 0.015), 0.014],
                0.009,
                0.003,
                Vec3::Z,
                gold,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::racing::{TRACKS, race::TOY_LENGTH};

    #[test]
    fn every_course_fits_the_stereo_buffer_at_toy_scale() {
        for (i, course) in TRACKS.iter().enumerate() {
            let mut r = Rally::preview("grid", i, None);
            for d in &mut r.race.drivers {
                d.model = 3;
            }
            let table = build(&r);
            let scale = table.size.x / (1200. * course.location.scale());
            assert!((scale * TOY_LENGTH - 0.030).abs() < 1e-6);
            assert!(table.surface.fits_vertex_buffer());
            assert!(
                std::mem::size_of_val(table.vertices.as_slice()) <= 8 * 1024 * 1024,
                "{}",
                course.name
            );
            assert!(
                table
                    .vertices
                    .iter()
                    .all(|v| v.p.iter().chain(&v.color).all(|f| f.is_finite()))
            );
            assert!(
                table
                    .vertices
                    .iter()
                    .any(|v| v.p[2] > TOP + 0.024 && v.color[0] >= 0.)
            );
        }
    }

    #[test]
    fn changing_sides_keeps_the_track_and_cars_together() {
        let mut r = Rally::preview("grid", 0, None);
        let front = build(&r);
        r.viewpoint.move_stick(Vec2::X);
        r.viewpoint.move_stick(Vec2::X);
        r.viewpoint.move_stick(Vec2::ZERO);
        r.viewpoint.move_stick(Vec2::NEG_Y);
        let side = build(&r);
        assert_eq!(side.size, front.size.yx());
        assert_eq!(side.near, front.near - 0.25);
        // Every vehicle vertex and both ends of the start straight share
        // one rigid transform. The apron is rebuilt in the new orientation.
        let local = |t: &Table, v: &WorldVertex| {
            Vec3::from_array(v.p) - vec3(0., t.near + t.size.y * 0.5, TOP)
        };
        for (a, b) in front.vertices.iter().zip(&side.vertices) {
            if a.p[2] < TOP - 0.02 {
                break;
            }
            let p = local(&front, a);
            assert!(local(&side, b).distance(vec3(p.y, -p.x, p.z)) < 1e-5);
        }
    }
}
