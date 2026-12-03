//! Ekrany kokpitu w scenie 3D: obraz wszystkich formatów (PFD, ND, ECAM, MFD…) egui maluje do jednej
//! tekstury (atlasu), a ta leży na szybkach ekranów jako płaskie czworokąty – w perspektywie, z głębią
//! (zasłaniają je fotele i drążki), z mipmapami, żeby drobny tekst z daleka nie migotał.

use eframe::egui;
use eframe::egui_wgpu::{RenderState, ScreenDescriptor};
use glam::{Mat4, Vec3};

use super::{COLOR, DEPTH, SAMPLES};

/// Rozmiar atlasu (piksele).
pub const ATLAS: [u32; 2] = [2560, 2048];
const LEVELS: u32 = 6;
const MAX_QUADS: usize = 24;

/// Wycinek atlasu na ekranie w kokpicie: narożniki (lewy górny, prawy górny, prawy dolny, lewy dolny) w układzie
/// świata, prostokąt w atlasie (piksele: x0, y0, x1, y1) i jasność (0 – zgaszony).
#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub corners: [Vec3; 4],
    pub uv: [f32; 4],
    pub bright: f32,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct V {
    pos: [f32; 3],
    uv: [f32; 2],
    bright: f32,
}

pub struct Screens {
    tex: wgpu::Texture,
    format: wgpu::TextureFormat,
    pipe: wgpu::RenderPipeline,
    blit_pipe: wgpu::RenderPipeline,
    blit_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uni: wgpu::Buffer,
    bind: wgpu::BindGroup,
    vbuf: wgpu::Buffer,
    pub n: u32,
}

impl Screens {
    pub fn new(rs: &RenderState) -> Self {
        let device = &rs.device;
        let format = rs.target_format;
        let srgb = format.add_srgb_suffix();
        let vf = [srgb];
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ekrany kokpitu"),
            size: wgpu::Extent3d { width: ATLAS[0], height: ATLAS[1], depth_or_array_layers: 1 },
            mip_level_count: LEVELS,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: if srgb != format { &vf } else { &[] },
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("ekrany"), source: wgpu::ShaderSource::Wgsl(include_str!("screens.wgsl").into()) });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("ekrany"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            anisotropy_clamp: 8,
            ..Default::default()
        });
        let tex_entry = |b: u32| wgpu::BindGroupLayoutEntry { binding: b, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None };
        let samp_entry = |b: u32| wgpu::BindGroupLayoutEntry { binding: b, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ekrany"),
            entries: &[
                wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::VERTEX, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None },
                tex_entry(1),
                samp_entry(2),
            ],
        });
        let blit_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("mipmapy"), entries: &[tex_entry(0), samp_entry(1)] });
        let uni = device.create_buffer(&wgpu::BufferDescriptor { label: Some("ekrany"), size: 64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let view = tex.create_view(&wgpu::TextureViewDescriptor { format: Some(srgb), ..Default::default() });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ekrany"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: uni.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
            ],
        });
        let vbuf = device.create_buffer(&wgpu::BufferDescriptor { label: Some("ekrany"), size: (std::mem::size_of::<V>() * 6 * MAX_QUADS) as u64, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("ekrany"), bind_group_layouts: &[&layout], push_constant_ranges: &[] });
        let vl = wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<V>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32] };
        let pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ekrany"),
            layout: Some(&pl),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs_screen"), compilation_options: Default::default(), buffers: &[vl] },
            fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("fs_screen"), compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState { format: COLOR, blend: None, write_mask: wgpu::ColorWrites::ALL })] }),
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState { format: DEPTH, depth_write_enabled: true, depth_compare: wgpu::CompareFunction::GreaterEqual, stencil: Default::default(), bias: Default::default() }),
            multisample: wgpu::MultisampleState { count: SAMPLES, ..Default::default() },
            multiview: None,
            cache: None,
        });
        let mips = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("mipmapy"), source: wgpu::ShaderSource::Wgsl(include_str!("mips.wgsl").into()) });
        let bpl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("mipmapy"), bind_group_layouts: &[&blit_layout], push_constant_ranges: &[] });
        let blit_pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("mipmapy"),
            layout: Some(&bpl),
            vertex: wgpu::VertexState { module: &mips, entry_point: Some("vs_blit"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState { module: &mips, entry_point: Some("fs_blit"), compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState { format: srgb, blend: None, write_mask: wgpu::ColorWrites::ALL })] }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        Self { tex, format, pipe, blit_pipe, blit_layout, sampler, uni, bind, vbuf, n: 0 }
    }

    /// Maluje obraz egui (współrzędne = piksele atlasu) do atlasu i liczy mipmapy.
    pub fn paint(&self, rs: &RenderState, prims: &[egui::ClippedPrimitive]) {
        let device = &rs.device;
        let sd = ScreenDescriptor { size_in_pixels: ATLAS, pixels_per_point: 1.0 };
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ekrany kokpitu") });
        let level = |l: u32, f: wgpu::TextureFormat| self.tex.create_view(&wgpu::TextureViewDescriptor { format: Some(f), base_mip_level: l, mip_level_count: Some(1), ..Default::default() });
        let base = level(0, self.format);
        let extra = {
            let mut r = rs.renderer.write();
            let extra = r.update_buffers(device, &rs.queue, &mut enc, prims, &sd);
            {
                let pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("ekrany kokpitu"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &base,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.0015, g: 0.002, b: 0.003, a: 1.0 }), store: wgpu::StoreOp::Store },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                r.render(&mut pass.forget_lifetime(), prims, &sd);
            }
            extra
        };
        // mipmapy: każdy poziom to uśrednienie poprzedniego (próbkowanie liniowe w środku czterech pikseli)
        let srgb = self.format.add_srgb_suffix();
        for l in 1..LEVELS {
            let src = level(l - 1, srgb);
            let dst = level(l, srgb);
            let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("mipmapy"),
                layout: &self.blit_layout,
                entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&src) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) }],
            });
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("mipmapy"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &dst, resolve_target: None, depth_slice: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.blit_pipe);
            pass.set_bind_group(0, &bg, &[]);
            pass.draw(0..3, 0..1);
        }
        rs.queue.submit(extra.into_iter().chain(std::iter::once(enc.finish())));
    }

    /// Czworokąty ekranów na tę klatkę.
    pub fn set(&mut self, queue: &wgpu::Queue, view_proj: Mat4, quads: &[Quad]) {
        queue.write_buffer(&self.uni, 0, bytemuck::cast_slice(&view_proj.to_cols_array()));
        let mut v = Vec::with_capacity(quads.len() * 6);
        for q in quads.iter().take(MAX_QUADS) {
            let (sx, sy) = (1.0 / ATLAS[0] as f32, 1.0 / ATLAS[1] as f32);
            let uv = [[q.uv[0] * sx, q.uv[1] * sy], [q.uv[2] * sx, q.uv[1] * sy], [q.uv[2] * sx, q.uv[3] * sy], [q.uv[0] * sx, q.uv[3] * sy]];
            let p = |i: usize| V { pos: q.corners[i].to_array(), uv: uv[i], bright: q.bright };
            v.extend_from_slice(&[p(0), p(1), p(2), p(0), p(2), p(3)]);
        }
        if !v.is_empty() {
            queue.write_buffer(&self.vbuf, 0, bytemuck::cast_slice(&v));
        }
        self.n = v.len() as u32;
    }

    pub fn draw<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>) {
        if self.n == 0 {
            return;
        }
        pass.set_pipeline(&self.pipe);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, self.vbuf.slice(..));
        pass.draw(0..self.n, 0..1);
    }
}
