use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use dot_api::{
    Cancellation, CatalogError, CatalogFailure, Connection, Credential, ReplyEvent, Skill,
    SkillCatalog,
};
use winit::dpi::PhysicalPosition;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::*;
use crate::app::DesktopApp;
use crate::app::tests::RecordingCanvas;
use crate::app::tests::{
    IdTranslator, RETINA, TestApp, act, canvas_of, choices_with, deliver, keystroke, named, opener,
    shown_strip, status_of_the_shown, test_keep, typed, until_replied,
};
use crate::canvas::{Pointer, Target};
use crate::event::{Delivery, WindowAction};
use crate::reply::tests::{ScriptedChat, connected, wait_until};
use crate::settings::tests::MemoryPreferences;
use crate::sign_in::Report;
use crate::skills::Held;
use crate::sound::{Bed, Command};

const PATIENCE: Duration = Duration::from_secs(5);
const ORIGIN: [f32; 2] = [1_200.0, 700.0];

struct Shelf(Result<Vec<Skill>, CatalogFailure>);

impl SkillCatalog for Shelf {
    fn skills(
        &self,
        _credential: &Credential,
        _cancellation: &Cancellation,
    ) -> Result<Vec<Skill>, CatalogError> {
        self.0.clone().map_err(CatalogError::new)
    }
}

struct Opened {
    app: TestApp,
    receiver: Receiver<Delivery>,
    loaded: Arc<Mutex<Vec<String>>>,
    favorites: Arc<Mutex<Vec<Vec<String>>>>,
}

fn skill(name: &str, tokens: u64) -> Skill {
    Skill {
        name: name.to_owned(),
        description: format!("What {name} does."),
        tokens,
    }
}

fn chatting_with(read: Option<Result<Vec<Skill>, CatalogFailure>>) -> Opened {
    let chat = ScriptedChat {
        catalog: read.map(|read| Arc::new(Shelf(read)) as Arc<dyn SkillCatalog>),
        pieces: vec![ReplyEvent::Text("Bonjour".into())],
        ..ScriptedChat::default()
    };
    let loaded = Arc::clone(&chat.loaded);
    let preferences = MemoryPreferences::default();
    let favorites = Arc::clone(&preferences.favorites);
    let (sender, receiver) = mpsc::channel();
    let mut app: TestApp = DesktopApp::new(
        &IdTranslator,
        connected(),
        opener(chat),
        (choices_with(preferences), test_keep()),
        (sender, Arc::default(), Arc::default(), Vec::new()),
    );
    app.canvas = Some(RecordingCanvas::default());
    app.window.size = crate::app::tests::RETINA_SIZE;
    app.window.scale_factor = RETINA;
    app.window.focused = true;
    let now = Instant::now();
    deliver(
        &mut app,
        Delivery::SignIn(Report::Checked(Ok(Some(Connection::ApiKey)))),
        now,
    );
    let status = status_of_the_shown(&app);
    deliver(&mut app, status, now);
    Opened {
        app,
        receiver,
        loaded,
        favorites,
    }
}

fn read_and_opened() -> Opened {
    let mut opened = chatting_with(Some(Ok(vec![
        skill("rust-router", 300),
        skill("simplify", 70),
    ])));
    act(&mut opened.app, command("k"));
    until(&mut opened, "the catalog is read", |app| {
        app.sessions.active().skills.catalog().is_some()
    });
    opened
}

fn command(letter: &str) -> WindowAction {
    let WindowAction::Key(mut stroke) = keystroke(Key::Character(letter.into()), Some(letter))
    else {
        unreachable!("a keystroke is a key");
    };
    stroke.modifiers = ModifiersState::SUPER;
    WindowAction::Key(stroke)
}

fn texts(app: &TestApp) -> Vec<String> {
    canvas_of(app)
        .shown
        .panes
        .iter()
        .flat_map(|pane| &pane.lines)
        .map(|placed| {
            placed
                .line
                .spans
                .iter()
                .map(|span| span.text.as_str())
                .collect()
        })
        .collect()
}

fn until(opened: &mut Opened, what: &str, done: impl Fn(&TestApp) -> bool) {
    let started = Instant::now();
    while !done(&opened.app) {
        assert!(started.elapsed() < PATIENCE, "{what}");
        if let Ok(delivery) = opened.receiver.recv_timeout(Duration::from_millis(10)) {
            deliver(&mut opened.app, delivery, Instant::now());
        }
    }
}

fn point(app: &mut TestApp, [x, y]: [f32; 2]) {
    act(
        app,
        WindowAction::Point(PhysicalPosition::new(f64::from(x), f64::from(y))),
    );
}

fn with_an_exchange(opened: &mut Opened) {
    act(&mut opened.app, named(NamedKey::Escape));
    act(&mut opened.app, typed("Salut"));
    act(&mut opened.app, named(NamedKey::Enter));
    until_replied(&mut opened.app, &opened.receiver);
    act(&mut opened.app, command("k"));
}

fn largest_block(app: &TestApp) -> [f32; 2] {
    let layout = app.layout(Instant::now());
    let facts = facts_of(&app.sessions, &app.favorites, &app.settings);
    let board = app.skills_page.board(&layout, &facts);
    let area = board
        .blocks
        .iter()
        .map(|block| block.area)
        .max_by(|first, second| {
            (first.width * first.height).total_cmp(&(second.width * second.height))
        })
        .unwrap();
    [area.left + area.width / 2.0, area.top + area.height / 2.0]
}

#[test]
fn command_k_opens_the_page_and_closes_it() {
    let mut opened = chatting_with(None);

    act(&mut opened.app, command("k"));
    assert!(opened.app.skills_page.is_open());
    assert!(shown_strip(&opened.app).contains("skills-title"));

    act(&mut opened.app, command("k"));
    assert!(!opened.app.skills_page.is_open());
}

#[test]
fn escape_and_a_right_click_close_the_page() {
    let mut opened = chatting_with(None);

    act(&mut opened.app, command("k"));
    act(&mut opened.app, named(NamedKey::Escape));
    assert!(!opened.app.skills_page.is_open());

    act(&mut opened.app, command("k"));
    act(&mut opened.app, WindowAction::PressRight);
    assert!(!opened.app.skills_page.is_open());
    assert!(opened.app.fan.is_none());
}

#[test]
fn the_page_does_not_open_over_the_settings_or_the_sign_in() {
    let mut opened = chatting_with(None);
    act(&mut opened.app, command(","));

    act(&mut opened.app, command("k"));
    assert!(!opened.app.skills_page.is_open());

    let mut signing = crate::app::tests::signing_in();
    act(&mut signing, command("k"));
    assert!(!signing.skills_page.is_open());
}

#[test]
fn the_status_bar_counts_the_skills_and_opens_the_page() {
    let mut opened = chatting_with(None);
    assert!(shown_strip(&opened.app).contains("◈ status-skills"));

    let layout = opened.app.layout(Instant::now());
    let strip = opened.app.strip.as_ref().unwrap();
    let [start, _] = strip
        .targets
        .iter()
        .find(|(target, _)| *target == Target::Skills)
        .unwrap()
        .1;
    point(
        &mut opened.app,
        [layout.strip_x(start) + 1.0, layout.strip_middle()],
    );
    act(&mut opened.app, WindowAction::Press);

    assert!(opened.app.skills_page.is_open());
}

#[test]
fn the_wheel_opens_the_page_once_the_pointer_passes_the_circle() {
    let mut opened = chatting_with(None);
    let scale = opened.app.layout(Instant::now()).scale();
    point(&mut opened.app, ORIGIN);
    act(&mut opened.app, WindowAction::PressRight);

    point(&mut opened.app, [ORIGIN[0], ORIGIN[1] + 50.0 * scale]);
    assert!(opened.app.fan.is_some());
    point(&mut opened.app, [ORIGIN[0], ORIGIN[1] + 100.0 * scale]);

    assert!(opened.app.fan.is_none());
    assert!(opened.app.skills_page.is_open());
}

#[test]
fn opening_reads_what_claude_code_offers_and_lists_it() {
    let opened = read_and_opened();

    let texts = texts(&opened.app);
    assert!(texts.iter().any(|text| text == "rust-router"));
    assert!(texts.iter().any(|text| text == "simplify"));
}

#[test]
fn a_catalog_that_cannot_be_read_says_why() {
    let mut opened = chatting_with(Some(Err(CatalogFailure::NotThroughClaudeCode)));
    act(&mut opened.app, command("k"));

    until(&mut opened, "the failure arrives", |app| {
        app.sessions.active().skills.failure().is_some()
    });

    assert!(texts(&opened.app).contains(&"skills-only-through-claude-code".to_owned()));
}

#[test]
fn enter_loads_the_skill_chosen_for_claude_and_the_bar_counts_it() {
    let mut opened = read_and_opened();

    act(&mut opened.app, named(NamedKey::Enter));

    assert_eq!(
        opened.app.sessions.active().skills.loaded(),
        ["rust-router"]
    );
    let loaded = Arc::clone(&opened.loaded);
    wait_until("Claude has the skill loaded", || {
        *loaded.lock().unwrap() == ["rust-router"]
    });
    act(&mut opened.app, named(NamedKey::Escape));
    until(&mut opened, "the report arrives", |app| {
        shown_strip(app).contains("status-skills-listed")
    });
}

#[test]
fn a_loaded_skill_waits_beside_the_conversation_once_the_page_is_closed() {
    let mut opened = read_and_opened();
    act(&mut opened.app, named(NamedKey::Enter));

    act(&mut opened.app, named(NamedKey::Escape));
    until(&mut opened, "the page closes", |app| {
        !app.skills_page.is_open()
    });
    act(&mut opened.app, WindowAction::Paint);

    assert!(texts(&opened.app).contains(&"◇ rust-router".to_owned()));
}

#[test]
fn backspace_unloads_the_last_skill_loaded() {
    let mut opened = read_and_opened();
    act(&mut opened.app, named(NamedKey::Enter));
    act(&mut opened.app, named(NamedKey::Enter));
    assert_eq!(
        opened.app.sessions.active().skills.loaded(),
        ["rust-router", "simplify"]
    );

    act(&mut opened.app, named(NamedKey::Backspace));

    assert_eq!(
        opened.app.sessions.active().skills.loaded(),
        ["rust-router"]
    );
    let loaded = Arc::clone(&opened.loaded);
    wait_until("Claude no longer has it loaded", || {
        *loaded.lock().unwrap() == ["rust-router"]
    });
}

#[test]
fn typing_searches_the_list_and_never_reaches_the_prompter() {
    let mut opened = read_and_opened();

    act(&mut opened.app, typed("sim"));

    assert_eq!(opened.app.skills_page.filter(), "sim");
    assert!(opened.app.sessions.active().conversation.is_untouched());
}

#[test]
fn a_star_keeps_the_favourite_for_the_next_launch() {
    let mut opened = read_and_opened();

    act(&mut opened.app, typed("*"));

    assert_eq!(opened.app.favorites, ["rust-router"]);
    let kept = Arc::clone(&opened.favorites);
    wait_until("the favourites are kept", || {
        kept.lock().unwrap().last() == Some(&vec!["rust-router".to_owned()])
    });
    act(&mut opened.app, typed("*"));
    assert_eq!(opened.app.favorites, Vec::<String>::new());
}

#[test]
fn a_click_on_the_conversation_goes_back_to_its_last_exchange() {
    let mut opened = read_and_opened();
    with_an_exchange(&mut opened);
    let at = largest_block(&opened.app);

    point(&mut opened.app, at);
    act(&mut opened.app, WindowAction::Press);
    act(&mut opened.app, WindowAction::Release);

    assert!(!opened.app.skills_page.is_open());
    assert!(opened.app.sessions.active().conversation.has_exchanges());
}

#[test]
fn dragging_the_conversation_out_forgets_it_but_keeps_the_skills() {
    let mut opened = read_and_opened();
    act(&mut opened.app, named(NamedKey::Enter));
    with_an_exchange(&mut opened);
    let at = largest_block(&opened.app);
    let layout = opened.app.layout(Instant::now());
    let facts = facts_of(
        &opened.app.sessions,
        &opened.app.favorites,
        &opened.app.settings,
    );
    let list = opened.app.skills_page.board(&layout, &facts).frame.list[0];

    point(&mut opened.app, at);
    act(&mut opened.app, WindowAction::Press);
    point(&mut opened.app, [list + 10.0, at[1]]);
    assert!(matches!(
        opened.app.skills_page.drag().map(|drag| &drag.held),
        Some(Held::Conversation)
    ));
    act(&mut opened.app, WindowAction::Release);

    assert!(!opened.app.sessions.active().conversation.has_exchanges());
    assert_eq!(
        opened.app.sessions.active().skills.loaded(),
        ["rust-router"]
    );
    let loaded = Arc::clone(&opened.loaded);
    wait_until(
        "the skill stays loaded once the conversation is forgotten",
        || loaded.lock().unwrap().contains(&"rust-router".to_owned()),
    );
}

#[test]
fn closing_the_page_or_leaving_the_window_in_the_middle_of_a_drag_stops_its_clicks() {
    for closing in [
        named(NamedKey::Escape),
        command("k"),
        WindowAction::PressRight,
        WindowAction::Blur,
    ] {
        let mut opened = read_and_opened();
        with_an_exchange(&mut opened);
        let at = largest_block(&opened.app);
        point(&mut opened.app, at);
        act(&mut opened.app, WindowAction::Press);
        point(&mut opened.app, [at[0] - 40.0, at[1]]);
        assert!(opened.app.skills_page.is_dragging());

        act(&mut opened.app, closing);

        let beds: Vec<&Command> = opened
            .app
            .sounds
            .output()
            .iter()
            .filter(|command| matches!(command, Command::Bed(_)))
            .collect();
        assert!(matches!(
            beds.first(),
            Some(Command::Bed(Bed::Start { .. }))
        ));
        assert!(matches!(beds.last(), Some(Command::Bed(Bed::Stop))));
    }
}

#[test]
fn the_pointer_is_a_live_ring_over_the_page() {
    let mut opened = read_and_opened();
    let position = PhysicalPosition::new(300.0, 300.0);
    act(&mut opened.app, WindowAction::Point(position));
    let now = Instant::now();
    let app = &opened.app;

    let pointer = app.pointer_mark(&app.layout(now), now);

    assert_eq!(pointer, Some(Pointer::at(position, 2.0 * app.size(), true)));
}
