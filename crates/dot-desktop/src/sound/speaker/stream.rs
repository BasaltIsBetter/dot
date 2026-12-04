use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender, TrySendError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, ErrorKind, SupportedBufferSize};

use crate::sound::{Bed, Command, Engine, Output};

const REST_AFTER: Duration = Duration::from_secs(30);
const LOW_LATENCY_FRAMES: u32 = 256;
const WAITING_COMMANDS: usize = 512;
const THREAD_NAME: &str = "dot-sound";

#[derive(Debug)]
pub(crate) struct Speaker {
    seed: u64,
    gain: f32,
    owner: Option<Owner>,
    failed: bool,
}

#[derive(Debug)]
struct Owner {
    commands: Sender<Command>,
    thread: JoinHandle<()>,
}

struct Opened {
    stream: cpal::Stream,
    commands: SyncSender<Command>,
    idle: Arc<AtomicBool>,
    playing: bool,
}

impl Speaker {
    pub(crate) const fn new(seed: u64) -> Self {
        Self {
            seed,
            gain: 0.0,
            owner: None,
            failed: false,
        }
    }

    fn owner(&mut self) -> Option<&Owner> {
        if self.owner.is_none() && !self.failed {
            let (commands, receiver) = mpsc::channel();
            let (gain, seed) = (self.gain, self.seed);
            let spawned = thread::Builder::new()
                .name(THREAD_NAME.to_owned())
                .spawn(move || own(&receiver, gain, seed));
            match spawned {
                Ok(thread) => self.owner = Some(Owner { commands, thread }),
                Err(error) => {
                    tracing::warn!(%error, "the sound thread cannot start");
                    self.failed = true;
                }
            }
        }
        self.owner.as_ref()
    }
}

impl Output for Speaker {
    fn send(&mut self, command: Command) {
        if let Command::Gain(gain) = command {
            self.gain = gain;
        }
        if self.owner.is_none() && !wakes(&command) {
            return;
        }
        let Some(owner) = self.owner() else {
            return;
        };
        if owner.commands.send(command).is_err() {
            tracing::warn!("the sound thread has stopped");
            self.owner = None;
            self.failed = true;
        }
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        let Some(Owner { commands, thread }) = self.owner.take() else {
            return;
        };
        drop(commands);
        if thread.join().is_err() {
            tracing::warn!("the sound thread panicked");
        }
    }
}

fn wakes(command: &Command) -> bool {
    match command {
        Command::Play { .. } | Command::Bed(Bed::Start { .. }) => true,
        Command::Gain(gain) => *gain > 0.0,
        Command::Cut(_) | Command::Bed(_) => false,
    }
}

fn own(receiver: &Receiver<Command>, mut gain: f32, seed: u64) {
    let mut opened: Option<Opened> = None;
    let mut unavailable = false;
    loop {
        let playing = opened.as_ref().is_some_and(|opened| opened.playing);
        let next = if playing {
            receiver.recv_timeout(REST_AFTER)
        } else {
            receiver.recv().map_err(|_| RecvTimeoutError::Disconnected)
        };
        match next {
            Ok(command) => {
                if let Command::Gain(new) = command {
                    gain = new;
                }
                if opened.is_none() && !unavailable && wakes(&command) {
                    opened = open(gain, seed);
                    unavailable = opened.is_none();
                }
                if let Some(opened) = opened.as_mut() {
                    opened.forward(command);
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if let Some(opened) = opened.as_mut() {
                    opened.rest();
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

impl Opened {
    fn forward(&mut self, command: Command) {
        if wakes(&command) && !self.playing {
            self.playing = match self.stream.play() {
                Ok(()) => true,
                Err(error) => {
                    tracing::warn!(%error, "the sound cannot play");
                    false
                }
            };
        }
        match self.commands.try_send(command) {
            Ok(()) | Err(TrySendError::Full(_)) => {}
            Err(TrySendError::Disconnected(_)) => self.playing = false,
        }
    }

    fn rest(&mut self) {
        if !self.playing || !self.idle.load(Ordering::Relaxed) {
            return;
        }
        match self.stream.pause() {
            Ok(()) => self.playing = false,
            Err(error) => tracing::warn!(%error, "the sound cannot pause"),
        }
    }
}

fn open(gain: f32, seed: u64) -> Option<Opened> {
    let device = cpal::default_host().default_output_device()?;
    let supported = match device.default_output_config() {
        Ok(supported) => supported,
        Err(error) => {
            tracing::warn!(%error, "no sound output");
            return None;
        }
    };
    let mut config = supported.config();
    if let SupportedBufferSize::Range { min, max } = *supported.buffer_size() {
        config.buffer_size = BufferSize::Fixed(LOW_LATENCY_FRAMES.clamp(min, max.max(min)));
    }
    let channels = usize::from(config.channels);
    let mut engine = Engine::new(f64::from(config.sample_rate), seed);
    engine.command(Command::Gain(gain), Instant::now());
    let (commands, receiver) = mpsc::sync_channel(WAITING_COMMANDS);
    let idle = Arc::new(AtomicBool::new(true));
    let heard_idle = Arc::clone(&idle);
    let built = device.build_output_stream::<f32, _, _>(
        config,
        move |data, _| {
            let now = Instant::now();
            while let Ok(command) = receiver.try_recv() {
                engine.command(command, now);
            }
            engine.render(data, channels);
            heard_idle.store(engine.is_idle(), Ordering::Relaxed);
        },
        |error: cpal::Error| {
            if !is_routine(error.kind()) {
                tracing::warn!(%error, "the sound output failed");
            }
        },
        None,
    );
    match built {
        Ok(stream) => Some(Opened {
            stream,
            commands,
            idle,
            playing: false,
        }),
        Err(error) => {
            tracing::warn!(%error, "the sound output cannot open");
            None
        }
    }
}

fn is_routine(kind: ErrorKind) -> bool {
    matches!(kind, ErrorKind::Xrun | ErrorKind::DeviceChanged)
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/sound/speaker/stream.rs"]
mod tests;
