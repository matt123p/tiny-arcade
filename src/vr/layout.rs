//! The renderer and the controller rays share the same surfaces. Source
//! rectangles are in game pixels. Depth is measured along the board normal.
use crate::{Screen, cabinets::Kind, render::Layers};
use glam::{Vec2, Vec3, Vec4, vec2};

#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct Panel {
    source: [f32; 4],
    placement: [f32; 4],
}
impl Panel {
    fn new(source: [f32; 4], x: f32, y: f32, lift: f32, scale: f32) -> Self {
        Self {
            source,
            placement: [x, y, lift, scale],
        }
    }
    fn map(self, p: Vec2) -> Option<Vec2> {
        let [x, y, w, h] = self.source;
        let [cx, cy, _, scale] = self.placement;
        if scale == 0. {
            return None;
        }
        let q = (p - vec2(cx, cy)) / scale + vec2(w, h) * 0.5;
        (q.cmpge(Vec2::ZERO).all() && q.cmple(vec2(w, h)).all()).then_some(q + vec2(x, y))
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct Layout {
    center: [f32; 4], // xyz, width in metres
    normal: [f32; 4], // xyz, Acorn stage (zero for other games)
    body: [f32; 4],
    cursor: [f32; 4], // logical x/y, geometry type, 1 golf, 2 pinball, 3 scope, 4 marble, 5 rally
    pub(super) transition: [f32; 4],
    palette: [[f32; 4]; 4],
    panels: [Panel; 4], // popup, home, header or side panel, footer
}
const PRISM_COURT: [f32; 4] = [0., 0., 930., 800.];

impl Layout {
    pub fn pinball(self) -> bool {
        self.cursor[3] == 2.
    }
    pub fn tabletop(&self) -> bool {
        self.cursor[3] == 5.
    }
    pub fn in_scope(&self) -> bool {
        self.cursor[3] == 3.
    }
    pub fn blink(self) -> f32 {
        self.transition[2]
    }
    pub fn on_course(&self) -> bool {
        self.cursor[3] == 1.
    }
    pub fn new(screen: Screen, layers: &Layers, mouse: Vec2) -> Self {
        let desk = matches!(screen, Screen::Solitaire | Screen::Reef);
        let mut l = Self {
            center: if desk {
                [0., -0.317, -0.77, 0.96]
            } else {
                [0., -0.13, -1.65, 1.92]
            },
            normal: if desk {
                [0., 0.8660254, 0.5, 0.]
            } else {
                [0., 0., 1., layers.ascent.map_or(0., |i| (i + 1) as f32)]
            },
            cursor: [
                mouse.x,
                mouse.y,
                match screen {
                    Screen::Solitaire => 1.,
                    Screen::Reef => 2.,
                    _ => 0.,
                },
                if layers.scope.is_some() {
                    3.
                } else {
                    f32::from(layers.golf.is_some())
                },
            ],
            transition: [
                layers.transition[0],
                layers.transition[1],
                layers.golf.as_ref().map_or(0., |w| w.blink),
                0.,
            ],
            body: [0., 0., 1200., 800.],
            ..Default::default()
        };
        if let Some(i) = layers.ascent {
            let (sky, light, far, near) = crate::climb::PALETTES[i];
            l.palette = [sky, light, far, near].map(|rgb| {
                [
                    (rgb >> 16) as f32 / 255.,
                    ((rgb >> 8) & 255) as f32 / 255.,
                    (rgb & 255) as f32 / 255.,
                    1.,
                ]
            });
        }
        if layers.marble.is_some() {
            l.cursor[3] = 4.;
            l.center[3] = 2.22;
        }
        if screen == Screen::Pinball {
            if let Some(table) = layers.pinball {
                l.cursor[2] = (table + 1) as f32;
                let (sin, cos) = crate::pinball::PITCH.sin_cos();
                l.center = [0., -0.405, -0.88, 1200. / crate::pinball::UNITS_PER_METRE];
                l.normal = [0., cos, sin, 0.];
                l.cursor[3] = 2.;
                l.body = [367., 8., 466., 784.];
            }
            return l;
        }
        if screen == Screen::Racing {
            if let Some(table) = &layers.rally {
                l.cursor[3] = 5.;
                l.cursor[2] = table.players as f32;
                l.center = table.scoreboard();
                l.body = [0., 0., 1200., 79.];
                l.palette[0] = [table.size.x, table.size.y, f32::from(table.countdown), 0.];
                for i in 0..table.players {
                    l.panels[i].source = table.player_panel(i);
                }
            }
            return l;
        }
        if screen == Screen::Launcher {
            if layers.about {
                l.body = [117., 55., 966., 690.];
                l.center[2] += 0.12;
            }
            return l;
        }
        if let Some(rect) = layers.popup {
            let [x, y, w, h] = rect;
            l.panels[0] = Panel::new(
                rect,
                x + w * 0.5,
                y + h * 0.5,
                if desk { 0.056 } else { 0.145 },
                1.,
            );
        }
        let lift = if desk { 0.033 } else { 0.092 };
        if screen == Screen::Prism {
            l.body = PRISM_COURT;
            l.panels[2] = Panel::new([930., 0., 270., 800.], 1092., 400., lift, 0.96);
            return l;
        }
        let (top, bottom) = match screen {
            Screen::Solitaire => (102., 710.),
            Screen::Reef => (148., 750.),
            Screen::Shooter => (86., 760.),
            Screen::Cabinet(Kind::Marble) => (84., 700.),
            _ => (84., 750.),
        };
        l.body = if screen == Screen::Cabinet(Kind::Coil) {
            // Only the actual checkered board and its wooden fence.
            [132., 145., 936., 544.]
        } else {
            [0., top, 1200., bottom - top]
        };
        l.panels[1] = Panel::new(
            [10., 22., 52., 52.],
            -25.,
            top * 0.5 - 18.,
            lift * 1.2,
            1.48,
        );
        if screen == Screen::Solitaire && layers.popup.is_some() {
            if layers.hide_home {
                l.panels[1] = Panel::default();
            }
            return l;
        }
        l.panels[2] = if screen == Screen::Reef {
            // Keep the flag counter below Home, without duplicating Home.
            Panel::new([0., 0., 1200., top], 636., top * 0.5 - 19., lift, 0.96)
        } else {
            Panel::new([70., 0., 1130., top], 628., top * 0.5 - 19., lift, 0.98)
        };
        l.panels[3] = Panel::new(
            [0., bottom, 1200., 800. - bottom],
            600.,
            (bottom + 800.) * 0.5 + if desk { 37. } else { 18. },
            lift,
            0.98,
        );
        if layers.marble.is_some() {
            // Keep the route and controls above the approaching bridges.
            l.panels[1].placement[1] = -56.;
            l.panels[2].placement[1] = -56.;
            l.panels[3].placement[1] = 39.;
        }
        l
    }

    pub(super) fn axes(self) -> (Vec3, Vec3, Vec3) {
        let center = Vec4::from_array(self.center).truncate();
        let n = Vec4::from_array(self.normal).truncate();
        (center, n, Vec3::X.cross(n))
    }

    // Project each layer back onto the board from each eye.
    pub fn relief(self, eye: Vec3) -> [f32; 4] {
        let (center, normal, down) = self.axes();
        let width = self.center[3];
        let scale = eye.dot(normal) / center.dot(normal);
        // Anchor the artwork to the centre seat, including on inclined desks.
        [
            -2. * eye.x / width,
            3. * (eye - center * scale).dot(down) / width,
            scale,
            (eye - center).dot(normal),
        ]
    }

    pub fn hit(self, origin: Vec3, dir: Vec3) -> Option<(Vec2, bool)> {
        let (center, n, down) = self.axes();
        let facing = dir.dot(n);
        if facing >= -0.0001 {
            return None;
        }
        let point = |lift: f32| {
            let t = ((center - origin).dot(n) + lift) / facing;
            let v = origin + dir * t - center;
            (t > 0.).then_some(vec2(600., 400.) + vec2(v.x, v.dot(down)) * (1200. / self.center[3]))
        };
        if self.tabletop() {
            let p = point(0.)?;
            return (crate::launcher::HOME.hit(p)
                || crate::launcher::hit(p, 1120., 39., 116., 46.))
            .then_some((p, true));
        }
        for (index, panel) in self.panels.into_iter().enumerate() {
            if let Some(p) = point(panel.placement[2]).and_then(|p| panel.map(p)) {
                if index == 1 && p.distance(vec2(36., 48.)) > 25. {
                    return None;
                }
                if index == 2 && self.cursor[2] == 2. && p.x < 70. && p.y < 86. {
                    return None;
                }
                return Some((p, true));
            }
        }
        let [x, y, w, h] = self.body;
        let p = point(0.)?;
        // Prism keeps Home in the court margin, outside the detachable sidebar.
        let control = self.body == PRISM_COURT && crate::prism::HOME.hit(p);
        (p.cmpge(vec2(x, y)).all() && p.cmple(vec2(x + w, y + h)).all()).then_some((p, control))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desk_rays_play_cards_and_reach_reef_tiles() {
        let aim = |screen, p: Vec2| {
            let l = Layout::new(screen, &Layers::default(), Vec2::ZERO);
            let (center, _, down) = l.axes();
            let origin = glam::vec3(0.15, -0.12, -0.21);
            let target =
                center + (Vec3::X * (p.x - 600.) + down * (p.y - 400.)) * l.center[3] / 1200.;
            let (logical, control) = l.hit(origin, target - origin).unwrap();
            assert!(!control);
            logical
        };
        let mut cards = crate::solitaire::play::Play::new(15);
        cards.tick(2.);
        cards.pointer(aim(Screen::Solitaire, vec2(144., 207.)));
        assert!(cards.interactive());
        cards.down(false);
        cards.up();
        assert_eq!(cards.moves(), 1);
        for level in 0..3 {
            let mut reef = crate::reef::Reef::preview(level);
            reef.pointer(aim(Screen::Reef, vec2(600., 447.)));
            assert!(reef.interactive());
        }
    }

    #[test]
    fn prism_home_is_a_control_but_the_court_is_not() {
        let layout = Layout::new(Screen::Prism, &Layers::default(), Vec2::ZERO);
        let (center, _, down) = layout.axes();
        for (p, expected) in [(crate::prism::HOME.0, true), (vec2(472., 400.), false)] {
            let target =
                center + (Vec3::X * (p.x - 600.) + down * (p.y - 400.)) * layout.center[3] / 1200.;
            let (hit, control) = layout.hit(Vec3::ZERO, target).unwrap();
            assert!(p.abs_diff_eq(hit, 0.02));
            assert_eq!(control, expected);
        }
    }

    #[test]
    fn point_at_controls_on_each_plane() {
        for screen in [
            Screen::Climb,
            Screen::Solitaire,
            Screen::Reef,
            Screen::Prism,
            Screen::Cabinet(Kind::Coil),
            Screen::Cabinet(Kind::Marble),
        ] {
            let mut layers = Layers::default();
            if screen == Screen::Cabinet(Kind::Marble) {
                layers.marble = Some(Vec::new());
            }
            layers.popup = Some([300., 300., 600., 200.]);
            let l = Layout::new(screen, &layers, Vec2::ZERO);
            let (center, n, down) = l.axes();
            for panel in l.panels {
                let [x, y, lift, scale] = panel.placement;
                if scale == 0. {
                    continue;
                }
                let origin = glam::vec3(0.15, -0.13, -0.17);
                let target = center
                    + n * lift
                    + (Vec3::X * (x - 600.) + down * (y - 400.)) * l.center[3] / 1200.;
                let (p, ui) = l.hit(origin, target - origin).unwrap();
                let [u, v, w, h] = panel.source;
                assert!(
                    ui && p.abs_diff_eq(vec2(u + w * 0.5, v + h * 0.5), 0.02),
                    "{p:?}"
                );
            }
        }
    }
}
