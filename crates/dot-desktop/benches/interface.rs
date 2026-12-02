//! Benches of the interface's hot paths: `cargo bench -p dot-desktop --features bench`.

use std::hint::black_box;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use dot_desktop::bench::{
    CommandBench, ConversationBench, RecorderBench, ReplayBench, ReplyBench, SkillsBench,
    StripBench, TextBench, TintBench, ToolBench, cut_draft,
};

const KEPT_CHANGES: usize = 32 * 1_024 * 1_024;
const HISTORY: usize = 100_000;
const HISTORY_WITH_TOOLS: usize = 10_000;
const TOOLS_PER_REPLY: usize = 5;
const TOOLS_ALREADY_RUN: usize = 20;
const COMMANDS_PER_REPLY: usize = 5;
const AGENTS: usize = 3;
const LONG_REPLY: usize = 100 * 1_024;
const PIECE: &str = "a few more words ";
const STYLED_PIECE: &str = "a **few** `more` words ";
const STYLED_HISTORY: usize = 1_000;
const DRAFT: usize = 1_000_000;
const DRAFT_COLUMNS: usize = 94;
const KEPT_EXCHANGES: usize = 100;
const SKILLED_HISTORY: usize = 1_000;
const SKILLS_LOADED: usize = 4;

fn frame_of_a_long_history(criterion: &mut Criterion) {
    let mut conversation = ConversationBench::with_history(HISTORY);
    criterion.bench_function("frame/history_100k", |bench| {
        bench.iter(|| black_box(conversation.frame()));
    });
}

fn frame_with_skills_loaded(criterion: &mut Criterion) {
    let mut conversation = ConversationBench::with_skills_loaded(SKILLED_HISTORY, SKILLS_LOADED);
    criterion.bench_function("frame/skills_loaded", |bench| {
        bench.iter(|| black_box(conversation.frame()));
    });
}

fn frame_of_a_styled_history(criterion: &mut Criterion) {
    let mut conversation = ConversationBench::with_markdown(STYLED_HISTORY);
    criterion.bench_function("frame/markdown_1k", |bench| {
        bench.iter(|| black_box(conversation.frame()));
    });
}

fn frames_with_tools(criterion: &mut Criterion) {
    let mut conversation = ConversationBench::with_tools(HISTORY_WITH_TOOLS, TOOLS_PER_REPLY);
    criterion.bench_function("frame/tools_10k", |bench| {
        bench.iter(|| black_box(conversation.frame()));
    });
    let mut arriving = ConversationBench::with_tool_arriving(TOOLS_ALREADY_RUN);
    criterion.bench_function("frame/tool_arriving", |bench| {
        bench.iter(|| black_box(arriving.frame()));
    });
}

fn tool_of_a_reply(criterion: &mut Criterion) {
    criterion.bench_function("reply/tool_after_20", |bench| {
        bench.iter_batched_ref(
            || ToolBench::after(TOOLS_ALREADY_RUN),
            ToolBench::run_tool,
            BatchSize::SmallInput,
        );
    });
}

fn frames_with_commands(criterion: &mut Criterion) {
    let mut conversation = ConversationBench::with_commands(HISTORY_WITH_TOOLS, COMMANDS_PER_REPLY);
    criterion.bench_function("frame/commands_10k", |bench| {
        bench.iter(|| black_box(conversation.frame()));
    });
    let mut running = ConversationBench::with_command_running(TOOLS_ALREADY_RUN);
    criterion.bench_function("frame/command_running", |bench| {
        bench.iter(|| black_box(running.frame()));
    });
}

fn frames_with_agents(criterion: &mut Criterion) {
    let mut working = ConversationBench::with_agents_working(AGENTS);
    criterion.bench_function("frame/agents_working", |bench| {
        bench.iter(|| black_box(working.frame()));
    });
    let mut out_of_sight = ConversationBench::with_agents_out_of_sight(AGENTS);
    criterion.bench_function("frame/agents_out_of_sight", |bench| {
        bench.iter(|| black_box(out_of_sight.frame()));
    });
}

fn frames_with_a_selection(criterion: &mut Criterion) {
    let mut set = ConversationBench::with_selection();
    criterion.bench_function("frame/selection_set", |bench| {
        bench.iter(|| black_box(set.frame()));
    });
    let mut dragged = ConversationBench::while_selecting();
    criterion.bench_function("frame/selection_dragged", |bench| {
        bench.iter(|| black_box(dragged.frame()));
    });
}

fn command_of_a_reply(criterion: &mut Criterion) {
    criterion.bench_function("reply/command_after_20", |bench| {
        bench.iter_batched_ref(
            || CommandBench::after(TOOLS_ALREADY_RUN),
            CommandBench::run_command,
            BatchSize::SmallInput,
        );
    });
}

fn piece_of_a_long_reply(criterion: &mut Criterion) {
    let mut reply = ReplyBench::of_length(LONG_REPLY);
    criterion.bench_function("reply/piece_in_100k", |bench| {
        bench.iter(|| reply.hear(black_box(PIECE)));
    });
    let mut styled = ReplyBench::of_length(LONG_REPLY);
    criterion.bench_function("reply/styled_piece_in_100k", |bench| {
        bench.iter(|| styled.hear(black_box(STYLED_PIECE)));
    });
    let mut paced = ReplyBench::paced_of_length(LONG_REPLY);
    criterion.bench_function("reply/paced_piece_in_100k", |bench| {
        bench.iter(|| paced.hear_a_frame_later(black_box(PIECE)));
    });
}

fn strip_of_the_status_bar(criterion: &mut Criterion) {
    let mut strip = StripBench::new();
    criterion.bench_function("status_bar/strip", |bench| {
        bench.iter(|| black_box(strip.strip()));
    });
}

fn page_of_the_skills(criterion: &mut Criterion) {
    let mut page = SkillsBench::new();
    criterion.bench_function("skills/page_frame", |bench| {
        bench.iter(|| black_box(page.frame()));
    });
    criterion.bench_function("skills/catalog_read", |bench| {
        bench.iter(|| black_box(page.read()));
    });
}

fn colours_of_meaning(criterion: &mut Criterion) {
    let frame = TintBench::with_tools(HISTORY_WITH_TOOLS, TOOLS_PER_REPLY);
    criterion.bench_function("tint/frame_of_tools", |bench| {
        bench.iter(|| black_box(frame.tint()));
    });
    criterion.bench_function("tint/copy_only", |bench| {
        bench.iter(|| black_box(frame.copy()));
    });
}

fn draft_of_a_million_characters(criterion: &mut Criterion) {
    let tabbed = "word\tword ".repeat(DRAFT / 10);
    criterion.bench_function("draft/cut_1m", |bench| {
        bench.iter(|| black_box(cut_draft(black_box(&tabbed), DRAFT_COLUMNS)));
    });
    let plain = "word word ".repeat(DRAFT / 10);
    criterion.bench_function("draft/cut_1m_without_tabs", |bench| {
        bench.iter(|| black_box(cut_draft(black_box(&plain), DRAFT_COLUMNS)));
    });
}

fn keeping_a_session(criterion: &mut Criterion) {
    let mut recorder = RecorderBench::new();
    criterion.bench_function("keeping/piece_recorded", |bench| {
        bench.iter(|| recorder.piece());
    });
    let mut tools = RecorderBench::new();
    criterion.bench_function("keeping/tool_recorded", |bench| {
        bench.iter(|| tools.tool());
    });
    let replay = ReplayBench::of(KEPT_EXCHANGES);
    criterion.bench_function("keeping/replay_100", |bench| {
        bench.iter(|| black_box(replay.replay()));
    });
    criterion.bench_function("keeping/replay_100_copy_only", |bench| {
        bench.iter(|| black_box(replay.copy()));
    });
    let changes = ReplayBench::rich_in_changes(KEPT_CHANGES);
    criterion.bench_function("keeping/replay_32_mib_of_changes", |bench| {
        bench.iter(|| black_box(changes.replay()));
    });
}

fn text_kept_shaped(criterion: &mut Criterion) {
    let mut still = TextBench::still();
    criterion.bench_function("text/still", |bench| {
        bench.iter(|| black_box(still.frame()));
    });
    let mut fading = TextBench::fading();
    criterion.bench_function("text/fade", |bench| {
        bench.iter(|| black_box(fading.frame()));
    });
    let mut streaming = TextBench::streaming();
    criterion.bench_function("text/stream", |bench| {
        bench.iter(|| black_box(streaming.frame()));
    });
    let mut changing = TextBench::changing();
    criterion.bench_function("text/new_screen", |bench| {
        bench.iter(|| black_box(changing.frame()));
    });
    criterion.bench_function("text/areas", |bench| {
        bench.iter(|| black_box(still.areas()));
    });
}

criterion_group!(
    interface,
    frame_of_a_long_history,
    frame_with_skills_loaded,
    frame_of_a_styled_history,
    frames_with_tools,
    frames_with_commands,
    frames_with_agents,
    frames_with_a_selection,
    piece_of_a_long_reply,
    tool_of_a_reply,
    command_of_a_reply,
    keeping_a_session,
    strip_of_the_status_bar,
    page_of_the_skills,
    colours_of_meaning,
    draft_of_a_million_characters,
    text_kept_shaped
);
criterion_main!(interface);
