//! Cząsteczki w scenie 3D: wstęgi smug zebrane w klatce przez `ui::particles` (jeden bufor wierzchołków
//! zamiast tysięcy kształtów egui) rysowane w przebiegu głównym – z MSAA i z głębią. Część wstęg jest
//! zasłaniana przez samolot (opływ wokół skrzydła), część leży zawsze na wierzchu (przepływy w przewodach
//! i w silniku, które mają być widoczne przez poszycie).

use eframe::egui_wgpu::RenderState;
use glam::Mat4;

use super::{COLOR, DEPTH, SAMPLES};

/// Wierzchołek wstęgi: punkt (świat), punkt sąsiedni wyznaczający kierunek na ekranie, położenie w przekroju
/// wstęgi (x – w poprzek −1…1, y – wzdłuż; (0, 0) – trójkąt nakładki bez poszerzania), grubość (punkty egui)
/// i kolor sRGB bez przemnożenia przez alfę.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct SVert {
    pub pos: [f32; 3],
    pub nb: [f32; 3],
    pub q: [f32; 2],
    pub width: f32,
    pub color: [u8; 4],
}

/// Wstęgi jednej klatki: wierzchołki i indeksy; pierwsze `split` indeksów – zasłaniane, reszta – na wierzchu.
#[derive(Default)]
pub struct Batch {
    pub v: Vec<SVert>,
    pub i: Vec<u32>,
    pub split: u32,
}

pub struct Streaks {
    depth_pipe: wgpu::RenderPipeline,
    top_pipe: wgpu::RenderPipeline,
    uni: wgpu::Buffer,
    bind: wgpu::BindGroup,
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    vcap: u64,
    icap: u64,
    n: u32,
    split: u32,
}

impl Streaks {
    pub fn new(rs: &RenderState) -> Self {
        let device = &rs.device;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("cząsteczki"), source: wgpu::ShaderSource::Wgsl(include_str!("streaks.wgsl").into()) });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cząsteczki"),
            entries: &[wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::VERTEX, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None }],
        });
        let uni = device.create_buffer(&wgpu::BufferDescriptor { label: Some("cząsteczki"), size: 80, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("cząsteczki"), layout: &layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: uni.as_entire_binding() }] });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("cząsteczki"), bind_group_layouts: &[&layout], push_constant_ranges: &[] });
        let vl = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<SVert>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32, 4 => Unorm8x4],
        };
        let mk = |label: &str, compare: wgpu::CompareFunction| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pl),
                vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs_streak"), compilation_options: Default::default(), buffers: std::slice::from_ref(&vl) },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_streak"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format: COLOR, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
                }),
                primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState { format: DEPTH, depth_write_enabled: false, depth_compare: compare, stencil: Default::default(), bias: Default::default() }),
                multisample: wgpu::MultisampleState { count: SAMPLES, ..Default::default() },
                multiview: None,
                cache: None,
            })
        };
        let depth_pipe = mk("cząsteczki zasłaniane", wgpu::CompareFunction::GreaterEqual);
        let top_pipe = mk("cząsteczki na wierzchu", wgpu::CompareFunction::Always);
        let (vbuf, vcap) = Self::buf(device, "cząsteczki – wierzchołki", wgpu::BufferUsages::VERTEX, 1 << 20);
        let (ibuf, icap) = Self::buf(device, "cząsteczki – indeksy", wgpu::BufferUsages::INDEX, 1 << 19);
        Self { depth_pipe, top_pipe, uni, bind, vbuf, ibuf, vcap, icap, n: 0, split: 0 }
    }

    fn buf(device: &wgpu::Device, label: &str, usage: wgpu::BufferUsages, size: u64) -> (wgpu::Buffer, u64) {
        (device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }), size)
    }

    /// Wstęgi na tę klatkę (bufory rosną w miarę potrzeby, nigdy nie maleją).
    pub fn set(&mut self, rs: &RenderState, view_proj: Mat4, size: [u32; 2], ppp: f32, b: &Batch) {
        let queue = &rs.queue;
        let mut u = [0.0f32; 20];
        u[..16].copy_from_slice(&view_proj.to_cols_array());
        u[16..].copy_from_slice(&[size[0] as f32, size[1] as f32, ppp, 0.0]);
        queue.write_buffer(&self.uni, 0, bytemuck::cast_slice(&u));
        self.n = 0;
        if b.i.is_empty() {
            return;
        }
        let vb: &[u8] = bytemuck::cast_slice(&b.v);
        let ib: &[u8] = bytemuck::cast_slice(&b.i);
        if vb.len() as u64 > self.vcap {
            (self.vbuf, self.vcap) = Self::buf(&rs.device, "cząsteczki – wierzchołki", wgpu::BufferUsages::VERTEX, (vb.len() as u64).next_power_of_two());
        }
        if ib.len() as u64 > self.icap {
            (self.ibuf, self.icap) = Self::buf(&rs.device, "cząsteczki – indeksy", wgpu::BufferUsages::INDEX, (ib.len() as u64).next_power_of_two());
        }
        queue.write_buffer(&self.vbuf, 0, vb);
        queue.write_buffer(&self.ibuf, 0, ib);
        self.n = b.i.len() as u32;
        self.split = b.split.min(self.n);
    }

    pub fn draw<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>) {
        if self.n == 0 {
            return;
        }
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, self.vbuf.slice(..));
        pass.set_index_buffer(self.ibuf.slice(..), wgpu::IndexFormat::Uint32);
        if self.split > 0 {
            pass.set_pipeline(&self.depth_pipe);
            pass.draw_indexed(0..self.split, 0, 0..1);
        }
        if self.n > self.split {
            pass.set_pipeline(&self.top_pipe);
            pass.draw_indexed(self.split..self.n, 0, 0..1);
        }
    }
}
