//! Benches of the replies' hot paths: `cargo bench -p dot-model --features bench`.

use std::hint::black_box;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use dot_api::{Detail, ReplyEvent, ToolEnd, ToolKind, ToolUse};
use dot_model::bench::{
    claude_code_output, claude_code_reply, existing_file, hand_over, kept_conversation,
    listen_to_claude_code, prepare_request, read_claude_code, read_claude_code_directly,
    read_reply, reply_stream, take_up,
};

const LONG_REPLY: usize = 100 * 1_024;
const HISTORY: usize = 1_024 * 1_024;
const KEPT_CONVERSATION: usize = 32 * 1_024 * 1_024;
const PIECES: usize = 5_000;

fn reading_a_long_reply(criterion: &mut Criterion) {
    let stream = reply_stream(LONG_REPLY);
    criterion.bench_function("stream/read_100k", |bench| {
        bench.iter(|| black_box(read_reply(black_box(&stream))));
    });
}

fn reading_claude_code(criterion: &mut Criterion) {
    let output: &'static [u8] = Box::leak(claude_code_output(LONG_REPLY).into_boxed_slice());
    criterion.bench_function("stream/claude_code_100k", |bench| {
        bench.iter(|| black_box(read_claude_code(black_box(output))));
    });
    criterion.bench_function("stream/claude_code_100k_directly", |bench| {
        bench.iter(|| black_box(read_claude_code_directly(black_box(output))));
    });
    let reply: &'static [u8] = Box::leak(claude_code_reply(LONG_REPLY).into_boxed_slice());
    criterion.bench_function("stream/claude_code_100k_listened", |bench| {
        bench.iter(|| black_box(listen_to_claude_code(black_box(reply))));
    });
}

fn preparing_a_request(criterion: &mut Criterion) {
    let history = vec![b'x'; HISTORY];
    criterion.bench_function("request/prepare_1m_history", |bench| {
        bench.iter(|| black_box(prepare_request(black_box(&history))));
    });
}

fn watching_what_claude_reads(criterion: &mut Criterion) {
    let pieces = vec![ReplyEvent::Text("a few words of text ".to_owned()); PIECES];
    criterion.bench_function("neighbours/hand_over_5000_pieces_alone", |bench| {
        bench.iter(|| black_box(hand_over(black_box(&pieces), false, None)));
    });
    criterion.bench_function("neighbours/hand_over_5000_pieces_among_others", |bench| {
        bench.iter(|| black_box(hand_over(black_box(&pieces), true, None)));
    });
    let file = existing_file();
    let read = [
        ReplyEvent::ToolStarted {
            id: "toolu_1".to_owned(),
            tool: ToolUse {
                kind: ToolKind::Read,
                subject: file.to_string_lossy().into_owned(),
            },
        },
        ReplyEvent::ToolEnded {
            id: "toolu_1".to_owned(),
            end: ToolEnd::Done(Detail::Lines(40)),
        },
    ];
    criterion.bench_function("neighbours/notice_a_file_read", |bench| {
        bench.iter(|| black_box(hand_over(black_box(&read), true, file.parent())));
    });
}

fn recalling_a_long_conversation(criterion: &mut Criterion) {
    let conversation = kept_conversation(KEPT_CONVERSATION);
    criterion.bench_function("memory/take_up_32_mib", |bench| {
        bench.iter_batched(
            || conversation.clone(),
            |history| black_box(take_up(history)),
            BatchSize::LargeInput,
        );
    });
}

criterion_group!(
    replies,
    reading_a_long_reply,
    reading_claude_code,
    preparing_a_request,
    watching_what_claude_reads
);
criterion_group! {
    name = memory;
    config = Criterion::default().sample_size(20);
    targets = recalling_a_long_conversation
}
criterion_main!(replies, memory);
