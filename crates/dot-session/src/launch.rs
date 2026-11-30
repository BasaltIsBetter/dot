use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

const OPTION_PREFIX: &[u8] = b"-";

/// Returns the folder a session opens in: the first launch argument that is not an option, or
/// else the current folder.
///
/// A relative argument is taken from the current folder. The root of the disk, where macOS starts
/// an app opened from the Finder or the Dock, is no project and yields `None`, as do the user's
/// `home` folder, where a new terminal starts, too wide to be one project (a "yes, always" on its
/// files would cover the shell's settings and what macOS starts at login), and a missing current
/// folder; `.` and `..` are resolved by name for these. Nothing is read from the disk: the folder
/// may not exist.
///
/// # Examples
///
/// ```
/// use std::ffi::OsString;
/// use std::path::{Component, Path, PathBuf};
///
/// let home = Path::new("/Users/me");
/// let arguments = [OsString::from("-psn_0_42"), OsString::from("Dot")];
/// let folder = dot_session::launch_folder(arguments, Some(home.to_path_buf()), Some(home));
///
/// assert_eq!(folder, Some(PathBuf::from("/Users/me/Dot")));
/// assert_eq!(dot_session::launch_folder([], Some(home.to_path_buf()), Some(home)), None);
/// ```
#[must_use]
pub fn launch_folder(
    arguments: impl IntoIterator<Item = OsString>,
    current_folder: Option<PathBuf>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    let argument = arguments
        .into_iter()
        .find(|argument| !argument.as_encoded_bytes().starts_with(OPTION_PREFIX))
        .map(PathBuf::from);

    let folder = match argument {
        Some(path) if path.is_absolute() => path,
        Some(path) => current_folder?.join(path),
        None => current_folder?,
    };
    let place = lexically(&folder);
    let is_root = place.parent().is_none();
    let is_home = home.is_some_and(|home| lexically(home) == place);
    (!is_root && !is_home).then_some(folder)
}

fn lexically(path: &Path) -> PathBuf {
    let mut place = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                place.pop();
            }
            other => place.push(other),
        }
    }
    place
}

#[cfg(test)]
#[path = "../../../tests/dot-session/launch.rs"]
mod tests;
