use std::f32::consts::PI;

use crate::canvas::gpu::shape::{FIRST_CAPACITY, color, pipeline, upload, vertex_buffer};
use crate::canvas::mark::{Figure, Outline};
use dot_transcript::Palette;

const SHADER: &str = include_str!("figure.wgsl");
const ATTRIBUTES: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4];
const CORNERS: [[usize; 2]; 6] = [[0, 1], [2, 1], [0, 3], [0, 3], [2, 1], [2, 3]];
const FLOATS_PER_VERTEX: usize = 14;
const VERTEX_SIZE: usize = FLOATS_PER_VERTEX * size_of::<f32>();
const VERTEX_STRIDE: wgpu::BufferAddress = VERTEX_SIZE as wgpu::BufferAddress;
const RING: f32 = 0.0;
const DISC: f32 = 1.0;
const SEGMENT: f32 = 2.0;
const PLATE: f32 = 3.0;
const NO_DASH: f32 = 0.0;

pub(crate) struct FigureLayer {
    pipeline: wgpu::RenderPipeline,
    vertices: wgpu::Buffer,
    below_count: u32,
    vertex_count: u32,
    bytes: Vec<u8>,
    linear_colors: bool,
}

impl FigureLayer {
    pub(crate) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let layout = wgpu::VertexBufferLayout {
            array_stride: VERTEX_STRIDE,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRIBUTES,
        };
        Self {
            pipeline: pipeline(device, format, SHADER, layout),
            vertices: vertex_buffer(device, FIRST_CAPACITY),
            below_count: 0,
            vertex_count: 0,
            bytes: Vec::new(),
            linear_colors: format.is_srgb(),
        }
    }

    pub(crate) fn prepare(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        below: impl IntoIterator<Item = Figure>,
        above: impl IntoIterator<Item = Figure>,
        (frame, palette): ([f32; 2], Palette),
    ) {
        self.bytes.clear();
        let drawable = frame.iter().all(|&side| side > 0.0);
        if drawable {
            self.push_all(below, frame, palette);
        }
        self.below_count = self.count();
        if drawable {
            self.push_all(above, frame, palette);
        }

        upload((device, queue), &mut self.vertices, &mut self.bytes);
        self.vertex_count = self.count();
    }

    pub(crate) fn render_below(&self, pass: &mut wgpu::RenderPass<'_>) {
        self.render(pass, 0..self.below_count);
    }

    pub(crate) fn render_above(&self, pass: &mut wgpu::RenderPass<'_>) {
        self.render(pass, self.below_count..self.vertex_count);
    }

    fn render(&self, pass: &mut wgpu::RenderPass<'_>, vertices: std::ops::Range<u32>) {
        if vertices.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(vertices, 0..1);
    }

    fn push_all(
        &mut self,
        figures: impl IntoIterator<Item = Figure>,
        frame: [f32; 2],
        palette: Palette,
    ) {
        for figure in figures {
            let color = color(figure.color, palette, self.linear_colors);
            push_figure(&mut self.bytes, &figure.outline, frame, color);
        }
    }

    fn count(&self) -> u32 {
        u32::try_from(self.bytes.len() / VERTEX_SIZE).unwrap_or(u32::MAX)
    }
}

fn push_figure(bytes: &mut Vec<u8>, outline: &Outline, frame: [f32; 2], color: [f32; 4]) {
    let [frame_width, frame_height] = frame;
    let bounds = outline.bounds();
    let [form, extent] = parameters(outline);

    for [across, down] in CORNERS {
        let position = [
            bounds[across] / frame_width * 2.0 - 1.0,
            1.0 - bounds[down] / frame_height * 2.0,
        ];
        for value in position.iter().chain(&color).chain(&form).chain(&extent) {
            bytes.extend_from_slice(&value.to_ne_bytes());
        }
    }
}

fn parameters(outline: &Outline) -> [[f32; 4]; 2] {
    match *outline {
        Outline::Ring(ring) => {
            let [x, y] = ring.centre;
            let (middle, half) = ring.arc.map_or((0.0, PI), |arc| (arc.middle, arc.half));
            [
                [RING, x, y, ring.radius],
                [ring.width / 2.0, middle, half, ring.dash.unwrap_or(NO_DASH)],
            ]
        }
        Outline::Disc { centre, radius } => [[DISC, centre[0], centre[1], radius], [0.0; 4]],
        Outline::Segment { from, to, width } => [
            [SEGMENT, from[0], from[1], width / 2.0],
            [to[0], to[1], 0.0, 0.0],
        ],
        Outline::Plate {
            left,
            top,
            right,
            bottom,
        } => [[PLATE, left, top, right], [bottom, 0.0, 0.0, 0.0]],
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/canvas/gpu/figure.rs"]
mod tests;
