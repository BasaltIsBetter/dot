//! Dot's desktop interface (macOS and Linux): a native window, black, painted by the GPU.
//!
//! The entry point is [`run`], called once by the binary on the main thread. Every displayed
//! text (title, menu, sign-in screen, status bar, errors) goes through the given [`Translator`].
//! While nothing connects Dot to Claude, the window shows the sign-in screen: a Claude account
//! through Claude Code, an Anthropic account through `ant`, or an API key. Once connected, the
//! window holds the conversation with Claude, written in the prompter and answered through the
//! given [`Chat`], above a status bar that shows where the window's [`Session`] stands.

mod app;
#[cfg(feature = "bench")]
pub mod bench;
mod canvas;
mod conversation;
mod editor;
mod error;
mod event;
mod fan;
mod keeping;
mod reply;
mod sessions;
mod settings;
mod shell;
mod sign_in;
mod skills;
mod sound;
mod status_bar;
mod worker;

use std::path::PathBuf;
use std::sync::Arc;

use dot_api::{
    Archive, Chat, Connector, Preferences, PromptHistory, Session, Settings, Translator, Workspace,
};
use winit::event_loop::EventLoop;

use crate::app::{DesktopApp, OnDesktop};
use crate::event::Delivery;
use crate::reply::SystemWakefulness;
use crate::sound::Speaker;

pub use crate::error::DesktopError;

/// The user's settings as Dot starts, with Dot's defaults and where each change is kept.
#[derive(Debug)]
pub struct Choices<F> {
    /// Where the settings are kept between launches; each change is saved there at once.
    pub preferences: F,
    /// The settings to start with, usually those kept from the last launch.
    pub settings: Settings,
    /// Dot's own settings: what `⌫` brings a setting back to, and what is not kept.
    pub defaults: Settings,
    /// The folder Dot was launched in, where the first session works; `None` without one.
    pub folder: Option<PathBuf>,
    /// Where the colours of new sessions start being drawn from: each new session takes one no
    /// other session has, picked from this seed; the first takes `settings.color`.
    pub seed: u64,
    /// The folders whose own Claude Code settings the user always lets Claude Code start with,
    /// usually those kept from the last launch; each folder the user comes to trust is kept
    /// through `preferences` at once.
    pub trusted: Vec<String>,
    /// The names of the skills the user marked as favourites, usually those kept from the last
    /// launch; each change is kept through `preferences` at once.
    pub favorites: Vec<String>,
}

/// Where Dot keeps, between two launches, the sessions of its window and the prompts sent.
#[derive(Debug)]
pub struct Keep<A, R> {
    /// The sessions: at the next launch, those that hold a conversation or a name open again as
    /// they were, in the same order, with their conversation shown again and what Claude
    /// remembers of it.
    pub archive: A,
    /// The prompts sent from every session, written again in the prompter with ↑ and ↓.
    pub prompts: R,
}

/// Opens Dot's window and blocks the thread until it closes.
///
/// The window has a native black background before it even appears, then the GPU paints it as
/// soon as macOS reports it visible. `connector` is asked in the background whether Dot is
/// connected to Claude; if not, the window offers to connect, and every slow step (keychain,
/// network, Claude Code) runs off the main thread.
///
/// Once connected, the window shows one session at a time, the others as cards in a column on
/// its right: `open` makes the session and the conversation of each one, the first when the
/// window opens, another each time the user adds one. The bar along its bottom shows the status
/// of the session shown, read in the background when the window opens and each time it comes
/// back to the front. Each prompt sent goes to the
/// session's conversation in the background, with the credential `connector` hands out, and the
/// reply streams in as it arrives, even while another session is shown; escape stops it.
///
/// While a session works, from the prompt sent until its reply ends, summary between two
/// prompts included, the Mac does not fall asleep on its own nor puts Dot in App Nap, however
/// long the user stays away; the screen still dims and sleeps. The Mac may sleep again while
/// Claude waits for the user to answer a question. Nothing keeps it awake when the user puts it
/// to sleep or closes its lid, nor on Linux.
///
/// The user's settings, in [`Choices`], decide the model, the effort and the summaries of every
/// reply, whether each action Claude wants to take on the Mac is put to the user in place of the
/// prompter or allowed at once, and how the window looks. They open over the conversation with
/// `⌘,`, `⌘` and the wheel, or a click on the model or the effort in the status bar; each
/// change applies at once and is kept off the main thread. A click on the name of a file Claude
/// changed
/// opens it in a small editor, read and saved at each keystroke through `workspace`, off the
/// main thread. Background work is stopped when the window closes, with the red button or `⌘Q`.
///
/// What the window holds is kept as it goes through [`Keep`], off the main thread: each
/// session's conversation and what its [`Chat`] remembers, the order of the sessions and the one
/// shown, the prompts sent. When the window opens, the sessions kept at the last launch open again
/// beside the first one, which gives way when it is still empty and has no folder of its own, or
/// the folder of one of them. In the prompter, ↑ on the first row writes the prompt sent before,
/// ↓ on the last row the one after, then back to what was being written.
///
/// # Errors
///
/// Returns [`DesktopError`] if the event loop, the window or the GPU fails to start, if the
/// drawing surface is lost along the way, or if the text cannot be drawn.
///
/// # Panics
///
/// Panics if called off the main thread: macOS only allows the event loop there.
pub fn run<T, K, S, H, W, F, A, R>(
    translator: &T,
    connector: K,
    open: impl FnMut(Option<PathBuf>) -> (S, H) + 'static,
    (workspace, choices, keep): (W, Choices<F>, Keep<A, R>),
) -> Result<(), DesktopError>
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
    let event_loop = EventLoop::<Delivery>::with_user_event().build()?;
    let proxy = Arc::new(event_loop.create_proxy());
    let speaker = Speaker::new(choices.seed);
    let parts = (
        proxy,
        Arc::new(workspace),
        Arc::new(SystemWakefulness),
        speaker,
    );
    let open = Box::new(open);
    let mut app = DesktopApp::<OnDesktop<T, K, S, H, W, F, A, R>>::new(
        translator,
        connector,
        open,
        (choices, keep),
        parts,
    );
    event_loop.run_app(&mut app)?;
    app.into_result()
}

#[cfg(test)]
#[path = "../../../tests/memory_ceiling.rs"]
mod memory_ceiling;
