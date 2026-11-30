//! Dot's stand-in for the shell of Claude Code's commands: reads what Claude Code hands it and
//! either lets the real shell take its place or shortens what the command prints.

use std::env;
use std::ffi::OsString;
use std::io;
use std::os::unix::process::{CommandExt, parent_id};
use std::path::Path;
use std::process::{self, Command, ExitCode, Stdio};
use std::time::SystemTime;

use dot_api::{COMPACTION_VARIABLE, OutputCompaction, WHOLE_OUTPUTS_FOLDER};
use dot_compact::ShapeCompactor;
use dot_process::{Errors, LIVE_OUTPUT_VARIABLE, LiveOutput, Watched, own_group, relay};
use dot_shell::{
    COULD_NOT_RUN, LOOK_AT_THE_PARENT, PACE, Plan, Shortening, WholeOutputs, exit_code,
    failure_code, in_own_cache_folder, in_own_temporary_folder, is_the_parent, leads,
    leave_passing_on, leaves_the_command_running, plan, reap, share_a_file, watch_the_parent,
};

const SHELL_VARIABLE: &str = "SHELL";
const TEMPORARY_FOLDER_VARIABLE: &str = "TMPDIR";
const CACHE_FOLDER_VARIABLE: &str = "XDG_CACHE_HOME";
const HOME_FOLDER_VARIABLE: &str = "HOME";
const COMMAND_FLAG: &str = "-c";
const SHORTEST_TEMPORARY_FOLDER: &str = "/tmp";

fn main() -> ExitCode {
    let arguments = env::args_os().skip(1).collect();
    match plan(arguments, env::var_os(SHELL_VARIABLE)) {
        Plan::Hand {
            shell,
            arguments,
            command,
        } => hand(&shell, arguments, command.is_some()),
        Plan::Shorten {
            shell,
            script,
            command,
        } => shorten(&shell, &script, command),
    }
}

fn hand(shell: &Path, arguments: Vec<OsString>, of_claude: bool) -> ExitCode {
    if of_claude
        && let Some(address) = env::var_os(LIVE_OUTPUT_VARIABLE)
        && let Err(error) = LiveOutput::hand_over_group(Path::new(&address))
    {
        eprintln!("dot-shell: {error}");
    }
    let error = Command::new(shell).args(arguments).exec();
    eprintln!("dot-shell: {}: {error}", shell.display());
    ExitCode::from(COULD_NOT_RUN)
}

fn shorten(shell: &Path, script: &str, command: String) -> ExitCode {
    end_with_claude_code();
    let mut real = Command::new(shell);
    real.arg(COMMAND_FLAG).arg(script);
    let errors = if share_a_file(&io::stdout(), &io::stderr()) {
        Errors::Joined
    } else {
        Errors::Apart
    };

    let mut whole_outputs = WholeOutputs::new(
        Path::new(SHORTEST_TEMPORARY_FOLDER).join(WHOLE_OUTPUTS_FOLDER),
        SystemTime::now(),
        process::id(),
    );
    let fallbacks = [
        in_own_temporary_folder(env::var_os(TEMPORARY_FOLDER_VARIABLE)),
        in_own_cache_folder(
            env::var_os(CACHE_FOLDER_VARIABLE),
            env::var_os(HOME_FOLDER_VARIABLE),
        ),
    ];
    for fallback in fallbacks.into_iter().flatten() {
        whole_outputs = whole_outputs.or_else_in(fallback);
    }
    let live = env::var_os(LIVE_OUTPUT_VARIABLE)
        .and_then(|address| LiveOutput::connect(Path::new(&address), &command).ok());
    let compactor = ShapeCompactor::new(compaction_asked());
    let mut watched = Watched::new(Shortening::of(command, compactor, whole_outputs), live);
    let ended = match relay(real, errors, PACE, &mut watched, &mut io::stdout().lock()) {
        Ok(ended) => ended,
        Err(error) => {
            eprintln!("dot-shell: {}: {error}", shell.display());
            if leaves_the_command_running(&error) {
                end_our_group();
            }
            return ExitCode::from(failure_code(&error));
        }
    };
    if let Some(output) = ended.left_open
        && let Err(error) = leave_passing_on(output, Stdio::inherit())
    {
        eprintln!("dot-shell: {error}");
    }
    ExitCode::from(exit_code(ended.status))
}

fn compaction_asked() -> OutputCompaction {
    env::var(COMPACTION_VARIABLE)
        .ok()
        .and_then(|value| OutputCompaction::from_variable(&value))
        .unwrap_or(OutputCompaction::FULL)
}

fn end_with_claude_code() {
    let parent = parent_id();
    watch_the_parent(
        move || is_the_parent(parent),
        LOOK_AT_THE_PARENT,
        end_our_group,
    );
}

fn end_our_group() {
    let group = own_group();
    if !leads(group, process::id()) {
        return;
    }
    if let Err(error) = reap(group) {
        eprintln!("dot-shell: {error}");
    }
}
