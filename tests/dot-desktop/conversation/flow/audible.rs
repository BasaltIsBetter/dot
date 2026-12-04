use super::*;

const WIDTH: usize = 80;

fn words_of(audible: &mut Audible) -> Vec<u32> {
    audible
        .take()
        .into_iter()
        .filter_map(|heard| match heard {
            Heard::Words { count, .. } => Some(count),
            _ => None,
        })
        .collect()
}

#[test]
fn each_word_written_ticks_once() {
    let mut audible = Audible::default();
    audible.wrote("Hello there, ", WIDTH);
    audible.wrote("friend", WIDTH);
    assert_eq!(words_of(&mut audible), vec![2, 1]);
}

#[test]
fn a_word_split_across_pieces_ticks_once() {
    let mut audible = Audible::default();
    audible.wrote("Hel", WIDTH);
    audible.wrote("lo", WIDTH);
    assert_eq!(words_of(&mut audible), vec![1]);
}

#[test]
fn spaces_alone_make_no_tick() {
    let mut audible = Audible::default();
    audible.wrote("  \n ", WIDTH);
    assert_eq!(audible.take().len(), 0);
}

#[test]
fn a_table_row_ticks_once_whatever_its_cells() {
    let mut audible = Audible::default();
    audible.wrote("| a | b | c |\n| d | e |\nafter it", WIDTH);
    assert_eq!(words_of(&mut audible), vec![4]);
}

#[test]
fn the_tick_lands_where_the_last_word_arrives() {
    let mut audible = Audible::default();
    audible.wrote("abcd efgh", 10);
    assert_eq!(
        audible.take(),
        vec![Heard::Words {
            count: 2,
            share: 0.9
        }]
    );
    audible.wrote("\nab", 10);
    assert_eq!(
        audible.take(),
        vec![Heard::Words {
            count: 1,
            share: 0.2
        }]
    );
}

#[test]
fn tools_are_counted_within_their_reply() {
    let mut audible = Audible::default();
    audible.tool_started(false);
    audible.tool_started(true);
    audible.tool_ended(false);
    audible.tool_ended(true);
    assert_eq!(
        audible.take(),
        vec![
            Heard::ToolStarted {
                index: 0,
                agent: false
            },
            Heard::ToolStarted {
                index: 1,
                agent: true
            },
            Heard::ToolEnded {
                failed: false,
                progress: 0.5
            },
            Heard::ToolEnded {
                failed: true,
                progress: 1.0
            },
        ]
    );
    audible.settled(true);
    audible.take();
    audible.tool_started(false);
    assert_eq!(
        audible.take(),
        vec![Heard::ToolStarted {
            index: 0,
            agent: false
        }]
    );
}

#[test]
fn a_reply_settles_only_when_it_ended_well_and_said_something() {
    let mut audible = Audible::default();
    audible.settled(true);
    assert_eq!(audible.take().len(), 0);
    audible.wrote("done", WIDTH);
    audible.take();
    audible.settled(false);
    assert_eq!(audible.take().len(), 0);
    audible.wrote("done", WIDTH);
    audible.take();
    audible.settled(true);
    assert_eq!(audible.take(), vec![Heard::Settled]);
}

#[test]
fn forgetting_drops_what_a_replay_heard() {
    let mut audible = Audible::default();
    audible.wrote("old words", WIDTH);
    audible.asked();
    audible.forget();
    assert_eq!(audible.take().len(), 0);
}
