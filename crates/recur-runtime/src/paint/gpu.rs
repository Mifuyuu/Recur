//! The same drawing through wgpu (Direct3D 12, Vulkan, Metal or OpenGL). Kept so both ways can be
//! measured on real machines; the CPU painter is the default because it needs less memory.
use super::*;
use std::sync::Arc;
use winit::window::Window;

const SHADER: &str = r#"
struct Screen { size: vec2f, atlas: vec2f }
@group(0) @binding(0) var<uniform> screen: Screen;
@group(0) @binding(1) var atlas: texture_2d<f32>;
struct V {
  @builtin(position) pos: vec4f,
  @location(0) @interpolate(flat) rect: vec4f,
  @location(1) @interpolate(flat) radius: vec4f,
  @location(2) @interpolate(flat) border: vec4f,
  @location(3) @interpolate(flat) bc: vec4u,
  @location(4) @interpolate(flat) fill: vec2u,
  @location(5) @interpolate(flat) mask: vec4f,
  @location(6) @interpolate(flat) mask_r: vec4f,
}
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) rect: vec4f, @location(1) radius: vec4f, @location(2) border: vec4f,
  @location(3) clip: vec4f, @location(4) bc: vec4u, @location(5) fill: vec2u,
  @location(6) mask: vec4f, @location(7) mask_r: vec4f) -> V {
  let a = max(rect.xy, clip.xy);
  let b = max(min(rect.zw, clip.zw), a);
  let p = mix(a, b, vec2f(f32(i & 1u), f32(i >> 1u)));
  var o: V;
  o.pos = vec4f(p.x / screen.size.x * 2.0 - 1.0, 1.0 - p.y / screen.size.y * 2.0, 0.0, 1.0);
  o.rect = rect; o.radius = radius; o.border = border; o.bc = bc; o.fill = fill; o.mask = mask; o.mask_r = mask_r;
  return o;
}
fn rgba(c: u32) -> vec4f { return vec4f(f32((c >> 16u) & 255u), f32((c >> 8u) & 255u), f32(c & 255u), f32(c >> 24u)) / 255.0; }
fn dist(p: vec2f, lt: vec2f, rb: vec2f, r: vec4f) -> f32 {
  let c = (lt + rb) / 2.0;
  let q = select(select(r.z, r.w, p.x < c.x), select(r.y, r.x, p.x < c.x), p.y < c.y);
  let d = abs(p - c) - (rb - lt) / 2.0 + q;
  return min(max(d.x, d.y), 0.0) + length(max(d, vec2f(0.0))) - q;
}
fn over(under: vec4f, c: vec4f, k: f32) -> vec4f { let a = c.a * k; return vec4f(c.rgb * a, a) + under * (1.0 - a); }
@fragment fn fs(v: V) -> @location(0) vec4f {
  return shade(v) * clamp(0.5 - dist(v.pos.xy, v.mask.xy, v.mask.zw, v.mask_r), 0.0, 1.0);
}
fn shade(v: V) -> vec4f {
  let p = v.pos.xy;
  let fill = rgba(v.fill.x);
  if (v.fill.y == 1u) {
    let m = textureLoad(atlas, vec2i(floor(p - v.rect.xy) + v.border.xy), 0).r;
    return over(vec4f(0.0), fill, m);
  }
  let outer = clamp(0.5 - dist(p, v.rect.xy, v.rect.zw, v.radius), 0.0, 1.0);
  let w = v.border;
  if (all(w == vec4f(0.0))) { return over(vec4f(0.0), fill, outer); }
  let r = v.radius;
  let ir = max(r - vec4f(max(w.x, w.w), max(w.x, w.y), max(w.z, w.y), max(w.z, w.w)), vec4f(0.0));
  let inside = min(clamp(0.5 - dist(p, v.rect.xy + vec2f(w.w, w.x), v.rect.zw - vec2f(w.y, w.z), ir), 0.0, 1.0), outer);
  let d = vec4f(p.y - v.rect.y, v.rect.z - p.x, v.rect.w - p.y, p.x - v.rect.x);
  var best = 1e9; var side = 0u;
  for (var i = 0u; i < 4u; i++) { if (w[i] > 0.0 && d[i] / w[i] < best) { best = d[i] / w[i]; side = i; } }
  let bc = rgba(v.bc[side]);
  if (bc.a == 1.0 && fill.a == 1.0) { return over(over(vec4f(0.0), bc, outer), fill, inside); }
  let under = over(vec4f(0.0), fill, select(outer, inside, bc.a == 1.0));
  return over(under, bc, max(outer - inside, 0.0));
}
"#;

#[repr(C)]
#[derive(Clone, Copy)]
struct Instance {
    rect: [f32; 4],
    radius: [f32; 4],
    border: [f32; 4],
    clip: [f32; 4],
    border_color: [u32; 4],
    fill: [u32; 2],
    mask: [f32; 4],
    mask_radius: [f32; 4],
}

fn bytes<T: Copy>(v: &[T]) -> &[u8] {
    // Safety: both types used here are plain numbers without padding.
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) }
}

struct Atlas {
    texture: wgpu::Texture,
    size: u32,
    spots: HashMap<GlyphKey, Option<[i32; 6]>>,
    x: u32,
    y: u32,
    row: u32,
}

pub struct Gpu {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    group: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    instances: wgpu::Buffer,
    list: Vec<Instance>,
    atlas: Atlas,
    full: bool,
}

impl Gpu {
    pub fn new(window: Arc<Window>) -> Result<Gpu, String> {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::from_env().unwrap_or(wgpu::Backends::all());
        desc.flags = wgpu::InstanceFlags::empty();
        let instance = wgpu::Instance::new(desc);
        let size = window.inner_size();
        let surface = instance.create_surface(window).map_err(|e| e.to_string())?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        if crate::tracing() {
            let i = adapter.get_info();
            eprintln!("recur: gpu = {} ({:?}, {:?})", i.name, i.backend, i.device_type);
        }
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let caps = surface.get_capabilities(&adapter);
        // Mix colours the way browsers do: without converting to linear light.
        let format = caps.formats.iter().copied().find(|f| f.remove_srgb_suffix() == *f).ok_or("no usable surface format")?;
        let mut config = surface.get_default_config(&adapter, size.width.max(1), size.height.max(1)).ok_or("surface not supported")?;
        config.format = format;
        config.desired_maximum_frame_latency = 1;
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let attributes = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Uint32x4, 5 => Uint32x2, 6 => Float32x4, 7 => Float32x4];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Instance>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attributes,
                })],
            },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: None, size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false,
        });
        let instances = Self::instance_buffer(&device, 256);
        let atlas = Self::atlas(&device, 256);
        let group = Self::group(&device, &layout, &uniform, &atlas);
        Ok(Gpu { surface, device, queue, config, pipeline, layout, group, uniform, instances, list: Vec::new(), atlas, full: false })
    }

    fn instance_buffer(d: &wgpu::Device, n: usize) -> wgpu::Buffer {
        d.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (n * std::mem::size_of::<Instance>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn atlas(d: &wgpu::Device, size: u32) -> Atlas {
        let texture = d.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        Atlas { texture, size, spots: HashMap::new(), x: 0, y: 0, row: 0 }
    }

    fn group(d: &wgpu::Device, l: &wgpu::BindGroupLayout, u: &wgpu::Buffer, a: &Atlas) -> wgpu::BindGroup {
        d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: l,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: u.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&a.texture.create_view(&Default::default())) },
            ],
        })
    }

    /// Returns false when nothing could be shown and the frame should be tried again.
    pub fn draw(&mut self, ui: &mut Ui, scale: f32, size: (u32, u32)) -> bool {
        if (self.config.width, self.config.height) != size {
            (self.config.width, self.config.height) = size;
            self.surface.configure(&self.device, &self.config);
        }
        loop {
            self.list.clear();
            self.full = false;
            paint(ui, scale, size, Vec::new(), self);
            if !self.full {
                break;
            }
            // Too many different glyphs for the texture: start over with a larger one.
            let bigger = (self.atlas.size * 2).min(self.device.limits().max_texture_dimension_2d);
            if bigger == self.atlas.size {
                break;
            }
            self.atlas = Self::atlas(&self.device, bigger);
            self.group = Self::group(&self.device, &self.layout, &self.uniform, &self.atlas);
        }
        use wgpu::CurrentSurfaceTexture as T;
        let frame = match self.surface.get_current_texture() {
            T::Success(f) => f,
            T::Suboptimal(_) | T::Outdated | T::Lost => {
                self.surface.configure(&self.device, &self.config);
                return false;
            }
            _ => return true,
        };
        let need = std::mem::size_of_val(&self.list[..]) as u64;
        if self.instances.size() < need {
            self.instances = Self::instance_buffer(&self.device, self.list.len().next_power_of_two());
        }
        self.queue.write_buffer(&self.uniform, 0, bytes(&[size.0 as f32, size.1 as f32, 0.0, 0.0]));
        self.queue.write_buffer(&self.instances, 0, bytes(&self.list));
        let view = frame.texture.create_view(&Default::default());
        let c = canvas_color(ui);
        let ch = |s: u32| ((c >> s) & 255) as f64 / 255.0;
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: ch(16), g: ch(8), b: ch(0), a: 1.0 }), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            if !self.list.is_empty() {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.group, &[]);
                pass.set_vertex_buffer(0, self.instances.slice(..need));
                pass.draw(0..4, 0..self.list.len() as u32);
            }
        }
        self.queue.submit([enc.finish()]);
        self.queue.present(frame);
        true
    }
}

/// The rounded clip, or a box so large that it cuts nothing.
fn mask(c: &Clip) -> ([f32; 4], [f32; 4]) {
    c.round.map_or(([-1e6, -1e6, 1e6, 1e6], [0.0; 4]), |(b, r)| (floats(&b), r))
}

fn floats(c: &Pixels) -> [f32; 4] {
    c.map(|v| v as f32)
}

impl Painter for Gpu {
    // The compiler refuses apps that need these with this painter.
    fn shadow(&mut self, _: &Shade, _: &Clip) {}
    fn begin_group(&mut self, _: &Pixels) {}
    fn end_group(&mut self, _: f32) {}
    fn quad(&mut self, q: &Quad, clip: &Clip) {
        let (mask, mask_radius) = mask(clip);
        self.list.push(Instance {
            rect: floats(&q.rect), radius: q.radius, border: q.border, clip: floats(&clip.rect), border_color: q.border_color, fill: [q.fill, 0], mask, mask_radius,
        });
    }

    fn glyph(&mut self, key: GlyphKey, x: i32, y: i32, color: Color, clip: &Clip, fonts: &Fonts) {
        let a = &mut self.atlas;
        let spot = match a.spots.get(&key) {
            Some(s) => *s,
            None => {
                let s = match rasterize(fonts.face(key.face), key.id, key.size as f32 / 16.0, key.sub) {
                    None => None,
                    Some(m) => {
                        if a.x + m.w > a.size {
                            (a.x, a.y, a.row) = (0, a.y + a.row, 0);
                        }
                        if a.y + m.h > a.size || m.w > a.size {
                            self.full = true;
                            return;
                        }
                        self.queue.write_texture(
                            wgpu::TexelCopyTextureInfo { texture: &a.texture, mip_level: 0, origin: wgpu::Origin3d { x: a.x, y: a.y, z: 0 }, aspect: wgpu::TextureAspect::All },
                            &m.data,
                            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(m.w), rows_per_image: None },
                            wgpu::Extent3d { width: m.w, height: m.h, depth_or_array_layers: 1 },
                        );
                        let s = [m.left, m.top, m.w as i32, m.h as i32, a.x as i32, a.y as i32];
                        a.x += m.w;
                        a.row = a.row.max(m.h);
                        Some(s)
                    }
                };
                a.spots.insert(key, s);
                s
            }
        };
        let Some([left, top, w, h, u, v]) = spot else { return };
        let r = [x + left, y + top, x + left + w, y + top + h];
        if !empty(&both(&r, &clip.rect)) {
            let (mask, mask_radius) = mask(clip);
            self.list.push(Instance {
                rect: floats(&r), radius: [0.0; 4], border: [u as f32, v as f32, 0.0, 0.0], clip: floats(&clip.rect), border_color: [0; 4], fill: [color, 1], mask, mask_radius,
            });
        }
    }

    fn blend(&mut self, _: &Blend, _: &Clip) {}
    fn shape(&mut self, _: &mut Filler, _: bool, _: Color, _: &Clip) {}
    fn image(&mut self, _: &Pixmap, _: &Pixels, _: &Clip) {
        // The `recur` command refuses to build apps with pictures for this painter.
    }
}
