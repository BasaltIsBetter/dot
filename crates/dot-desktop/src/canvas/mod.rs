mod decoration;
mod gpu;
mod layout;
mod mark;
mod scene;

use winit::dpi::PhysicalSize;

use crate::error::DesktopError;

pub(crate) use self::decoration::decorations;
pub(crate) use self::gpu::GpuCanvas;
#[cfg(feature = "bench")]
pub(crate) use self::gpu::Typesetter;
pub(crate) use self::layout::{Fit, Layout, TextSize};
pub(crate) use self::mark::{
    Arc, Figure, Gauge, Icon, Outline, Paint, Pointer, Rectangle, Ring, Silhouette, Strip, Target,
    clip_span, corners,
};
pub(crate) use self::scene::{Bounds, Pane, Scene};

pub(crate) trait Canvas {
    fn resize(&mut self, size: PhysicalSize<u32>);

    fn show(&mut self, scene: Scene);

    fn point(&mut self, pointer: Option<Pointer>);

    fn allow_composition(&mut self, caret: Option<Bounds>);

    fn entitle(&mut self, title: &str);

    fn request_frame(&mut self);

    fn paint(&mut self) -> Result<(), DesktopError>;
}
