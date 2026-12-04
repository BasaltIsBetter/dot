mod input;

use std::sync::Arc;
use std::time::Instant;

use dot_api::{Connector, Listing, Session, Settings, Text};
use winit::keyboard::Key;

use crate::app::{DesktopApp, Parts, Screen};
use crate::canvas::{Layout, Scene, Strip};
use crate::event::Keystroke;
use crate::sessions::Sessions;
use crate::skills::{Context, Facts, Look, SkillsNews, summary};
use crate::status_bar::{Browsing, StatusBar};

const TOGGLE_KEY: &str = "k";

impl<P: Parts> DesktopApp<'_, P> {
    pub(super) fn toggles_skills(keystroke: &Keystroke) -> bool {
        keystroke.modifiers.super_key()
            && matches!(&keystroke.key, Key::Character(character) if character == TOGGLE_KEY)
    }

    pub(super) fn open_skills(&mut self, now: Instant) {
        if self.screen != Screen::Chat || self.editing.is_open() || self.settings_screen.is_open() {
            return;
        }
        self.fan = None;
        self.renaming = None;
        self.skills_page.open(now);
        let active = self.sessions.active_mut();
        active.conversation.select_release(now);
        active.replies.report_skills();
        if active.tuning.skills == Listing::WhenNamed {
            self.read_skills();
        }
    }

    pub(super) fn close_skills(&mut self) {
        self.sounds.stop_bed();
        self.skills_page.close();
    }

    pub(super) fn skills_news(&mut self, news: SkillsNews) {
        if let Some((_, opened)) = self.sessions.by_key_mut(news.key) {
            opened.skills.read(news.read);
        }
    }

    pub(super) fn skills_over(&self, scene: &mut Scene, layout: &Layout, now: Instant) {
        let facts = facts_of(&self.sessions, &self.favorites, &self.settings);
        let look = Look {
            translator: self.translator,
            layout,
            pointer: self.pointer(),
        };
        self.skills_page.draw(scene, &facts, &look, now);
    }

    pub(super) fn skills_strip(&self, layout: &Layout) -> Strip {
        let facts = facts_of(&self.sessions, &self.favorites, &self.settings);
        let browsing = Browsing {
            query: self.skills_page.filter().to_owned(),
            summary: summary(&facts, self.translator),
        };
        StatusBar::<P::Mailbox>::browsing(self.translator, layout, &browsing)
    }

    fn read_skills(&mut self) {
        let active = self.sessions.active_mut();
        let key = active.key;
        let Some(catalog) = active.skills.begin_reading() else {
            return;
        };
        let connector = Arc::clone(&self.connector);
        self.skill_readers.spawn(
            move |cancellation| {
                let read = connector
                    .credential(cancellation)
                    .map_err(|error| error.failure().text())
                    .and_then(|credential| {
                        catalog
                            .skills(&credential, cancellation)
                            .map_err(|error| {
                                tracing::warn!(%error, cause = ?std::error::Error::source(&error).map(ToString::to_string), "the skills were not read");
                                error.failure().text()
                            })
                    });
                SkillsNews { key, read }
            },
            move || {
                Some(SkillsNews {
                    key,
                    read: Err(Text::SkillsClaudeCodeSilent),
                })
            },
        );
    }
}

pub(super) fn facts_of<'a, P: Parts>(
    sessions: &'a Sessions<P>,
    favorites: &'a [String],
    settings: &Settings,
) -> Facts<'a> {
    let active = sessions.active();
    let spending = active.session.spending();
    Facts {
        skills: &active.skills,
        favorites,
        context: Context {
            used: spending.usage.context_tokens,
            base: spending.usage.base_tokens,
            window: active.tuning.model.context_window,
        },
        exchanges: active.conversation.exchanges(),
        last_prompt: active.conversation.last_opening(),
        busy: active.conversation.is_live(),
        always: active.tuning.skills == Listing::Always,
        hue: active.identity.hue,
        sprites: settings.skill_sprites.is_on(),
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/app/skills/mod.rs"]
mod tests;
