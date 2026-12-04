#[cfg(target_os = "macos")]
mod stream;

#[cfg(target_os = "macos")]
pub(crate) use self::stream::Speaker;

#[cfg(not(target_os = "macos"))]
#[derive(Debug)]
pub(crate) struct Speaker;

#[cfg(not(target_os = "macos"))]
impl Speaker {
    pub(crate) const fn new(_seed: u64) -> Self {
        Self
    }
}

#[cfg(not(target_os = "macos"))]
impl crate::sound::Output for Speaker {
    fn send(&mut self, _command: crate::sound::Command) {}
}
