use dot_api::{AgentEvent, ReplyEvent, ToolKind, ToolUse};

use super::*;
use crate::canvas::Scene;
use crate::conversation::flow::tests::{
    IdTranslator, after, flow_texts, layout, scene_at, sent, stage, text_of,
};

const SAME_PIXEL: f32 = 0.01;

pub(crate) fn start(
    conversation: &mut Conversation,
    id: &str,
    kind: ToolKind,
    subject: &str,
    now: Instant,
) {
    conversation.hear(
        ReplyEvent::ToolStarted {
            id: id.to_owned(),
            tool: ToolUse {
                kind,
                subject: subject.to_owned(),
            },
        },
        now,
        &IdTranslator,
    );
}

pub(crate) fn print(conversation: &mut Conversation, id: &str, lines: &[&str], now: Instant) {
    conversation.hear(
        ReplyEvent::ToolOutput {
            id: id.to_owned(),
            lines: lines.iter().map(|line| (*line).to_owned()).collect(),
        },
        now,
        &IdTranslator,
    );
}

pub(crate) fn with_agents(now: Instant) -> Conversation {
    let mut conversation = sent("explore it", now);
    start(
        &mut conversation,
        "toolu_1",
        ToolKind::Delegate,
        "find the grid",
        now,
    );
    start(
        &mut conversation,
        "toolu_2",
        ToolKind::Delegate,
        "run the tests",
        now,
    );
    conversation.hear(
        ReplyEvent::Agent {
            id: "toolu_1".to_owned(),
            event: AgentEvent::Started {
                kind: "Explore".to_owned(),
            },
        },
        now,
        &IdTranslator,
    );
    conversation
}

fn small_texts(scene: &Scene) -> Vec<String> {
    scene.panes[1]
        .lines
        .iter()
        .map(text_of)
        .filter(|text| text.starts_with(OUTPUT_INDENT))
        .collect()
}

fn top_of(scene: &Scene, text: &str) -> f32 {
    scene.panes[0]
        .lines
        .iter()
        .find(|placed| text_of(placed) == text)
        .unwrap()
        .top
}

#[test]
fn opens_a_curtain_under_the_answer_while_a_command_runs() {
    let now = Instant::now();
    let mut conversation = sent("test it", now);
    conversation.hear(
        ReplyEvent::Text("Running the tests.".into()),
        now,
        &IdTranslator,
    );
    start(
        &mut conversation,
        "toolu_1",
        ToolKind::Run,
        "cargo test -p dot-desktop",
        now,
    );

    let before = flow_texts(&scene_at(&mut conversation, after(now, 50)));
    print(
        &mut conversation,
        "toolu_1",
        &["a", "b", "c"],
        after(now, 100),
    );
    let scene = scene_at(&mut conversation, after(now, 300));

    assert!(
        before.contains(&"⌘ cargo test -p dot-desktop".to_owned()),
        "{before:?}"
    );
    let header = top_of(&scene, "⌘ cargo test -p dot-desktop");
    let answer = top_of(&scene, "Running the tests.");
    let draft = top_of(&scene, "›");
    assert!(
        answer < header && header < draft,
        "{answer} {header} {draft}"
    );
    assert_eq!(small_texts(&scene), ["  a", "  b", "  c"]);
}

#[test]
fn leaves_an_empty_row_between_the_answer_and_a_running_command() {
    let now = Instant::now();
    let mut conversation = sent("test it", now);
    conversation.hear(ReplyEvent::Text("Running.".into()), now, &IdTranslator);
    start(
        &mut conversation,
        "toolu_1",
        ToolKind::Run,
        "cargo test",
        now,
    );

    let scene = scene_at(&mut conversation, after(now, 50));

    let row = stage().row;
    let answer = top_of(&scene, "Running.");
    let header = top_of(&scene, "⌘ cargo test");
    assert!(
        (header - answer - 2.0 * row).abs() < row / 2.0,
        "{answer} {header}"
    );
}

#[test]
fn keeps_a_single_empty_row_above_commands_running_together() {
    let now = Instant::now();
    let mut conversation = sent("test it", now);
    start(&mut conversation, "toolu_1", ToolKind::Run, "ls", now);
    start(&mut conversation, "toolu_2", ToolKind::Run, "pwd", now);

    let rows = conversation.running_rows(now);

    let shapes: Vec<&str> = rows
        .iter()
        .map(|row| match row {
            RunningRow::Gap => "gap",
            RunningRow::Command(label) => label,
            _ => "other",
        })
        .collect();
    assert_eq!(shapes, ["gap", "ls", "pwd"]);
}

#[test]
fn shows_the_output_small_and_quiet_one_row_each_under_the_header() {
    let now = Instant::now();
    let mut conversation = sent("test it", now);
    start(&mut conversation, "toolu_1", ToolKind::Run, "ls", now);
    print(&mut conversation, "toolu_1", &["one", "two"], now);

    let scene = scene_at(&mut conversation, after(now, 300));

    let header = scene.panes[0]
        .lines
        .iter()
        .find(|placed| text_of(placed) == "⌘ ls")
        .unwrap();
    let small: Vec<&Placed> = scene.panes[1].lines.iter().collect();
    assert_eq!(scene.panes[1].size, TextSize::Small);
    let stage = stage();
    assert_eq!(header.line.spans[0].ink, Ink::Live);
    assert!(
        small
            .iter()
            .all(|placed| placed.line.spans[0].ink == Ink::Secondary)
    );
    let below_header = small[0].top - header.top;
    assert!(
        (below_header - stage.row).abs() < stage.row / 2.0,
        "{below_header}"
    );
    assert!((small[1].top - small[0].top - stage.row).abs() <= 1.0);
}

#[test]
fn shows_what_a_command_prints_as_it_is_seen_and_cut_to_the_column() {
    let now = Instant::now();
    let mut conversation = sent("test it", now);
    start(&mut conversation, "toolu_1", ToolKind::Run, "cat", now);
    let long = "x".repeat(400);
    print(&mut conversation, "toolu_1", &["a\u{202e}b", &long], now);

    let texts = small_texts(&scene_at(&mut conversation, after(now, 300)));

    assert_eq!(texts[0], "  a\u{fffd}b");
    assert!(texts[1].ends_with('…'));
    assert!(texts[1].chars().count() < 400);
}

#[test]
fn heads_the_agents_at_work_then_gives_each_a_lane() {
    let now = Instant::now();
    let mut conversation = with_agents(now);

    let rows: Vec<String> = conversation
        .running_rows(now)
        .into_iter()
        .map(|row| match row {
            RunningRow::Gap => "gap".to_owned(),
            RunningRow::Agents(count) => format!("agents {count}"),
            RunningRow::Lane(id, _) => format!("lane {id}"),
            RunningRow::Command(label) => format!("command {label}"),
            RunningRow::Output(text) => format!("output {text}"),
        })
        .collect();
    let texts = flow_texts(&scene_at(&mut conversation, after(now, 100)));

    assert_eq!(rows, ["gap", "agents 2", "lane toolu_1", "lane toolu_2"]);
    assert!(texts.contains(&"⧉ agents-at-work".to_owned()), "{texts:?}");
    assert_eq!(conversation.lane_at(2, now), Some("toolu_1"));
    assert_eq!(conversation.lane_at(3, now), Some("toolu_2"));
    assert_eq!(conversation.lane_at(1, now), None);
    assert_eq!(conversation.lane_at(0, now), None);
    assert_eq!(conversation.lane_at(9, now), None);
}

#[test]
fn the_band_rests_on_the_running_command_and_the_prompt_goes_under_it() {
    let now = Instant::now();
    let mut conversation = sent("test it", now);
    conversation.hear(ReplyEvent::Text("Running.".into()), now, &IdTranslator);
    let quiet = conversation.below(now);
    start(
        &mut conversation,
        "toolu_1",
        ToolKind::Run,
        "cargo test",
        now,
    );
    print(&mut conversation, "toolu_1", &["a", "b"], now);

    let busy = conversation.below(after(now, 300));
    let plan = conversation.plan(&stage(), after(now, 300));

    assert_eq!(busy.running, Some(conversation.transcript.end_row()));
    assert_eq!(busy.draft, quiet.draft + 5);
    assert_eq!(plan.writing, busy.running.map(|first| first + 1));

    let settled = after(now, 2_000);
    let scene = scene_at(&mut conversation, settled);
    let stage = stage();
    let band = stage.reading_band(conversation.reader.band(settled));
    let header = top_of(&scene, "⌘ cargo test");
    let band_middle = band.top + band.height / 2.0;
    assert!(
        band_middle > header && band_middle < header + stage.row,
        "band at {band_middle}, command from {header}"
    );
}

#[test]
fn the_curtain_closes_once_the_command_ends() {
    let now = Instant::now();
    let mut conversation = sent("test it", now);
    start(&mut conversation, "toolu_1", ToolKind::Run, "ls", now);
    print(&mut conversation, "toolu_1", &["a"], now);

    conversation.hear(
        ReplyEvent::ToolEnded {
            id: "toolu_1".to_owned(),
            end: dot_api::ToolEnd::Done(dot_api::Detail::Exit(0)),
        },
        after(now, 800),
        &IdTranslator,
    );

    assert_eq!(conversation.running_rows(after(now, 800)).len(), 0);
    assert_eq!(conversation.below(after(now, 800)).running, None);
    let scene = scene_at(&mut conversation, after(now, 900));
    assert!(
        scene
            .panes
            .iter()
            .flat_map(|pane| &pane.lines)
            .all(|placed| text_of(placed) != "  a")
    );
}

#[test]
fn opens_the_curtain_one_row_every_tenth_of_a_second_under_a_command() {
    let now = Instant::now();
    let mut conversation = sent("test it", now);
    conversation.hear(ReplyEvent::Text("Running.".into()), now, &IdTranslator);
    start(
        &mut conversation,
        "toolu_1",
        ToolKind::Run,
        "cargo test",
        now,
    );
    let rows_at = |conversation: &Conversation, milliseconds| {
        conversation.running_rows(after(now, milliseconds)).len()
    };

    let silent = [0, 99, 100, 199, 200, 299, 300, 5_000].map(|at| rows_at(&conversation, at));
    print(
        &mut conversation,
        "toolu_1",
        &["a", "b", "c", "d", "e"],
        now,
    );
    let printing = [0, 150, 250, 300, 5_000].map(|at| rows_at(&conversation, at));

    assert_eq!(silent, [2, 2, 3, 3, 4, 4, 5, 5]);
    assert_eq!(printing, [2, 3, 4, 5, 5]);
}

#[test]
fn shows_the_last_lines_from_the_top_of_the_rows_already_open() {
    let now = Instant::now();
    let mut conversation = sent("test it", now);
    start(&mut conversation, "toolu_1", ToolKind::Run, "ls", now);
    print(&mut conversation, "toolu_1", &["a", "b", "c", "d"], now);

    let opening = conversation.running_rows(after(now, 200));
    let open = conversation.running_rows(after(now, 300));

    let outputs = |rows: &[RunningRow<'_>]| -> Vec<String> {
        rows.iter()
            .filter_map(|row| match row {
                RunningRow::Output(text) => Some((*text).to_owned()),
                _ => None,
            })
            .collect()
    };
    assert_eq!(outputs(&opening), ["b", "c"]);
    assert_eq!(outputs(&open), ["b", "c", "d"]);
}

#[test]
fn wakes_when_the_curtain_opens_its_next_row() {
    let now = Instant::now();
    let mut conversation = sent("test it", now);
    let idle = conversation.curtain_opens_a_row_at(now);
    start(&mut conversation, "toolu_1", ToolKind::Run, "ls", now);

    let wakes = [0, 99, 100, 150, 250, 300, 5_000]
        .map(|at| conversation.curtain_opens_a_row_at(after(now, at)));
    let next_change = conversation.next_change(after(now, 150)).unwrap();

    assert_eq!(idle, None);
    assert_eq!(
        wakes,
        [
            Some(after(now, 100)),
            Some(after(now, 100)),
            Some(after(now, 200)),
            Some(after(now, 200)),
            Some(after(now, 300)),
            None,
            None
        ]
    );
    assert!(next_change <= after(now, 200), "{next_change:?}");
}

#[test]
fn opens_no_curtain_row_for_agents() {
    let now = Instant::now();
    let conversation = with_agents(now);

    assert_eq!(conversation.curtain_opens_a_row_at(now), None);
}

#[test]
fn sets_the_agents_one_row_under_the_answer_and_one_tab_to_the_right() {
    let now = Instant::now();
    let mut conversation = with_agents(now);
    conversation.hear(ReplyEvent::Text("Exploring.".into()), now, &IdTranslator);

    let scene = scene_at(&mut conversation, after(now, 100));

    let answer = top_of(&scene, "Exploring.");
    let header = scene.panes[0]
        .lines
        .iter()
        .find(|placed| text_of(placed) == "⧉ agents-at-work")
        .unwrap();
    let lanes: Vec<&Placed> = scene.panes[0]
        .lines
        .iter()
        .filter(|placed| text_of(placed).contains('↗'))
        .collect();
    let stage = stage();
    assert!(
        (header.top - answer - 2.0 * stage.row).abs() < stage.row / 2.0,
        "{answer} {}",
        header.top
    );
    assert_eq!(header.line.indent, TEXT_INDENT + 4);
    assert_eq!(lanes.len(), 2);
    let after_the_figure = TEXT_INDENT + 4 + 3;
    assert!(
        lanes
            .iter()
            .all(|lane| lane.line.indent == after_the_figure)
    );
}

fn flow_line<'a>(scene: &'a Scene, starting: &str) -> &'a Placed {
    scene.panes[0]
        .lines
        .iter()
        .find(|placed| text_of(placed).starts_with(starting))
        .unwrap()
}

fn left_of(pane: &Pane, placed: &Placed) -> f32 {
    pane.left + f32::from(placed.line.indent) * layout().advance_of(pane.size)
}

fn right_of(pane: &Pane, placed: &Placed) -> f32 {
    let advance = layout().advance_of(pane.size);
    left_of(pane, placed) + f32::from(columns_of(&text_of(placed))) * advance
}

fn ends_at_the_column(right: f32) -> bool {
    let [_, column_right] = stage().column;
    let advance = layout().advance_of(TextSize::Small);
    right <= column_right + SAME_PIXEL && right > column_right - advance
}

#[test]
fn sets_a_running_command_flush_with_the_answer_and_the_commands_that_ended() {
    let now = Instant::now();
    let mut conversation = sent("test it", now);
    conversation.hear(ReplyEvent::Text("Listing.".into()), now, &IdTranslator);
    start(&mut conversation, "toolu_1", ToolKind::Run, "ls", now);
    conversation.hear(
        ReplyEvent::ToolEnded {
            id: "toolu_1".to_owned(),
            end: dot_api::ToolEnd::Done(dot_api::Detail::Exit(0)),
        },
        after(now, 100),
        &IdTranslator,
    );
    start(
        &mut conversation,
        "toolu_2",
        ToolKind::Run,
        "pwd",
        after(now, 200),
    );

    let scene = scene_at(&mut conversation, after(now, 2_000));

    let header = flow_line(&scene, "⌘ pwd");
    let answer = flow_line(&scene, "Listing.");
    let ended = flow_line(&scene, "⌘ ls");
    assert_eq!(header.line.indent, TEXT_INDENT);
    assert_eq!(header.line.indent, answer.line.indent);
    assert_eq!(header.line.indent, ended.line.indent);
    assert_eq!(conversation.running_rows(after(now, 2_000)).len(), 5);
}

#[test]
fn starts_the_output_where_the_command_starts() {
    let now = Instant::now();
    let mut conversation = sent("test it", now);
    start(&mut conversation, "toolu_1", ToolKind::Run, "ls", now);
    print(&mut conversation, "toolu_1", &["one"], now);

    let scene = scene_at(&mut conversation, after(now, 300));

    let header = flow_line(&scene, "⌘ ls");
    let output = &scene.panes[1];
    let first = &output.lines[0];
    let header_left = left_of(&scene.panes[0], header);
    let output_left = left_of(output, first);
    assert_eq!(text_of(first), "  one");
    assert!(
        (output_left - header_left).abs() < SAME_PIXEL,
        "{output_left} {header_left}"
    );
}

#[test]
fn cuts_the_output_at_the_right_of_the_column() {
    let now = Instant::now();
    let mut conversation = sent("test it", now);
    start(&mut conversation, "toolu_1", ToolKind::Run, "cat", now);
    print(&mut conversation, "toolu_1", &[&"x".repeat(400)], now);

    let scene = scene_at(&mut conversation, after(now, 300));

    let output = &scene.panes[1];
    let line = &output.lines[0];
    let right = right_of(output, line);
    assert!(text_of(line).ends_with('…'));
    assert!(ends_at_the_column(right), "{right}");
}

#[test]
fn ends_the_rate_of_each_agent_at_the_right_of_the_column() {
    let now = Instant::now();
    let mut conversation = with_agents(now);

    let scene = scene_at(&mut conversation, after(now, 100));

    let curtain = &scene.panes[1..=2];
    let rates: Vec<f32> = curtain
        .iter()
        .flat_map(|pane| pane.lines.iter().map(move |placed| (pane, placed)))
        .filter(|(_, placed)| text_of(placed).starts_with("–––"))
        .map(|(pane, placed)| right_of(pane, placed))
        .collect();
    assert_eq!(rates.len(), 2);
    assert!(
        rates.iter().all(|&right| ends_at_the_column(right)),
        "{rates:?}"
    );
}
