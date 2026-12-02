mod loaded;

use std::time::{Duration, Instant};

use dot_api::{Hue, Skill};

use crate::bench::IdTranslator;
use crate::bench::conversation::{RETINA, WINDOW};
use crate::canvas::{Layout, Scene};
use crate::skills::{Context, Facts, Look, SessionSkills, SkillsPage, read_catalog};

const FAMILIES: [&str; 6] = [
    "rust",
    "m01",
    "domain",
    "figma:figma",
    "signal",
    "anthropic-skills:x",
];
const SKILLS: usize = 62;
const LOADED: [usize; 3] = [3, 17, 40];
const TOKENS: [u64; 6] = [24, 48, 121, 200, 288, 342];
const OPENED_A_WHILE_AGO: Duration = Duration::from_secs(1);
const DESCRIPTION: &str = "Use when the user asks about this kind of work: it explains the steps, the pitfalls and what to check before calling it done, in a few short paragraphs.";

/// The skills page as the window draws it at each frame: a catalog of 62 skills in six
/// families, three of them loaded, the pointer over the list.
pub struct SkillsBench {
    page: SkillsPage,
    skills: SessionSkills,
    offered: Vec<Skill>,
    layout: Layout,
    pointer: [f32; 2],
    now: Instant,
}

impl SkillsBench {
    /// Opens the page on a catalog already read, as a while after ⌘K.
    #[must_use]
    pub fn new() -> Self {
        let offered: Vec<Skill> = (0..SKILLS)
            .map(|index| Skill {
                name: format!("{}-skill-{index:02}", FAMILIES[index % FAMILIES.len()]),
                description: DESCRIPTION.to_owned(),
                tokens: TOKENS[index % TOKENS.len()],
            })
            .collect();
        let mut skills = SessionSkills::new(None);
        skills.read(Ok(offered.clone()));
        for index in LOADED {
            skills.load(&offered[index].name);
        }
        let now = Instant::now();
        let mut page = SkillsPage::default();
        page.open(now.checked_sub(OPENED_A_WHILE_AGO).unwrap_or(now));
        let layout = Layout::reflowed(WINDOW, RETINA);
        let pointer = [layout.width() - layout.scaled(200.0), layout.height() / 2.0];
        Self {
            page,
            skills,
            offered,
            layout,
            pointer,
            now,
        }
    }

    /// Draws the page as a frame does and returns how many rectangles and panes it laid.
    pub fn frame(&mut self) -> usize {
        let facts = Facts {
            skills: &self.skills,
            favorites: &[],
            context: Context {
                used: 147_000,
                base: 21_000,
                window: 1_000_000,
            },
            exchanges: 12,
            last_prompt: "why does the status bar jump when I resize?",
            busy: false,
            always: false,
            hue: Hue::Violet,
            sprites: true,
        };
        let look = Look {
            translator: &IdTranslator,
            layout: &self.layout,
            pointer: Some(self.pointer),
        };
        let mut scene = Scene {
            layout: self.layout,
            ..Scene::default()
        };
        self.page.draw(&mut scene, &facts, &look, self.now);
        scene.grounds.len() + scene.marks.len() + scene.panes.len()
    }

    /// Reads the catalog again, as when Claude Code answers: families, drawings, order.
    #[must_use]
    pub fn read(&self) -> usize {
        read_catalog(self.offered.clone())
    }
}

impl Default for SkillsBench {
    fn default() -> Self {
        Self::new()
    }
}
