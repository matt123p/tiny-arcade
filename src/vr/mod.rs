//! Seated OpenXR presentation. The simulation and UI run once per frame.
mod backend;
mod golf;
mod input;
mod layout;
mod scores;
use crate::{
    Screen,
    audio::Audio,
    cabinets::Kind,
    render::{Gpu, Scene, texture},
};
pub use backend::{Detection, start};
use glam::{Quat, Vec2, Vec3};
pub(crate) use input::Hands;
use layout::Layout;
use openxr as xr;
use wgpu::{self as g, util::DeviceExt};
const STEREO: xr::ViewConfigurationType = xr::ViewConfigurationType::PRIMARY_STEREO;
pub const BOARD: [u32; 2] = [1536, 1024];

#[derive(Clone, Copy)]
#[repr(u8)]
enum Room {
    Nova,
    Volt,
    Prism,
    Quarry,
    Ember,
    Desk,
    Reef,
    Garden,
}
fn room(screen: Screen) -> Room {
    match screen {
        Screen::Pinball | Screen::Shooter | Screen::Launcher => Room::Nova,
        Screen::Cabinet(Kind::Siege | Kind::Volt | Kind::Marble | Kind::Flux) => Room::Volt,
        Screen::Prism => Room::Prism,
        Screen::Cabinet(Kind::Quarry) => Room::Quarry,
        Screen::Cabinet(Kind::Ferry) => Room::Ember,
        Screen::Solitaire => Room::Desk,
        Screen::Racing | Screen::Golf => Room::Garden,
        Screen::Reef => Room::Reef,
        Screen::Climb | Screen::Cabinet(Kind::Coil) | Screen::Crossing => Room::Garden,
    }
}

// Keep the playfield level even when recentering while looking down.
struct Seat {
    center: Vec3,
    inverse_yaw: Quat,
}
fn position(p: xr::Posef) -> Vec3 {
    Vec3::new(p.position.x, p.position.y, p.position.z)
}
impl Seat {
    fn new(left: xr::Posef, right: xr::Posef) -> Self {
        let forward = rotation(left) * Vec3::NEG_Z + rotation(right) * Vec3::NEG_Z;
        Self {
            center: (position(left) + position(right)) * 0.5,
            inverse_yaw: Quat::from_rotation_y(forward.x.atan2(-forward.z)),
        }
    }
}

pub struct Vr {
    wall: scores::Wall,
    actions: Option<input::Actions>,
    pub hands: Hands,
    focused: bool,
    seat: Option<Seat>,
    device: g::Device,
    images: Vec<[g::TextureView; 2]>,
    chain: xr::Swapchain<xr::Vulkan>,
    session: xr::Session<xr::Vulkan>,
    wait: xr::FrameWaiter,
    stream: xr::FrameStream<xr::Vulkan>,
    space: xr::Space,
    instance: xr::Instance,
    renderer: Renderer,
    running: bool,
    start: std::time::Instant,
    rect: xr::Rect2Di,
}
impl Drop for Vr {
    fn drop(&mut self) {
        // Release pending framebuffer references before OpenXR frees its images.
        self.images.clear();
        self.device.poll(g::Maintain::Wait);
    }
}
impl Vr {
    pub fn recenter(&mut self) {
        self.seat = None;
    }

    pub fn draw(
        &mut self,
        gpu: &Gpu,
        scene: &mut Scene,
        mirror: &g::Texture,
        screen: Screen,
        audio: Option<&Audio>,
        mouse: Vec2,
    ) -> xr::Result<bool> {
        let layout = Layout::new(screen, &scene.layers, mouse);
        self.renderer.layers(gpu, scene);
        let mut events = xr::EventDataBuffer::new();
        while let Some(event) = self.instance.poll_event(&mut events)? {
            match event {
                xr::Event::SessionStateChanged(e) => {
                    self.focused = e.state() == xr::SessionState::FOCUSED;
                    if !self.focused {
                        self.wall.cancel_input();
                    }
                    match e.state() {
                        xr::SessionState::READY => {
                            self.session.begin(STEREO)?;
                            self.running = true;
                        }
                        xr::SessionState::STOPPING => {
                            self.session.end()?;
                            self.running = false;
                        }
                        xr::SessionState::EXITING | xr::SessionState::LOSS_PENDING => {
                            return Ok(false);
                        }
                        _ => {}
                    }
                }
                xr::Event::InstanceLossPending(_) => return Ok(false),
                _ => {}
            }
        }
        let extent = crate::render::extent(mirror.width(), mirror.height());
        self.renderer.draw(
            gpu,
            &mirror.create_view(&Default::default()),
            Camera {
                layout,
                params: [-1., extent.x / 1200., extent.y / 800., 0.],
                ..Default::default()
            },
            true,
        );
        let previous = std::mem::take(&mut self.hands);
        if !self.running {
            return Ok(true);
        }
        let frame = self.wait.wait()?;
        self.stream.begin()?;
        let time = frame.predicted_display_time;
        let blend = xr::EnvironmentBlendMode::OPAQUE;
        let (state, views) = self.session.locate_views(STEREO, time, &self.space)?;
        if !frame.should_render
            || views.len() != 2
            || !state.contains(
                xr::ViewStateFlags::ORIENTATION_VALID | xr::ViewStateFlags::POSITION_VALID,
            )
        {
            self.wall.cancel_input();
            self.stream.end(time, blend, &[])?;
            return Ok(true);
        }
        let index = self.chain.acquire_image()? as usize;
        self.chain.wait_image(xr::Duration::INFINITE)?;
        let elapsed = self.start.elapsed().as_secs_f32();
        self.wall.advance(elapsed);
        let seat = self
            .seat
            .get_or_insert_with(|| Seat::new(views[0].pose, views[1].pose));
        if self.focused
            && let Some(actions) = &mut self.actions
        {
            match actions.sample(
                &self.session,
                input::TrackingFrame {
                    base: &self.space,
                    time,
                    seat,
                },
                layout,
                screen == Screen::Launcher,
                &mut self.wall,
            ) {
                Ok(hands) => self.hands = hands,
                Err(e) => {
                    eprintln!("OpenXR input disabled: {e}");
                    self.actions = None;
                }
            }
            if self.hands.recenter && !previous.recenter {
                *seat = Seat::new(views[0].pose, views[1].pose);
                self.hands.pointer = None;
            }
        }
        let level = audio.map_or(0., |a| {
            let [left, right] = [views[0].pose, views[1].pose];
            let orientation = seat.inverse_yaw * rotation(left).slerp(rotation(right), 0.5);
            let cabinet =
                (screen == Screen::Pinball && scene.layers.pinball.is_some()).then(|| {
                    let (center, normal, _) = layout.axes();
                    crate::audio::spatial::Cabinet {
                        head: seat.inverse_yaw
                            * ((position(left) + position(right)) * 0.5 - seat.center),
                        rotation: orientation,
                        center,
                        normal,
                    }
                });
            a.music.spatialize(orientation * Vec3::X, cabinet)
        });
        self.renderer.prepare_cabinet(gpu, scene, layout);
        for (i, &view) in views.iter().enumerate() {
            let p = seat.inverse_yaw * (position(view.pose) - seat.center);
            let f = view.fov;
            if scene.layers.has_relief
                && scene.layers.hardware.is_none()
                && screen != Screen::Launcher
            {
                gpu.vr_relief(scene, &self.renderer.board, layout.relief(p));
            }
            let camera = Camera {
                layout,
                rotation: (seat.inverse_yaw * rotation(view.pose)).to_array(),
                eye: [p.x, p.y, p.z, 0.],
                slopes: [
                    f.angle_left.tan(),
                    f.angle_right.tan(),
                    f.angle_up.tan(),
                    f.angle_down.tan(),
                ],
                scores: self.wall.display(),
                params: [room(screen) as u8 as f32, elapsed, level, 1.],
            };
            self.renderer.eye(
                gpu,
                &self.images[index][i],
                camera,
                &scene.layers,
                [
                    self.rect.extent.width as u32,
                    self.rect.extent.height as u32,
                ],
                i == 0,
            );
        }
        self.chain.release_image()?;
        let layers = [0, 1].map(|i| {
            let view = views[i];
            xr::CompositionLayerProjectionView::new()
                .pose(view.pose)
                .fov(view.fov)
                .sub_image(
                    xr::SwapchainSubImage::new()
                        .swapchain(&self.chain)
                        .image_array_index(i as _)
                        .image_rect(self.rect),
                )
        });
        self.stream.end(
            time,
            blend,
            &[&xr::CompositionLayerProjection::new()
                .space(&self.space)
                .views(&layers)],
        )?;
        Ok(true)
    }
}
fn rotation(p: xr::Posef) -> Quat {
    let q = p.orientation;
    Quat::from_xyzw(q.x, q.y, q.z, q.w)
}
#[repr(C)]
#[derive(Default, Clone, Copy, bytemuck::Zeroable, bytemuck::Pod)]
struct Camera {
    rotation: [f32; 4],
    eye: [f32; 4],
    slopes: [f32; 4],
    params: [f32; 4],
    layout: Layout,
    scores: scores::Display,
}
struct Renderer {
    world: std::cell::OnceCell<golf::WorldRenderer>,
    hardware: std::cell::OnceCell<(golf::WorldRenderer, g::TextureView)>,
    track: std::cell::OnceCell<(golf::WorldRenderer, g::TextureView)>,
    landscape: g::TextureView,
    eye_format: g::TextureFormat,
    scores: g::Texture,
    score_view: g::TextureView,
    backbox: std::cell::RefCell<Option<(usize, g::TextureView)>>,
    board: g::TextureView,
    overlay: g::TextureView,
    sampler: g::Sampler,
    eyes: g::RenderPipeline,
    mirror: g::RenderPipeline,
}
impl Renderer {
    fn new(gpu: &Gpu, format: g::TextureFormat) -> Self {
        let device = &gpu.device;
        let layer = || {
            device
                .create_texture(&texture(
                    [BOARD[0], BOARD[1], 1],
                    gpu.format,
                    g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING,
                ))
                .create_view(&Default::default())
        };
        let shader = device.create_shader_module(g::ShaderModuleDescriptor {
            label: Some("VR room"),
            source: g::ShaderSource::Wgsl(
                concat!(
                    include_str!("../smoke.wgsl"),
                    include_str!("panorama.wgsl"),
                    include_str!("room.wgsl")
                )
                .into(),
            ),
        });
        let pipeline = |format: g::TextureFormat| {
            device.create_render_pipeline(&g::RenderPipelineDescriptor {
                label: Some("VR room"),
                layout: None,
                vertex: g::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(g::FragmentState {
                    module: &shader,
                    entry_point: Some("fs"),
                    targets: &[Some(format.into())],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview: None,
                cache: None,
            })
        };
        let sampler = device.create_sampler(&g::SamplerDescriptor {
            mag_filter: g::FilterMode::Linear,
            min_filter: g::FilterMode::Linear,
            ..Default::default()
        });
        let scores = device.create_texture(&texture(
            scores::SIZE,
            g::TextureFormat::Rgba8Unorm,
            g::TextureUsages::COPY_DST | g::TextureUsages::TEXTURE_BINDING,
        ));
        Self {
            world: Default::default(),
            hardware: Default::default(),
            track: Default::default(),
            landscape: gpu.circuit.create_view(&Default::default()),
            eye_format: format,
            score_view: scores.create_view(&Default::default()),
            backbox: Default::default(),
            scores,
            board: layer(),
            overlay: layer(),
            sampler,
            eyes: pipeline(format),
            mirror: pipeline(gpu.format),
        }
    }
    fn layers(&self, gpu: &Gpu, scene: &Scene) {
        gpu.vr_layers(scene, &self.board, &self.overlay);
        let Some(id) = scene.layers.pinball else {
            return;
        };
        let mut cached = self.backbox.borrow_mut();
        if cached.as_ref().is_some_and(|(table, _)| *table == id) {
            return;
        }
        let print = crate::pinball::backbox(&gpu.fonts, id);
        let glass = gpu.device.create_texture(&texture(
            [print.width(), print.height(), 1],
            g::TextureFormat::Rgba8Unorm,
            g::TextureUsages::COPY_DST | g::TextureUsages::TEXTURE_BINDING,
        ));
        gpu.upload(&glass, &print);
        *cached = Some((id, glass.create_view(&Default::default())));
    }
    fn prepare_cabinet(&self, gpu: &Gpu, scene: &mut Scene, layout: Layout) {
        if scene.layers.pinball.is_some() {
            scene.layers.hardware = Some(scene.pinball_hardware(layout.axes()));
            // Repaint the deck without hardware after the mirror has consumed it.
            gpu.vr_relief(scene, &self.board, [0., 0., 0., -1.]);
        }
    }
    fn draw(&self, gpu: &Gpu, target: &g::TextureView, camera: Camera, mirror: bool) {
        let pipeline = if mirror { &self.mirror } else { &self.eyes };
        let device = &gpu.device;
        let buffer = device.create_buffer_init(&g::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::bytes_of(&camera),
            usage: g::BufferUsages::UNIFORM,
        });
        let cached = self.backbox.borrow();
        let course = (if camera.layout.pinball() {
            &self.hardware
        } else {
            &self.track
        })
        .get()
        .map_or(&self.board, |(_, view)| view);
        let glass = cached.as_ref().map_or(&self.board, |(_, view)| view);
        let bind = device.create_bind_group(&g::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                g::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                },
                g::BindGroupEntry {
                    binding: 1,
                    resource: g::BindingResource::TextureView(&self.board),
                },
                g::BindGroupEntry {
                    binding: 6,
                    resource: g::BindingResource::TextureView(course),
                },
                g::BindGroupEntry {
                    binding: 7,
                    resource: g::BindingResource::TextureView(&self.landscape),
                },
                g::BindGroupEntry {
                    binding: 5,
                    resource: g::BindingResource::TextureView(glass),
                },
                g::BindGroupEntry {
                    binding: 4,
                    resource: g::BindingResource::TextureView(&self.score_view),
                },
                g::BindGroupEntry {
                    binding: 3,
                    resource: g::BindingResource::TextureView(&self.overlay),
                },
                g::BindGroupEntry {
                    binding: 2,
                    resource: g::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    ops: g::Operations {
                        load: g::LoadOp::Clear(g::Color::BLACK),
                        store: g::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &bind, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([encoder.finish()]);
    }
}

pub fn preview(gpu: &Gpu, scene: Scene, game: &str, eye: f32) -> tiny_skia::Pixmap {
    let screen = match game {
        "pinball" => Screen::Pinball,
        "flux" => Screen::Cabinet(Kind::Flux),
        "marble" => Screen::Cabinet(Kind::Marble),
        "siege" => Screen::Cabinet(Kind::Siege),
        "volt" => Screen::Cabinet(Kind::Volt),
        "quarry" => Screen::Cabinet(Kind::Quarry),
        "ferry" => Screen::Cabinet(Kind::Ferry),
        "prism" | "breakout" | "shield" => Screen::Prism,
        "solo" | "duo" | "trio" | "race" | "garage" | "courses" | "grid" | "tabletop"
        | "results" | "pause" => Screen::Racing,
        "golf" => Screen::Golf,
        "reef" => Screen::Reef,
        "climb" | "ascent" => Screen::Climb,
        "coil" | "cargo" => Screen::Cabinet(Kind::Coil),
        "crossing" | "puddle" => Screen::Crossing,
        "launcher" | "about" => Screen::Launcher,
        "patrol" | "battle" | "initials" | "patrol-scores" => Screen::Shooter,
        _ => Screen::Solitaire,
    };
    let tabletop = scene.layers.rally.is_some();
    let pitch = if tabletop {
        -0.47
    } else if scene.layers.scope.is_some() {
        0.
    } else if scene.layers.pinball.is_some() {
        -0.425
    } else if scene.layers.golf.is_some() {
        -0.35
    } else if matches!(screen, Screen::Solitaire | Screen::Reef) {
        -0.56
    } else {
        -0.08
    };
    Preview::new(gpu, 1200, 800).frame(
        gpu,
        scene,
        screen,
        View {
            eye: Vec3::X * eye
                + if tabletop {
                    Vec3::new(0., 0.14, 0.32)
                } else {
                    Vec3::ZERO
                },
            rotation: Quat::from_rotation_x(pitch),
            half_height: 0.78,
            time: 4.,
            level: 0.4,
        },
    )
}

// A reusable single-eye view of the same scene and room as the headset.
pub(crate) struct Preview {
    renderer: Renderer,
    target: g::Texture,
}
pub(crate) struct View {
    pub eye: Vec3,
    pub rotation: Quat,
    pub half_height: f32,
    pub time: f32,
    pub level: f32,
}
impl Preview {
    pub fn new(gpu: &Gpu, w: u32, h: u32) -> Self {
        Self {
            renderer: Renderer::new(gpu, gpu.format),
            target: gpu.device.create_texture(&texture(
                [w, h, 1],
                gpu.format,
                g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC,
            )),
        }
    }
    pub fn frame(
        &self,
        gpu: &Gpu,
        mut scene: Scene,
        screen: Screen,
        view: View,
    ) -> tiny_skia::Pixmap {
        let layout = Layout::new(screen, &scene.layers, Vec2::splat(-500.));
        self.renderer.layers(gpu, &scene);
        self.renderer.prepare_cabinet(gpu, &mut scene, layout);
        if scene.layers.has_relief && scene.layers.hardware.is_none() && screen != Screen::Launcher
        {
            gpu.vr_relief(&scene, &self.renderer.board, layout.relief(view.eye));
        }
        let h = view.half_height;
        let w = h * self.target.width() as f32 / self.target.height() as f32;
        self.renderer.eye(
            gpu,
            &self.target.create_view(&Default::default()),
            Camera {
                layout,
                rotation: view.rotation.to_array(),
                eye: view.eye.extend(0.).to_array(),
                slopes: [-w, w, h, -h],
                scores: Default::default(),
                params: [room(screen) as u8 as f32, view.time, view.level, 0.],
            },
            &scene.layers,
            [self.target.width(), self.target.height()],
            true,
        );
        gpu.read_pixels(&self.target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs a graphics adapter"]
    fn rally_table_has_stereo_depth_and_tracks_the_viewer() {
        let gpu = futures_lite::future::block_on(Gpu::new(
            &g::Instance::default(),
            None,
            BOARD[0],
            BOARD[1],
        ));
        let preview = Preview::new(&gpu, 1200, 800);
        let mut race = crate::racing::Rally::preview("solo", 0, Some(12.5));
        let render = |race: &mut crate::racing::Rally, eye, yaw, pitch, half_height| {
            let scene = race.render_view(&gpu, BOARD[0], BOARD[1], true);
            let table = scene.layers.rally.as_ref().unwrap();
            let layout = Layout::new(Screen::Racing, &scene.layers, Vec2::ZERO);
            let [_, y, z, width] = table.scoreboard();
            let pause = Vec3::new(520. * width / 1200., y + 361. * width / 1200., z);
            let (p, control) = layout.hit(eye, pause - eye).unwrap();
            assert!(control && p.distance(Vec2::new(1120., 39.)) < 0.01);
            let home = Vec3::new(-564. * width / 1200., y + 352. * width / 1200., z);
            let (p, control) = layout.hit(eye, home - eye).unwrap();
            assert!(control && crate::launcher::HOME.hit(p));
            assert!(layout.hit(eye, Vec3::NEG_Y).is_none());
            preview.frame(
                &gpu,
                scene,
                Screen::Racing,
                View {
                    eye,
                    rotation: Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch),
                    half_height,
                    time: 4.,
                    level: 0.,
                },
            )
        };
        // The front lip should shift further than the rear rail across the eyes.
        let [left, right] = [-0.032, 0.032].map(|x| {
            let image = render(&mut race, Vec3::new(x, 0.14, 0.32), 0., -0.47, 0.78);
            let middle = |row| {
                let mut xs = (0..1200).filter(|&x| {
                    let p = image.pixel(x, row).unwrap();
                    p.red() > 174
                        && p.green() > 96
                        && p.green() < 200
                        && p.blue() < 135
                        && p.red() > p.green() + 40
                });
                let a = xs.next().unwrap();
                let b = xs.next_back().unwrap();
                (a + b) as f32 * 0.5
            };
            [middle(567), middle(328)]
        });
        assert!(left[0] - right[0] > left[1] - right[1] + 8. && left[1] > right[1]);
        let close = render(&mut race, Vec3::new(0.21, -0.14, -0.26), 0.28, -0.71, 0.50);
        close.save_png("target/rally-vr-close.png").unwrap();
        race.viewpoint.move_stick(Vec2::X);
        let side = render(&mut race, Vec3::ZERO, 0., -0.48, 0.72);
        side.save_png("target/rally-vr-side.png").unwrap();
        assert_ne!(side.data(), close.data());
        assert!(
            race.render_view(&gpu, 1200, 800, false)
                .layers
                .rally
                .is_none()
        );
        for mode in ["pause", "garage", "results"] {
            let mut menu = crate::racing::Rally::preview(mode, 0, None);
            assert!(
                menu.render_view(&gpu, BOARD[0], BOARD[1], true)
                    .layers
                    .rally
                    .is_none()
            );
        }
    }

    #[test]
    #[ignore = "needs a graphics adapter"]
    fn marble_clock_and_ball_have_distinct_stereo_depths() {
        let gpu = futures_lite::future::block_on(Gpu::new(
            &g::Instance::default(),
            None,
            BOARD[0],
            BOARD[1],
        ));
        let preview = Preview::new(&gpu, 1200, 800);
        let mut game = crate::cabinets::Cabinet::preview(Kind::Marble, 3, Some(0.8));
        let mut frame = |x, yaw| {
            let scene = game.render_view(&gpu, 1200, 800, true);
            assert!(scene.layers.marble.is_some());
            preview.frame(
                &gpu,
                scene,
                Screen::Cabinet(Kind::Marble),
                View {
                    eye: Vec3::X * x,
                    rotation: Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.08),
                    half_height: 0.78,
                    time: 4.,
                    level: 0.,
                },
            )
        };
        let [left, right] = [-0.032, 0.032].map(|x| {
            let img = frame(x, 0.);
            let center = |y, clock| {
                let mut sum = 0;
                let mut n = 0;
                for u in 520..760 {
                    let p = img.pixel(u, y).unwrap();
                    if if clock {
                        p.red() > 220 && p.green() > 142 && p.blue() < 208
                    } else {
                        p.red() < 110 && p.blue() > 180 && p.green() > 65
                    } {
                        sum += u;
                        n += 1;
                    }
                }
                assert!(n > 4, "missing marble or clock at row {y}");
                sum as f32 / n as f32
            };
            [center(400, false), center(598, true)]
        });
        let ball = left[0] - right[0];
        let clock = left[1] - right[1];
        assert!(
            ball > 16. && clock > ball + 5.,
            "ball {ball}, clock {clock}"
        );
        frame(0.42, 0.31)
            .save_png("target/marble-vr-side.png")
            .unwrap();
        assert!(
            game.render_view(&gpu, 1200, 800, false)
                .layers
                .marble
                .is_none()
        );
    }

    #[test]
    fn recenter_preserves_eye_separation_and_pitch() {
        let yaw = Quat::from_rotation_y(1.1);
        let q = yaw * Quat::from_rotation_x(-0.42);
        let center = Vec3::new(0.5, 1.4, -1.);
        let pose = |offset| {
            let p = center + yaw * Vec3::new(offset, 0., 0.);
            xr::Posef {
                orientation: xr::Quaternionf {
                    x: q.x,
                    y: q.y,
                    z: q.z,
                    w: q.w,
                },
                position: xr::Vector3f {
                    x: p.x,
                    y: p.y,
                    z: p.z,
                },
            }
        };
        let left = pose(-0.032);
        let right = pose(0.032);
        let seat = Seat::new(left, right);
        assert!(seat.center.abs_diff_eq(center, 1e-5));
        assert!(
            (seat.inverse_yaw * rotation(left)).abs_diff_eq(Quat::from_rotation_x(-0.42), 1e-5)
        );
        assert!(
            (seat.inverse_yaw * (position(right) - position(left)))
                .abs_diff_eq(Vec3::X * 0.064, 1e-5)
        );
    }

    #[test]
    #[ignore = "needs a graphics adapter"]
    fn pinball_live_backglasses() {
        use tiny_skia::{FilterQuality, IntRect, Pixmap, PixmapPaint, Transform};
        let gpu = futures_lite::future::block_on(Gpu::new(
            &g::Instance::default(),
            None,
            BOARD[0],
            BOARD[1],
        ));
        let preview = Preview::new(&gpu, 1200, 800);
        let mut heads = Pixmap::new(1640, 496).unwrap();
        let mut fields = Pixmap::new(1410, 960).unwrap();
        let paint = PixmapPaint {
            quality: FilterQuality::Bilinear,
            ..Default::default()
        };
        for id in 0..10 {
            let mut table =
                crate::pinball::Pinball::preview(id + 1, if id == 6 { 4. } else { 2.6 });
            let scene = table.render(&gpu, 1200, 800);
            let desk = gpu.screenshot(scene, BOARD[0], BOARD[1]);
            let w = (470 * BOARD[0] / 1200) as i32;
            let h = BOARD[1] as i32;
            let field = desk
                .clone_rect(
                    IntRect::from_xywh((BOARD[0] as i32 - w) / 2, 0, w as u32, BOARD[1]).unwrap(),
                )
                .unwrap();
            let (x, y) = ((id % 5) as i32, (id / 5) as i32);
            fields.draw_pixmap(
                x * w,
                y * h,
                field.as_ref(),
                &paint,
                Transform::from_scale(282. / w as f32, 480. / h as f32),
                None,
            );
            let mut last = None;
            for _ in 0..2 {
                let scene = table.render_view(&gpu, 1200, 800, true);
                let eye = preview.frame(
                    &gpu,
                    scene,
                    Screen::Pinball,
                    View {
                        eye: Vec3::ZERO,
                        rotation: Quat::from_rotation_x(-0.425),
                        half_height: 0.78,
                        time: 4.,
                        level: 0.4,
                    },
                );
                let image = eye
                    .clone_rect(IntRect::from_xywh(436, 49, 328, 248).unwrap())
                    .unwrap();
                let glass = image
                    .clone_rect(IntRect::from_xywh(29, 76, 270, 84).unwrap())
                    .unwrap();
                if let Some(prev) = last {
                    if id != 9 {
                        assert!(glass != prev, "frozen VR mural on table {id}");
                    }
                } else {
                    heads.draw_pixmap(
                        x * 328,
                        y * 248,
                        image.as_ref(),
                        &paint,
                        Transform::identity(),
                        None,
                    );
                }
                last = Some(glass);
                for _ in 0..18 {
                    table.demo_step();
                }
            }
        }
        fields.save_png("target/pinball-fields.png").unwrap();
        heads.save_png("target/pinball-backglasses.png").unwrap();
    }

    #[test]
    #[ignore = "needs a graphics adapter"]
    fn pinball_cabinet_from_both_eyes_and_an_oblique_seat() {
        let gpu = futures_lite::future::block_on(Gpu::new(
            &g::Instance::default(),
            None,
            BOARD[0],
            BOARD[1],
        ));
        let preview = Preview::new(&gpu, 1200, 800);
        let mut game = crate::pinball::Pinball::preview(4, 2.6);
        let mut frames = vec![];
        for (x, y, yaw, name) in [
            (-0.032, 0., 0., "left"),
            (0.032, 0., 0., "right"),
            (0.42, 0., 0.41, "side"),
            (0., -0.25, 0., "low"),
        ] {
            let scene = game.render_view(&gpu, 1200, 800, true);
            assert!(
                scene.layers.has_relief
                    && scene.layers.pinball == Some(3)
                    && scene.fits_vertex_buffer()
            );
            let frame = preview.frame(
                &gpu,
                scene,
                Screen::Pinball,
                View {
                    eye: Vec3::new(x, y, 0.),
                    rotation: Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.425 - y),
                    half_height: 0.78,
                    time: 4.,
                    level: 0.4,
                },
            );
            frame.save_png(format!("target/pin-vr-{name}.png")).unwrap();
            frames.push(frame);
        }
        for two in frames.windows(2) {
            assert!(two[0].data() != two[1].data());
        }
        // A bright test target just in front of the backbox. From this low
        // seat its rays reach deck height beyond the edge of the playfield.
        let mut scene = Scene::level_arcade(1200, 800);
        scene.layers.pinball = Some(3);
        scene.relief_triangle(
            [
                Vec3::new(560., 65., 0.),
                Vec3::new(640., 65., 0.),
                Vec3::new(600., 65., 0.),
            ],
            [[1., 0., 1., 1.]; 3],
            [65., 65., 115.],
        );
        scene.controls(true);
        let image = preview.frame(
            &gpu,
            scene,
            Screen::Pinball,
            View {
                eye: Vec3::new(0., -0.25, 0.),
                rotation: Quat::from_rotation_x(-0.175),
                half_height: 0.78,
                time: 0.,
                level: 0.,
            },
        );
        let target_pixels = image
            .pixels()
            .iter()
            .filter(|p| p.red() == 255 && p.green() == 0 && p.blue() == 255)
            .count();
        assert!(
            target_pixels > 100,
            "missing raised target: {target_pixels} pixels"
        );
    }
    #[test]
    #[ignore = "needs a graphics adapter"]
    fn layered_games_shift_scenery_and_play_independently() {
        let gpu = futures_lite::future::block_on(Gpu::new(
            &g::Instance::default(),
            None,
            BOARD[0],
            BOARD[1],
        ));
        let preview = Preview::new(&gpu, 1200, 800);
        for (kind, name) in [(Kind::Volt, "volt"), (Kind::Flux, "flux")] {
            let mut game = crate::cabinets::Cabinet::preview(kind, 1, Some(5.));
            let [left, right] = [-0.032, 0.032].map(|x| {
                let scene = game.render_view(&gpu, 1200, 800, true);
                assert!(scene.layers.has_relief);
                preview.frame(
                    &gpu,
                    scene,
                    Screen::Cabinet(kind),
                    View {
                        eye: Vec3::X * x,
                        rotation: Quat::from_rotation_x(-0.08),
                        half_height: 0.78,
                        time: 4.,
                        level: 0.,
                    },
                )
            });
            left.save_png(format!("target/{name}-layered.png")).unwrap();
            assert_ne!(left.data(), right.data());
        }
    }

    #[test]
    #[ignore = "needs a graphics adapter"]
    fn planes_and_local_height_change_disparity_independently_of_draw_order() {
        let gpu = futures_lite::future::block_on(Gpu::new(
            &g::Instance::default(),
            None,
            BOARD[0],
            BOARD[1],
        ));
        let mut scene = Scene::level_arcade(BOARD[0], BOARD[1]);
        for (y, z, height, plane) in [
            (100., 0., 0., 0.),
            (250., 180., 0., 0.),
            (400., 0., 15., 0.),
            (550., 0., 0., -100.),
            (700., 0., 0., 30.),
        ] {
            scene.stereo_plane(plane);
            scene.relief_triangle(
                [
                    Vec3::new(550., y - 50., z),
                    Vec3::new(650., y - 50., z),
                    Vec3::new(550., y + 50., z),
                ],
                [[1., 0., 0., 1.]; 3],
                [height; 3],
            );
        }
        let layout = Layout::new(Screen::Shooter, &scene.layers, Vec2::ZERO);
        let target = gpu.device.create_texture(&texture(
            [BOARD[0], BOARD[1], 1],
            gpu.format,
            g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC,
        ));
        let view = target.create_view(&Default::default());
        let renderer = Renderer::new(&gpu, gpu.format);
        gpu.vr_layers(&scene, &view, &renderer.overlay);
        // Exaggerate the eye separation so even shallow relief spans several pixels.
        let [left, right] = [-0.24, 0.24].map(|x| {
            gpu.vr_relief(&scene, &view, layout.relief(Vec3::X * x));
            let img = gpu.read_pixels(&target);
            [128, 320, 512, 704, 896].map(|y| {
                (650..770)
                    .find(|&u| img.pixel(u, y).unwrap().red() > 150)
                    .unwrap()
            })
        });
        assert_eq!(left[..2], right[..2]);
        assert_eq!(left[0], left[1]);
        assert!(left[2] > right[2]);
        assert!(left[3] < right[3] && left[4] > right[4]);
    }

    #[test]
    #[ignore = "needs a graphics adapter"]
    fn stereo_rooms_render_distinct_views() {
        let gpu = futures_lite::future::block_on(Gpu::new(
            &g::Instance::default(),
            None,
            BOARD[0],
            BOARD[1],
        ));
        let format = g::TextureFormat::Rgba8UnormSrgb;
        let renderer = Renderer::new(&gpu, format);
        let mut scene = Scene::arcade(BOARD[0], BOARD[1], false);
        for (y, z) in [(250., 0.), (550., 100.)] {
            scene.triangle(
                [
                    Vec3::new(540., y - 60., z),
                    Vec3::new(660., y - 60., z),
                    Vec3::new(600., y + 60., z),
                ],
                [1., 0., 0., 1.],
            );
        }
        let layout = Layout::new(Screen::Climb, &scene.layers, Vec2::splat(-500.));
        gpu.vr_layers(&scene, &renderer.board, &renderer.overlay);
        let target = gpu.device.create_texture(&texture(
            [224, 160, 1],
            format,
            g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC,
        ));
        let render_eye = |id: u8, x: f32, seconds: f32, pitch: f32| {
            let layout = if id == Room::Desk as u8 || id == Room::Reef as u8 {
                Layout::new(Screen::Reef, &scene.layers, Vec2::splat(-500.))
            } else {
                layout
            };
            renderer.draw(
                &gpu,
                &target.create_view(&Default::default()),
                Camera {
                    rotation: Quat::from_rotation_x(pitch).to_array(),
                    eye: [x, 0., 0., 0.],
                    slopes: [-1.1, 1.1, 0.8, -0.8],
                    layout,
                    scores: Default::default(),
                    params: [id as f32, seconds, 0.4, 1.],
                },
                false,
            );
            gpu.read_pixels(&target)
        };
        for id in 0..=Room::Garden as u8 {
            let eyes = [-0.032, 0.032].map(|x| render_eye(id, x, 4., -0.25));
            assert_ne!(eyes[0].data(), eyes[1].data(), "room {id}");
        }
        // Different draw depths must have identical horizontal disparity.
        for x in [-0.032, 0.032] {
            let eye = render_eye(Room::Nova as u8, x, 4., 0.);
            let edges = [73, 102].map(|y| {
                (92..132)
                    .find(|&u| eye.pixel(u, y).unwrap().red() > 150)
                    .unwrap()
            });
            assert!(edges[0].abs_diff(edges[1]) <= 1);
        }
        let [clear, later, rain] =
            [4., 12., 1170.].map(|t| render_eye(Room::Desk as u8, 0., t, 0.));
        assert_ne!(rows(&clear, 85, 94), rows(&later, 85, 94), "lake ripples");
        assert_ne!(rows(&clear, 48, 70), rows(&rain, 48, 70), "shower");

        // With the same board and head pose, only the surroundings move.
        let [early, late] = [4., 12.].map(|t| render_eye(Room::Garden as u8, 0., t, 0.));
        fn rows(img: &tiny_skia::Pixmap, start: usize, end: usize) -> &[u8] {
            &img.data()[start * 224 * 4..end * 224 * 4]
        }
        assert_ne!(rows(&early, 0, 32), rows(&late, 0, 32), "sky");
        assert_ne!(rows(&early, 134, 160), rows(&late, 134, 160), "meadow");
        for y in 57..120 {
            let offset = (y * 224 + 60) * 4;
            assert_eq!(
                &early.data()[offset..offset + 104 * 4],
                &late.data()[offset..offset + 104 * 4]
            );
        }
    }
}
