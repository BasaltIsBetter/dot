/// The weight and slant of a piece of text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Face {
    /// Upright, regular weight.
    #[default]
    Regular,
    /// Upright, bold: Markdown's `**strong**` and headings.
    Bold,
    /// Slanted, regular weight: Markdown's `*emphasis*`.
    Italic,
    /// Slanted and bold.
    BoldItalic,
}

/// How a piece of text is set: its face, and what is drawn with it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is a decoration of its own, that a span carries or not in any mix"
)]
pub struct Style {
    /// Its weight and slant.
    pub face: Face,
    /// Whether it sits on a quiet ground, as code within a sentence does.
    pub ground: bool,
    /// Whether a line is drawn through it, as Markdown's `~~struck~~` text.
    pub struck: bool,
    /// Whether a line is drawn under it, as under the choice in focus among Claude's questions.
    pub underlined: bool,
    /// Whether its box-drawing characters (`─ │ ╭ ┼`…) are drawn as lines that join those of
    /// the cells around them, rather than in the font, whose strokes stop short of the edges
    /// of a cell taller than the font.
    pub ruled: bool,
}

impl Face {
    /// Returns whether the face is bold.
    #[must_use]
    pub const fn is_bold(self) -> bool {
        matches!(self, Self::Bold | Self::BoldItalic)
    }

    /// Returns whether the face is slanted.
    #[must_use]
    pub const fn is_italic(self) -> bool {
        matches!(self, Self::Italic | Self::BoldItalic)
    }

    pub(crate) const fn of(bold: bool, italic: bool) -> Self {
        match (bold, italic) {
            (false, false) => Self::Regular,
            (true, false) => Self::Bold,
            (false, true) => Self::Italic,
            (true, true) => Self::BoldItalic,
        }
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-transcript/markdown/style.rs"]
mod tests;
