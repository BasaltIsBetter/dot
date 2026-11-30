const FIRST_OF_AN_EXEC: &str = r#"first() {
  while read -r key value; do
    if [ "$key" = PPid: ]; then
      [ "$value" = 0 ]
      return
    fi
  done 2>/dev/null < "$1/status"
  return 1
}"#;

const KEEPER: &str = r#"proc=$1 every=$2 rounds=$3
quiet=0
while [ "$quiet" -lt "$rounds" ]; do
  sleep "$every"
  quiet=$((quiet + 1))
  for process in "$proc"/[0-9]*; do
    if [ "$process" != "$proc/1" ] && first "$process"; then
      quiet=0
    fi
  done
done"#;

const END_CALL: &str = r#"command -v tr >/dev/null && command -v grep >/dev/null || exit 1
mark=$1
carries() {
  tr '\0' '\n' 2>/dev/null < "$1/environ" | grep -qx "DOT_CALL=$mark"
}
if [ "$2" = abandoned ]; then
  alive=1
  for process in /proc/[0-9]*; do
    if [ "$process" != /proc/1 ] && first "$process" && carries "$process"; then
      alive=0
    fi
  done
  [ "$alive" = 0 ] || exit 3
fi
signal() {
  found=1
  for process in /proc/[0-9]*; do
    if carries "$process"; then
      found=0
      kill -s "$1" "${process#/proc/}" 2>/dev/null
    fi
  done
  return "$found"
}
if signal TERM; then
  sleep 1
  signal KILL
fi
exit 0"#;

/// How a call came to its end, which decides how much of it is ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ending {
    /// Its first process ended by itself: what it left running in the background is ended.
    Finished,
    /// It was stopped, or took too long: its first process is ended too, and the script fails
    /// when it cannot be found by its mark, for the whole container to stop instead.
    Abandoned,
}

impl Ending {
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Self::Finished => "finished",
            Self::Abandoned => "abandoned",
        }
    }
}

/// The main process of a container: it keeps the container alive while anyone works in it, and
/// ends it once `$3` looks, `$2` seconds apart, have found nobody, which stops everything left
/// inside, whatever its environment or its group.
///
/// Whoever works in a container came through `exec`: the first process of an `exec` has its
/// parent outside the container, so the number of its parent reads 0 inside, and a process cannot
/// give itself that parent. The processes are read in `$1`, `/proc` in a container.
pub(crate) fn keeper() -> String {
    format!("{FIRST_OF_AN_EXEC}\n{KEEPER}")
}

/// Ends what a call started: every process of the container that carries its mark `$1`, asked to
/// end, then killed. A process that clears its environment loses the mark: the container ends it
/// once nobody works there any more (see [`keeper`]). When the call is `$2` = `abandoned`, the
/// script exits with 3 if no first process of an `exec` carries the mark any more: the call's own
/// first process may have cleared it.
pub(crate) fn end_call() -> String {
    format!("{FIRST_OF_AN_EXEC}\n{END_CALL}")
}

#[cfg(test)]
#[path = "../../../../../tests/dot-container/fleet/arguments/script.rs"]
mod tests;
