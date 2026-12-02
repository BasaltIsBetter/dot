mod list;
mod map;
mod pen;
mod text;

use std::time::Instant;

use dot_api::{Hue, Text, Translator};
use dot_transcript::opacity;

use crate::canvas::{Layout, Scene};
use crate::conversation::Stage;
use crate::skills::SkillsPage;
use crate::skills::board::{Board, Context, Shown};
use crate::skills::stock::SessionSkills;

use self::pen::Pen;

pub(crate) use self::text::summary;

pub(crate) struct Facts<'a> {
    pub(crate) skills: &'a SessionSkills,
    pub(crate) favorites: &'a [String],
    pub(crate) context: Context,
    pub(crate) exchanges: u64,
    pub(crate) last_prompt: &'a str,
    pub(crate) busy: bool,
    pub(crate) always: bool,
    pub(crate) hue: Hue,
    pub(crate) sprites: bool,
}

pub(crate) struct Look<'a, T> {
    pub(crate) translator: &'a T,
    pub(crate) layout: &'a Layout,
    pub(crate) pointer: Option<[f32; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Offer {
    Read,
    Reading,
    Failed(Text),
    Always,
    Empty,
}

impl Facts<'_> {
    pub(crate) fn offer(&self) -> Offer {
        if self.always {
            return Offer::Always;
        }
        if let Some(catalog) = self.skills.catalog() {
            if catalog.entries().is_empty() {
                return Offer::Empty;
            }
            return Offer::Read;
        }
        match self.skills.failure() {
            Some(failure) if !self.skills.is_reading() => Offer::Failed(failure),
            _ => Offer::Reading,
        }
    }
}

impl Offer {
    pub(crate) const fn text(self) -> Text {
        match self {
            Self::Read | Self::Reading => Text::SkillsReading,
            Self::Failed(failure) => failure,
            Self::Always => Text::SkillsAlwaysListed,
            Self::Empty => Text::SkillsNoneInstalled,
        }
    }
}

impl SkillsPage {
    pub(crate) fn board<'a>(&self, layout: &Layout, facts: &Facts<'a>) -> Board<'a> {
        let shown = Shown {
            catalog: facts.skills.catalog().filter(|_| !facts.always),
            loaded: facts.skills.loaded(),
            favorites: facts.favorites,
            context: facts.context,
            exchanges: facts.exchanges,
        };
        Board::of(layout, &shown, (self.filter(), self.scroll()))
    }

    pub(crate) fn draw(
        &self,
        scene: &mut Scene,
        facts: &Facts<'_>,
        look: &Look<'_, impl Translator>,
        now: Instant,
    ) {
        let shown = self.shown(now);
        if shown <= 0.0 {
            return;
        }
        if shown >= 1.0 {
            scene.panes.clear();
            scene.grounds.clear();
            scene.marks.clear();
        } else {
            scene.fade_around(Stage::of(look.layout).middle(), opacity(1.0 - shown), 1.0);
        }
        let board = self.board(look.layout, facts);
        let mut pen = Pen::new(look.layout, shown);
        self.draw_map(&mut pen, (&board, facts), (look, now));
        self.draw_list(&mut pen, (&board, facts), (look, now));
        scene.grounds.extend(pen.grounds);
        scene.marks.extend(pen.marks);
        scene.panes.extend(pen.panes);
        scene.animating |= self.is_moving(now);
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/skills/view/mod.rs"]
pub(crate) mod tests;
