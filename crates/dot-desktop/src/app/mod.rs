mod answer;
mod fan;
mod frame;
mod handler;
mod input;
mod kept;
mod settings;
mod skills;
mod sound;

use std::marker::PhantomData;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use dot_api::{
    Archive, Chat, Connector, Preferences, PromptHistory, Session, Settings, Translator, Workspace,
};
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event_loop::EventLoopProxy;
use winit::keyboard::ModifiersState;

use self::sound::Heeded;
use crate::app::input::Editing;
use crate::canvas::{Canvas, GpuCanvas, Layout, Strip};
use crate::conversation::{Pulse, Recall};
use crate::editor::DiskNews;
use crate::error::DesktopError;
use crate::event::{Delivery, Flow, WindowAction};
use crate::fan::Fan;
use crate::keeping::{Keeping, KeptNews};
use crate::reply::{ReplyNews, SystemWakefulness, Wakefulness};
use crate::sessions::{NameField, SessionKey, Sessions};
use crate::settings::{Keeper, SettingsNews, SettingsScreen};
use crate::shell::ChosenFolder;
use crate::sign_in::{Report, SignIn};
use crate::skills::{SkillsNews, SkillsPage};
use crate::sound::{Output, Sounds, Speaker};
use crate::status_bar::{StatusBar, StatusNews};
use crate::worker::{Mailbox, Workers};
use crate::{Choices, Keep};
use dot_transcript::{Glide, to_f32};

pub(crate) trait Parts {
    type Translator: Translator;
    type Connector: Connector + 'static;
    type Session: Session + 'static;
    type Chat: Chat + 'static;
    type Workspace: Workspace + 'static;
    type Preferences: Preferences + 'static;
    type Archive: Archive + 'static;
    type Prompts: PromptHistory + 'static;
    type Wakefulness: Wakefulness;
    type Mailbox: Mailbox<Report>
        + Mailbox<StatusNews>
        + Mailbox<(SessionKey, ReplyNews)>
        + Mailbox<DiskNews>
        + Mailbox<SettingsNews>
        + Mailbox<ChosenFolder>
        + Mailbox<KeptNews>
        + Mailbox<SkillsNews>;
    type Canvas: Canvas;
    type Output: Output;
}

type Talking<T, K, S, H> = fn() -> (T, K, S, H);
type Holding<W, F, A, R> = fn() -> (W, F, A, R);

pub(crate) struct OnDesktop<T, K, S, H, W, F, A, R>(
    PhantomData<Talking<T, K, S, H>>,
    PhantomData<Holding<W, F, A, R>>,
);

pub(crate) type Starting<P> = (
    Choices<<P as Parts>::Preferences>,
    Keep<<P as Parts>::Archive, <P as Parts>::Prompts>,
);

pub(crate) type Wiring<P> = (
    <P as Parts>::Mailbox,
    Arc<<P as Parts>::Workspace>,
    Arc<<P as Parts>::Wakefulness>,
    <P as Parts>::Output,
);

pub(crate) type Opener<P> =
    Box<dyn FnMut(Option<PathBuf>) -> (<P as Parts>::Session, <P as Parts>::Chat)>;

pub(crate) struct DesktopApp<'a, P: Parts> {
    translator: &'a P::Translator,
    sign_in: SignIn<P::Connector, P::Mailbox>,
    status_bar: StatusBar<P::Mailbox>,
    sessions: Sessions<P>,
    editing: Editing<P::Workspace, P::Mailbox>,
    open: Opener<P>,
    connector: Arc<P::Connector>,
    settings: Settings,
    keeper: Keeper<P::Preferences, P::Mailbox>,
    keeping: Keeping<P::Archive, P::Prompts, P::Mailbox>,
    recall: Recall,
    settings_screen: SettingsScreen,
    skills_page: SkillsPage,
    favorites: Vec<String>,
    skill_readers: Workers<P::Mailbox>,
    fan: Option<Fan>,
    model_tuned: Option<(SessionKey, Instant)>,
    effort_tuned: Option<(SessionKey, Instant)>,
    reading: Glide,
    strip: Option<Strip>,
    renaming: Option<NameField>,
    launch_folder: Option<PathBuf>,
    key_check: Option<String>,
    key_shown: Option<String>,
    mailbox: P::Mailbox,
    screen: Screen,
    canvas: Option<P::Canvas>,
    window: WindowState,
    wake_at: Option<Instant>,
    ribbon_pulse: Pulse,
    title_mark: Option<&'static str>,
    sounds: Sounds<P::Output>,
    heeded: Heeded,
    entitled: bool,
    failure: Option<DesktopError>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    SignIn,
    Chat,
}

#[derive(Debug, Default)]
struct WindowState {
    size: PhysicalSize<u32>,
    scale_factor: f64,
    cursor: Option<PhysicalPosition<f64>>,
    focused: bool,
    hidden: bool,
    modifiers: ModifiersState,
    pressing: bool,
    last_press: Option<(Instant, [f32; 2], u8)>,
}

impl<T, K, S, H, W, F, A, R> Parts for OnDesktop<T, K, S, H, W, F, A, R>
where
    T: Translator,
    K: Connector + 'static,
    S: Session + 'static,
    H: Chat + 'static,
    W: Workspace + 'static,
    F: Preferences + 'static,
    A: Archive + 'static,
    R: PromptHistory + 'static,
{
    type Translator = T;
    type Connector = K;
    type Session = S;
    type Chat = H;
    type Workspace = W;
    type Preferences = F;
    type Archive = A;
    type Prompts = R;
    type Wakefulness = SystemWakefulness;
    type Mailbox = Arc<EventLoopProxy<Delivery>>;
    type Canvas = GpuCanvas;
    type Output = Speaker;
}

impl<'a, P: Parts> DesktopApp<'a, P> {
    pub(crate) fn new(
        translator: &'a P::Translator,
        connector: P::Connector,
        mut open: Opener<P>,
        (choices, keep): Starting<P>,
        (mailbox, workspace, wakefulness, output): Wiring<P>,
    ) -> Self {
        let connector = Arc::new(connector);
        let archive = Arc::new(keep.archive);
        let Choices {
            preferences,
            settings,
            defaults,
            folder,
            seed,
            trusted,
            favorites,
        } = choices;
        let answering = (settings.permissions, settings.tuning);
        let mut sessions = Sessions::new(
            open(folder.clone()),
            &connector,
            (answering, &mailbox),
            (settings.color, seed),
            Arc::clone(&archive),
            wakefulness,
        );
        sessions.trusted().trust_all(trusted);
        sessions.active_mut().folder.clone_from(&folder);
        Self {
            translator,
            sign_in: SignIn::new(Arc::clone(&connector), mailbox.clone()),
            status_bar: StatusBar::new(mailbox.clone()),
            editing: Editing::new(workspace, mailbox.clone()),
            sessions,
            open,
            connector,
            settings,
            keeper: Keeper::new(preferences, defaults, mailbox.clone()),
            keeping: Keeping::new(archive, keep.prompts, mailbox.clone()),
            recall: Recall::default(),
            settings_screen: SettingsScreen::new(),
            skills_page: SkillsPage::default(),
            favorites,
            skill_readers: Workers::new(mailbox.clone()),
            fan: None,
            model_tuned: None,
            effort_tuned: None,
            reading: settings::reading_glide(&settings),
            strip: None,
            renaming: None,
            launch_folder: folder,
            key_check: None,
            key_shown: None,
            mailbox,
            screen: Screen::SignIn,
            canvas: None,
            window: WindowState::default(),
            wake_at: None,
            ribbon_pulse: Pulse::default(),
            title_mark: None,
            sounds: Sounds::new(output, (settings.sound, settings.volume)),
            heeded: Heeded::default(),
            entitled: false,
            failure: None,
        }
    }

    pub(crate) fn into_result(self) -> Result<(), DesktopError> {
        self.failure.map_or(Ok(()), Err)
    }

    fn paint(&mut self, now: Instant) -> Result<(), DesktopError> {
        self.compose(now);
        self.canvas.as_mut().map_or(Ok(()), Canvas::paint)
    }

    fn handle(&mut self, action: WindowAction, now: Instant) -> Flow {
        let painted = match action {
            WindowAction::Close => return Flow::Exit,
            WindowAction::Paint if self.window.hidden => Ok(()),
            WindowAction::Paint => self.paint(now),
            WindowAction::Hide => {
                self.window.hidden = true;
                self.flow_replies(now);
                Ok(())
            }
            WindowAction::Show => {
                self.window.hidden = false;
                self.paint(now)
            }
            WindowAction::Resize(size) => {
                self.window.size = size;
                if let Some(canvas) = self.canvas.as_mut() {
                    canvas.resize(size);
                }
                self.request_frame();
                Ok(())
            }
            other => {
                self.follow_input(other, now);
                self.listen(now);
                self.keep_what_changed(now);
                Ok(())
            }
        };

        match painted {
            Ok(()) => Flow::Continue,
            Err(error) => self.stop_on(error),
        }
    }

    fn deliver(&mut self, delivery: Delivery, now: Instant) {
        match delivery {
            Delivery::SignIn(report) => {
                self.connection_news(&report, now);
                self.sign_in.report(report);
                self.enter_chat_once_connected();
            }
            Delivery::Folder(ChosenFolder(folder)) => {
                self.open_session_in(Some(folder));
                self.cue(crate::sound::Cue::Spawn, now);
                self.keep_what_changed(now);
            }
            Delivery::Session(status) => self.status_bar.report(status),
            Delivery::Reply(key, news) => {
                let unseen = news.is_a_piece() && self.sessions.active().key != key;
                self.hear(key, news, now);
                if self.window.hidden {
                    self.flow_replies(now);
                }
                if unseen {
                    self.wake_for_an_unseen_piece(now);
                    return;
                }
            }
            Delivery::Disk(news) => self.disk_news(news, now),
            Delivery::Settings(news) => self.settings_news(&news, now),
            Delivery::Kept(news) => {
                self.kept_news(news, now);
                self.keep_what_changed(now);
            }
            Delivery::Skills(news) => self.skills_news(news),
        }
        self.listen(now);
        self.request_frame();
    }

    fn enter_chat_once_connected(&mut self) {
        if self.screen == Screen::SignIn && self.sign_in.connection().is_some() {
            self.screen = Screen::Chat;
        }
    }

    fn open_session(&mut self) {
        let folder = self.sessions.active().folder.clone();
        self.open_session_in(folder);
    }

    fn refresh_status(&mut self) {
        let active = self.sessions.active();
        let session = Arc::clone(&active.session);
        self.status_bar.refresh(active.key, session);
    }

    fn request_frame(&mut self) {
        if let Some(canvas) = self.canvas.as_mut() {
            canvas.request_frame();
        }
    }

    fn layout(&self, now: Instant) -> Layout {
        let window = &self.window;
        match self.screen {
            Screen::SignIn => Layout::zoomed_to(window.size, window.scale_factor, self.size()),
            Screen::Chat => Layout::fitted(window.size, window.scale_factor, self.fit(now)),
        }
    }

    fn pointer(&self) -> Option<[f32; 2]> {
        self.window
            .cursor
            .map(|cursor| [to_f32(cursor.x), to_f32(cursor.y)])
    }

    fn stop_on(&mut self, error: DesktopError) -> Flow {
        self.failure = Some(error);
        Flow::Exit
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/app/mod.rs"]
pub(crate) mod tests;
