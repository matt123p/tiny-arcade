// A depth-tested world pass replaces the arcade board only during a round.
// Upload one mesh per predicted frame and reuse it for both eye projections.
use super::*;
use crate::render::WorldVertex as Vertex;
struct Mesh<'a> {
    vertices: &'a [Vertex],
    origin: Vec3,
    sky: [f32; 3],
    scope: bool,
    floating: bool,
}
pub(super) struct WorldRenderer {
    pipeline: g::RenderPipeline,
    depth: g::TextureView,
    vertices: g::Buffer,
    linear: g::Sampler,
}
impl WorldRenderer {
    pub fn new(
        gpu: &Gpu,
        format: g::TextureFormat,
        size: [u32; 2],
        blend: Option<g::BlendState>,
    ) -> Self {
        let d = &gpu.device;
        let shader = d.create_shader_module(g::ShaderModuleDescriptor {
            label: Some("Stereo world"),
            source: g::ShaderSource::Wgsl(
                concat!(
                    include_str!("../cabinets/marble/ice.wgsl"),
                    include_str!("panorama.wgsl"),
                    include_str!("golf.wgsl")
                )
                .into(),
            ),
        });
        let depth_format = g::TextureFormat::Depth32Float;
        let depth = d
            .create_texture(&texture(
                [size[0], size[1], 1],
                depth_format,
                g::TextureUsages::RENDER_ATTACHMENT,
            ))
            .create_view(&Default::default());
        let vertices = d.create_buffer(&g::BufferDescriptor {
            label: Some("Stereo geometry"),
            size: 8 * 1024 * 1024,
            usage: g::BufferUsages::VERTEX | g::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let pipeline = d.create_render_pipeline(&g::RenderPipelineDescriptor {
            label: Some("Stereo world"),
            layout: None,
            vertex: g::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[g::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: g::VertexStepMode::Vertex,
                    attributes: &g::vertex_attr_array![0=>Float32x3,1=>Float32x3],
                }],
            },
            fragment: Some(g::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(g::ColorTargetState {
                    format,
                    blend,
                    write_mask: g::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: Some(g::DepthStencilState {
                format: depth_format,
                depth_write_enabled: true,
                depth_compare: g::CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        Self {
            pipeline,
            depth,
            vertices,
            linear: d.create_sampler(&g::SamplerDescriptor {
                min_filter: g::FilterMode::Linear,
                mag_filter: g::FilterMode::Linear,
                ..Default::default()
            }),
        }
    }
    fn draw(
        &self,
        gpu: &Gpu,
        target: &g::TextureView,
        camera: Camera,
        world: Mesh<'_>,
        board: &g::TextureView,
        upload: bool,
    ) {
        if upload {
            gpu.queue
                .write_buffer(&self.vertices, 0, bytemuck::cast_slice(world.vertices))
        }
        let [x, y, z, _] = camera.eye;
        // Floating tracks are composited with the room before fade and gamma.
        let fade = if world.floating {
            1.
        } else {
            (1. - camera.layout.transition[1]) * (1. - camera.layout.blink())
        };
        let [r, g, b] = world
            .sky
            .map(|v| (v * fade).powf(if camera.params[3] > 0. { 2.2 } else { 1. }) as f64);
        let data = [
            camera.rotation,
            [
                world.origin.x + x,
                world.origin.y + y,
                world.origin.z + z,
                fade,
            ],
            camera.slopes,
            [
                world.sky[0],
                world.sky[1],
                world.sky[2],
                if world.floating { 0. } else { camera.params[3] },
            ],
            [
                f32::from(world.scope),
                f32::from(world.floating),
                f32::from(camera.layout.tabletop()),
                f32::from(camera.layout.pinball()),
            ],
        ];
        let uniform = gpu
            .device
            .create_buffer_init(&g::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&data),
                usage: g::BufferUsages::UNIFORM,
            });
        let bind = gpu.device.create_bind_group(&g::BindGroupDescriptor {
            label: None,
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                g::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                g::BindGroupEntry {
                    binding: 1,
                    resource: g::BindingResource::TextureView(board),
                },
                g::BindGroupEntry {
                    binding: 2,
                    resource: g::BindingResource::Sampler(&self.linear),
                },
            ],
        });
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&g::RenderPassDescriptor {
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    ops: g::Operations {
                        load: g::LoadOp::Clear(if world.floating {
                            g::Color::TRANSPARENT
                        } else {
                            g::Color { r, g, b, a: 1. }
                        }),
                        store: g::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(g::Operations {
                        load: g::LoadOp::Clear(1.),
                        store: g::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind, &[]);
            pass.set_vertex_buffer(0, self.vertices.slice(..));
            pass.draw(0..world.vertices.len() as u32, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}
impl Renderer {
    pub(super) fn eye(
        &self,
        gpu: &Gpu,
        target: &g::TextureView,
        camera: Camera,
        layers: &crate::render::Layers,
        size: [u32; 2],
        upload: bool,
    ) {
        if let Some(vertices) = layers
            .rally
            .as_ref()
            .map(|table| &table.vertices)
            .or(layers.marble.as_ref())
            .or(layers.hardware.as_ref())
        {
            if upload && let Some(table) = &layers.rally {
                gpu.vr_circuit(&table.surface, &self.board);
            }
            let cabinet = layers.hardware.is_some();
            let cache = if cabinet { &self.hardware } else { &self.track };
            let (renderer, view) = cache.get_or_init(|| {
                // Store ray distance in alpha for comparison with the cabinet.
                let format = if cabinet {
                    g::TextureFormat::Rgba16Float
                } else {
                    g::TextureFormat::Rgba8Unorm
                };
                let target = gpu.device.create_texture(&texture(
                    [size[0], size[1], 1],
                    format,
                    g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING,
                ));
                (
                    WorldRenderer::new(
                        gpu,
                        format,
                        size,
                        (!cabinet).then_some(g::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    ),
                    target.create_view(&Default::default()),
                )
            });
            renderer.draw(
                gpu,
                view,
                camera,
                Mesh {
                    vertices,
                    origin: Vec3::ZERO,
                    sky: [0.; 3],
                    scope: false,
                    floating: true,
                },
                if layers.rally.is_some() {
                    &self.board
                } else {
                    &self.landscape
                },
                upload,
            );
            return self.draw(gpu, target, camera, false);
        }
        let world = if let Some(vertices) = &layers.scope {
            Mesh {
                vertices,
                origin: Vec3::ZERO,
                sky: [0.002, 0.009, 0.014],
                scope: true,
                floating: false,
            }
        } else if let Some(w) = &layers.golf {
            Mesh {
                vertices: &w.vertices,
                origin: Vec3::new(w.eye.x, 1.48 + w.eye_height, -w.eye.y),
                sky: w.sky,
                scope: false,
                floating: false,
            }
        } else {
            return self.draw(gpu, target, camera, false);
        };

        let renderer = self
            .world
            .get_or_init(|| WorldRenderer::new(gpu, self.eye_format, size, None));
        renderer.draw(gpu, target, camera, world, &self.board, upload)
    }
}
