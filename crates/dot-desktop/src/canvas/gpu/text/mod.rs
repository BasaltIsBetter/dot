mod shelf;

use std::sync::Arc;

use glyphon::{
    Cache, FontSystem, Metrics, Resolution, SwashCache, TextArea, TextAtlas, TextRenderer,
    Viewport, fontdb,
};

use self::shelf::Shelf;
use crate::canvas::layout::{Layout, TextSize};
use crate::canvas::scene::Run;
use crate::error::DesktopError;
use dot_transcript::Palette;

const FONTS: [&[u8]; 3] = [
    include_bytes!("../../../../assets/JetBrainsMono-Regular.ttf"),
    include_bytes!("../../../../assets/JetBrainsMono-Bold.ttf"),
    include_bytes!("../../../../assets/JetBrainsMono-Italic.ttf"),
];
const SHAPING_LOCALE: &str = "en-US";
const SIZES: [TextSize; 3] = [TextSize::Regular, TextSize::Small, TextSize::Tiny];

pub(crate) struct TextLayer {
    typesetter: Typesetter,
    swash_cache: SwashCache,
    viewport: Viewport,
    atlas: TextAtlas,
    renderer: TextRenderer,
    overlay: TextRenderer,
}

pub(crate) struct Typesetter {
    font_system: FontSystem,
    shelves: [Shelf; SIZES.len()],
}

impl TextLayer {
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Self {
        let cache = Cache::new(device);
        let mut atlas = TextAtlas::new(device, queue, &cache, format);
        let renderer =
            TextRenderer::new(&mut atlas, device, wgpu::MultisampleState::default(), None);
        let overlay =
            TextRenderer::new(&mut atlas, device, wgpu::MultisampleState::default(), None);

        Self {
            typesetter: Typesetter::new(),
            swash_cache: SwashCache::new(),
            viewport: Viewport::new(device, &cache),
            atlas,
            renderer,
            overlay,
        }
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        (runs, overlay): (&[Run<'_>], &[Run<'_>]),
        (layout, palette): (&Layout, Palette),
        resolution: Resolution,
    ) -> Result<(), DesktopError> {
        self.typesetter.keep_shaped(&[runs, overlay], layout);
        self.viewport.update(queue, resolution);

        let right = i32::try_from(resolution.width).unwrap_or(i32::MAX);
        for (renderer, runs) in [(&mut self.renderer, runs), (&mut self.overlay, overlay)] {
            let (font_system, areas) = self.typesetter.areas(runs, palette, right);
            renderer.prepare(
                device,
                queue,
                font_system,
                &mut self.atlas,
                &self.viewport,
                areas,
                &mut self.swash_cache,
            )?;
        }
        Ok(())
    }

    pub(crate) fn render(&self, pass: &mut wgpu::RenderPass<'_>) -> Result<(), DesktopError> {
        self.renderer.render(&self.atlas, &self.viewport, pass)?;
        Ok(())
    }

    pub(crate) fn render_overlay(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
    ) -> Result<(), DesktopError> {
        self.overlay.render(&self.atlas, &self.viewport, pass)?;
        Ok(())
    }

    pub(crate) fn trim(&mut self) {
        self.atlas.trim();
    }
}

impl Typesetter {
    pub(crate) fn new() -> Self {
        let mut fonts = fontdb::Database::new();
        for font in FONTS {
            fonts.load_font_source(fontdb::Source::Binary(Arc::new(font)));
        }
        Self {
            font_system: FontSystem::new_with_locale_and_db(SHAPING_LOCALE.to_owned(), fonts),
            shelves: Default::default(),
        }
    }

    pub(crate) fn keep_shaped(&mut self, layers: &[&[Run<'_>]], layout: &Layout) {
        for size in SIZES {
            let metrics = Metrics::new(layout.font_size_of(size), layout.line_height_of(size));
            self.shelves[shelf_of(size)].keep_shaped(
                &mut self.font_system,
                layers,
                (size, metrics),
            );
        }
    }

    pub(crate) fn areas<'a>(
        &'a mut self,
        runs: &[Run<'_>],
        palette: Palette,
        right: i32,
    ) -> (&'a mut FontSystem, impl Iterator<Item = TextArea<'a>>) {
        let shelves = &self.shelves;
        let areas = runs
            .iter()
            .flat_map(move |run| shelves[shelf_of(run.size)].areas(run, palette, right));
        (&mut self.font_system, areas)
    }
}

const fn shelf_of(size: TextSize) -> usize {
    match size {
        TextSize::Regular => 0,
        TextSize::Small => 1,
        TextSize::Tiny => 2,
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/canvas/gpu/text/mod.rs"]
mod tests;
