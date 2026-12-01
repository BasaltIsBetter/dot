use glyphon::Resolution;
use winit::dpi::PhysicalSize;

use super::*;
use crate::canvas::gpu::figure::FigureLayer;
use crate::canvas::layout::{Layout, TextSize};
use crate::canvas::mark::{Arc, Figure, Gauge, Outline, Paint, Pointer, Rectangle, Ring, Strip};
use crate::canvas::scene::Run;
use dot_transcript::{Ink, Line, Palette, Span};
use winit::dpi::PhysicalPosition;

const BYTES_PER_PIXEL: u32 = 4;
const NARROW_FRAME: PhysicalSize<u32> =
    PhysicalSize::new(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT / BYTES_PER_PIXEL, 4);
const TEXT_FRAME: PhysicalSize<u32> = PhysicalSize::new(256, 32);
const TEXT_FRAME_SIDES: [f32; 2] = [256.0, 32.0];
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;
const WINDOW_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8UnormSrgb;
const OPAQUE_BLACK: [u8; 4] = [0, 0, 0, 255];
const STANDARD_SCREEN: f64 = 1.0;

fn headless_gpu() -> (wgpu::Device, wgpu::Queue) {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .expect("drawing tests need a Metal GPU");
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap()
}

fn offscreen_frame(device: &wgpu::Device, size: PhysicalSize<u32>) -> wgpu::Texture {
    offscreen_frame_in(device, size, FORMAT)
}

fn offscreen_frame_in(
    device: &wgpu::Device,
    size: PhysicalSize<u32>,
    format: wgpu::TextureFormat,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: size.width,
            height: size.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

fn read_pixels(device: &wgpu::Device, queue: &wgpu::Queue, frame: &wgpu::Texture) -> Vec<[u8; 4]> {
    let bytes_per_row = frame.width() * BYTES_PER_PIXEL;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(bytes_per_row * frame.height()),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.copy_texture_to_buffer(
        frame.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: None,
            },
        },
        frame.size(),
    );
    queue.submit([encoder.finish()]);

    readback.map_async(wgpu::MapMode::Read, .., |mapped| mapped.unwrap());
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    readback
        .get_mapped_range(..)
        .unwrap()
        .as_chunks()
        .0
        .to_vec()
}

fn draw_text(ink: Ink) -> Vec<[u8; 4]> {
    draw_span(Span::new("Dot", ink), [0.0, 32.0])
}

fn draw_span(span: Span, clip: [f32; 2]) -> Vec<[u8; 4]> {
    draw_line(&Line::new(0, vec![span]), clip, TextSize::Regular, None)
}

fn draw_line(line: &Line, clip: [f32; 2], size: TextSize, veil: Option<Rectangle>) -> Vec<[u8; 4]> {
    draw_line_in(FORMAT, line, clip, size, veil)
}

fn draw_line_in(
    format: wgpu::TextureFormat,
    line: &Line,
    clip: [f32; 2],
    size: TextSize,
    veil: Option<Rectangle>,
) -> Vec<[u8; 4]> {
    let (device, queue) = headless_gpu();
    let frame = offscreen_frame_in(&device, TEXT_FRAME, format);
    let target = frame.create_view(&wgpu::TextureViewDescriptor::default());
    let mut text = TextLayer::new(&device, &queue, format);
    let runs = [Run {
        line,
        left: 0.0,
        top: 0.0,
        clip,
        size,
    }];
    let mut shapes = ShapeLayer::new(&device, format);
    shapes.prepare(
        &device,
        &queue,
        [],
        veil,
        (TEXT_FRAME_SIDES, Palette::default()),
    );
    let resolution = Resolution {
        width: TEXT_FRAME.width,
        height: TEXT_FRAME.height,
    };

    text.prepare(
        &device,
        &queue,
        (&runs, &[]),
        (
            &Layout::reflowed(TEXT_FRAME, STANDARD_SCREEN),
            Palette::default(),
        ),
        resolution,
    )
    .unwrap();
    queue.submit([encode_frame(&device, &target, Some(&shapes), Some(&text), None).unwrap()]);

    read_pixels(&device, &queue, &frame)
}

fn brightest_red(pixels: &[[u8; 4]]) -> u8 {
    pixels.iter().map(|pixel| pixel[2]).max().unwrap()
}

#[test]
fn paints_the_whole_frame_opaque_black() {
    let (device, queue) = headless_gpu();
    let frame = offscreen_frame(&device, NARROW_FRAME);
    let target = frame.create_view(&wgpu::TextureViewDescriptor::default());

    queue.submit([encode_frame(&device, &target, None, None, None).unwrap()]);

    let pixels = read_pixels(&device, &queue, &frame);
    assert!(pixels.iter().all(|pixel| *pixel == OPAQUE_BLACK));
}

#[test]
fn an_unpainted_frame_is_not_opaque_black() {
    let (device, queue) = headless_gpu();
    let frame = offscreen_frame(&device, NARROW_FRAME);

    let pixels = read_pixels(&device, &queue, &frame);

    assert!(pixels.iter().all(|pixel| *pixel != OPAQUE_BLACK));
}

#[test]
fn draws_full_ink_text_in_white_on_black() {
    let pixels = draw_text(Ink::Full);

    let [blue, green, red, _] = *pixels.iter().max_by_key(|pixel| pixel[2]).unwrap();
    assert!(red > 200, "the brightest pixel is {red}");
    assert_eq!((blue, green), (red, red));
    assert!(
        pixels
            .iter()
            .filter(|pixel| **pixel == OPAQUE_BLACK)
            .count()
            > pixels.len() / 2
    );
}

#[test]
fn draws_live_text_in_violet() {
    let pixels = draw_text(Ink::Live);

    let [blue, green, red, _] = *pixels.iter().max_by_key(|pixel| pixel[0]).unwrap();
    assert!(blue > 200, "the bluest pixel is {blue}");
    assert!(green < red && red < blue, "red {red}, green {green}");
}

#[test]
fn draws_cooling_text_between_violet_and_white() {
    let pixels = draw_span(Span::new("Dot", Ink::Full).heated(128), [0.0, 32.0]);

    let [blue, green, red, _] = *pixels.iter().max_by_key(|pixel| pixel[0]).unwrap();
    assert!(blue > 200, "the bluest pixel is {blue}");
    assert!(green > 80 && green < 200, "green {green}");
    assert!(red > green && red < blue, "red {red}");
}

#[test]
fn draws_nothing_outside_the_clip() {
    let pixels = draw_span(Span::new("Dot", Ink::Full), [24.0, 32.0]);

    assert!(pixels.iter().all(|pixel| *pixel == OPAQUE_BLACK));
}

#[test]
fn asks_for_the_frame_again_when_the_gpu_is_late() {
    let acquired = acquire(CurrentSurfaceTexture::Timeout);

    assert!(matches!(acquired, Ok(AcquiredFrame::Late)));
}

#[test]
fn skips_the_frame_while_the_window_is_hidden() {
    let acquired = acquire(CurrentSurfaceTexture::Occluded);

    assert!(matches!(acquired, Ok(AcquiredFrame::Skipped)));
}

#[test]
fn asks_for_a_new_configuration_when_the_surface_is_outdated() {
    let acquired = acquire(CurrentSurfaceTexture::Outdated);

    assert!(matches!(acquired, Ok(AcquiredFrame::Outdated)));
}

#[test]
fn asks_for_the_surface_again_when_it_is_lost() {
    let acquired = acquire(CurrentSurfaceTexture::Lost);

    assert!(matches!(acquired, Ok(AcquiredFrame::Lost)));
}

#[test]
fn fails_when_the_surface_is_rejected_by_validation() {
    let acquired = acquire(CurrentSurfaceTexture::Validation);

    assert!(matches!(acquired, Err(DesktopError::SurfaceLost)));
}

const STRIP_FRAME: PhysicalSize<u32> = PhysicalSize::new(256, 64);

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the coordinates are small pixel positions inside the test frame"
)]
fn pixel_at(pixels: &[[u8; 4]], x: f32, y: f32) -> [u8; 4] {
    let [x, y] = [x, y].map(|coordinate| usize::try_from(coordinate as u32).unwrap());
    let width = usize::try_from(STRIP_FRAME.width).unwrap();
    pixels[y * width + x]
}

fn opaque(ink: Ink) -> [u8; 4] {
    opaque_color(Paint::ink(ink))
}

fn opaque_color(color: Paint) -> [u8; 4] {
    let [red, green, blue] = color.rgb();
    [blue, green, red, color.alpha]
}

#[test]
fn draws_the_strip_rules_and_gauge_in_their_inks() {
    let (device, queue) = headless_gpu();
    let frame = offscreen_frame(&device, STRIP_FRAME);
    let target = frame.create_view(&wgpu::TextureViewDescriptor::default());
    let layout = Layout::zoomed(STRIP_FRAME, 1.0);
    let strip = Strip {
        rules: vec![10],
        gauge: Some(Gauge {
            column: 20,
            fill_per_mille: 250,
            tint: None,
        }),
        ..Strip::default()
    };
    let rectangles = strip.rectangles(&layout);
    let mut shapes = ShapeLayer::new(&device, FORMAT);

    shapes.prepare(
        &device,
        &queue,
        rectangles.iter().copied(),
        [],
        ([layout.width(), layout.height()], Palette::default()),
    );
    queue.submit([encode_frame(&device, &target, Some(&shapes), None, None).unwrap()]);

    let pixels = read_pixels(&device, &queue, &frame);
    for rectangle in &rectangles {
        let center = pixel_at(
            &pixels,
            rectangle.left + rectangle.width / 2.0,
            rectangle.top + rectangle.height / 2.0,
        );
        assert_eq!(center, opaque_color(rectangle.color), "{rectangle:?}");
    }
    let track = rectangles[rectangles.len() - 2];
    let unfilled = pixel_at(&pixels, track.left + track.width - 1.0, track.top);
    assert_eq!(unfilled, opaque(Ink::Trace));
    assert_eq!(
        pixel_at(&pixels, 1.0, layout.strip_top() - 1.0),
        OPAQUE_BLACK
    );
}

fn draw_figures(
    (text, overlay): (Option<&Line>, Option<&Line>),
    below: &[Figure],
    above: &[Figure],
) -> Vec<[u8; 4]> {
    let (device, queue) = headless_gpu();
    let frame = offscreen_frame(&device, STRIP_FRAME);
    let target = frame.create_view(&wgpu::TextureViewDescriptor::default());
    let run_of = |line| Run {
        line,
        left: 0.0,
        top: 0.0,
        clip: [0.0, 64.0],
        size: TextSize::Regular,
    };
    let runs: Vec<Run<'_>> = text.into_iter().map(run_of).collect();
    let overlay: Vec<Run<'_>> = overlay.into_iter().map(run_of).collect();
    let mut layer = TextLayer::new(&device, &queue, FORMAT);
    let resolution = Resolution {
        width: STRIP_FRAME.width,
        height: STRIP_FRAME.height,
    };
    let layout = Layout::reflowed(STRIP_FRAME, STANDARD_SCREEN);
    layer
        .prepare(
            &device,
            &queue,
            (&runs, &overlay),
            (&layout, Palette::default()),
            resolution,
        )
        .unwrap();
    let mut figures = FigureLayer::new(&device, FORMAT);
    figures.prepare(
        (&device, &queue),
        below.iter().copied(),
        above.iter().copied(),
        ([256.0, 64.0], Palette::default()),
    );
    let text = (!runs.is_empty() || !overlay.is_empty()).then_some(&layer);
    queue.submit([encode_frame(&device, &target, None, text, Some(&figures)).unwrap()]);
    read_pixels(&device, &queue, &frame)
}

fn ring_pixels(pixels: &[[u8; 4]], centre: [f32; 2], radius: f32) -> Vec<u8> {
    (0..64)
        .map(|step| {
            let angle = std::f32::consts::TAU * f32::from(u8::try_from(step).unwrap()) / 64.0;
            let x = angle.cos().mul_add(radius, centre[0]);
            let y = angle.sin().mul_add(radius, centre[1]);
            pixel_at(pixels, x, y)[2]
        })
        .collect()
}

#[test]
fn draws_the_pointer_as_a_hollow_ring() {
    let pointer = Pointer::at(PhysicalPosition::new(100.0, 30.0), 1.0, false);

    let pixels = draw_figures((None, None), &[], &[pointer.figure()]);

    assert!(pixel_at(&pixels, 107.0, 30.0)[2] > 120);
    assert!(pixel_at(&pixels, 100.0, 22.0)[2] > 120);
    assert_eq!(pixel_at(&pixels, 100.0, 30.0), OPAQUE_BLACK);
    assert_eq!(pixel_at(&pixels, 104.0, 30.0), OPAQUE_BLACK);
    assert_eq!(pixel_at(&pixels, 112.0, 30.0), OPAQUE_BLACK);
}

#[test]
fn draws_a_live_pointer_in_violet() {
    let pointer = Pointer::at(PhysicalPosition::new(100.0, 30.0), 1.0, true);

    let pixels = draw_figures((None, None), &[], &[pointer.figure()]);

    let [blue, _, red, _] = pixel_at(&pixels, 107.0, 30.0);
    assert!(blue > red && blue > 120, "blue {blue}, red {red}");
}

#[test]
fn a_dashed_ring_leaves_gaps_where_a_whole_ring_has_none() {
    let whole = Ring::whole([128.0, 32.0], 20.0, 1.0);
    let dashed = Ring {
        dash: Some(3.0),
        ..whole
    };
    let figure = |ring| Figure::new(Outline::Ring(ring), Paint::ink(Ink::Full));

    let whole = draw_figures((None, None), &[figure(whole)], &[]);
    let dashed = draw_figures((None, None), &[figure(dashed)], &[]);

    let lit = |pixels: &[[u8; 4]]| {
        let around = ring_pixels(pixels, [128.0, 32.0], 20.0);
        around.iter().filter(|&&red| red > 60).count()
    };
    assert_eq!(lit(&whole), 64);
    assert!((16..48).contains(&lit(&dashed)), "{}", lit(&dashed));
}

#[test]
fn an_arc_lights_only_around_its_middle() {
    let arc = Ring {
        arc: Some(Arc {
            middle: 0.0,
            half: 0.5,
        }),
        ..Ring::whole([128.0, 32.0], 20.0, 2.0)
    };

    let pixels = draw_figures(
        (None, None),
        &[Figure::new(Outline::Ring(arc), Paint::ink(Ink::Full))],
        &[],
    );

    assert!(pixel_at(&pixels, 148.0, 32.0)[2] > 200);
    assert_eq!(pixel_at(&pixels, 108.0, 32.0), OPAQUE_BLACK);
    assert_eq!(pixel_at(&pixels, 128.0, 12.0), OPAQUE_BLACK);
}

#[test]
fn draws_a_segment_and_a_disc_where_they_are() {
    let segment = Outline::Segment {
        from: [10.0, 10.0],
        to: [60.0, 10.0],
        width: 2.0,
    };
    let disc = Outline::Disc {
        centre: [200.0, 30.0],
        radius: 5.0,
    };
    let full = Paint::ink(Ink::Full);

    let pixels = draw_figures(
        (None, None),
        &[Figure::new(segment, full), Figure::new(disc, full)],
        &[],
    );

    assert!(pixel_at(&pixels, 30.0, 10.0)[2] > 200);
    assert_eq!(pixel_at(&pixels, 30.0, 14.0), OPAQUE_BLACK);
    assert_eq!(pixel_at(&pixels, 70.0, 10.0), OPAQUE_BLACK);
    assert!(pixel_at(&pixels, 200.0, 30.0)[2] > 200);
    assert_eq!(pixel_at(&pixels, 207.0, 30.0), OPAQUE_BLACK);
}

#[test]
fn a_plate_hides_the_text_but_not_the_overlay_drawn_on_it() {
    let line = Line::new(0, vec![Span::new("Dot", Ink::Full)]);
    let plate = Figure::new(
        Outline::Plate {
            left: 0.0,
            top: 0.0,
            right: 128.0,
            bottom: 64.0,
        },
        Paint::veil(255),
    );

    let hidden = draw_figures((Some(&line), None), &[plate], &[]);
    let shown = draw_figures((None, Some(&line)), &[plate], &[]);

    assert!(hidden.iter().all(|pixel| *pixel == OPAQUE_BLACK));
    assert!(brightest_red(&shown) > 200);
}

#[test]
fn draws_a_faded_line_in_the_window_like_css_opacity_over_black() {
    let line = Line::new(0, vec![Span::new("Dot", Ink::Full)]);
    let full = draw_line_in(WINDOW_FORMAT, &line, [0.0, 32.0], TextSize::Regular, None);
    let faded = draw_line_in(
        WINDOW_FORMAT,
        &line.faded(0.5),
        [0.0, 32.0],
        TextSize::Regular,
        None,
    );

    let [full, faded] = [&full, &faded].map(|pixels| brightest_red(pixels));
    assert!(full > 200, "full {full}");
    assert!(faded > 100 && faded < 150, "faded {faded}");
}

#[test]
fn draws_a_small_line_narrower_than_a_regular_one() {
    let line = Line::new(0, vec![Span::new("Dot Dot Dot", Ink::Full)]);
    let widest_lit = |pixels: &[[u8; 4]]| {
        let width = usize::try_from(TEXT_FRAME.width).unwrap();
        pixels
            .iter()
            .enumerate()
            .filter(|(_, pixel)| pixel[2] > 100)
            .map(|(index, _)| index % width)
            .max()
            .unwrap()
    };

    let regular = draw_line(&line, [0.0, 32.0], TextSize::Regular, None);
    let small = draw_line(&line, [0.0, 32.0], TextSize::Small, None);

    assert!(widest_lit(&small) < widest_lit(&regular));
}

#[test]
fn a_veil_drawn_over_the_text_hides_it() {
    let line = Line::new(0, vec![Span::new("Dot", Ink::Full)]);
    let veil = Rectangle {
        left: 0.0,
        top: 0.0,
        width: 256.0,
        height: 32.0,
        color: Paint::veil(255),
    };

    let pixels = draw_line(&line, [0.0, 32.0], TextSize::Regular, Some(veil));

    assert!(pixels.iter().all(|pixel| *pixel == OPAQUE_BLACK));
}

#[test]
fn a_half_veil_darkens_the_text_in_the_window_like_css() {
    let line = Line::new(0, vec![Span::new("Dot", Ink::Full)]);
    let veil = Rectangle {
        left: 0.0,
        top: 0.0,
        width: 256.0,
        height: 32.0,
        color: Paint::veil(128),
    };

    let pixels = draw_line_in(
        WINDOW_FORMAT,
        &line,
        [0.0, 32.0],
        TextSize::Regular,
        Some(veil),
    );

    let red = brightest_red(&pixels);
    assert!(red > 115 && red < 140, "red {red}");
}
