use std::time::Duration;

use dot_api::Detail;

use super::*;

const DONE: ToolEnd = ToolEnd::Done(Detail::Nothing);

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

fn seeing(loaded: &[&str], in_context: &[&str]) -> LoadedSkills {
    let mut skills = LoadedSkills::default();
    skills.see(&names(loaded), |name| in_context.contains(&name));
    skills
}

fn row_of_exchange(exchange: usize) -> Option<usize> {
    (exchange < 10).then_some(100 + exchange * 10)
}

fn launched(skills: &mut LoadedSkills, id: &str, name: &str, exchange: usize) {
    skills.start(id, name);
    skills.end(id, DONE, exchange);
}

#[test]
fn stacks_the_skills_claude_does_not_have_yet_in_their_order() {
    let skills = seeing(&["tdd", "simplify", "rust-router"], &["simplify"]);

    let pins = skills.pins(false, row_of_exchange);

    assert_eq!(
        pins,
        [
            Pin {
                name: "tdd",
                spot: Spot::Waiting { place: 0, of: 2 },
                glow: Glow::Rest,
            },
            Pin {
                name: "rust-router",
                spot: Spot::Waiting { place: 1, of: 2 },
                glow: Glow::Rest,
            },
        ]
    );
}

#[test]
fn sees_a_change_of_order_or_of_context() {
    let mut skills = seeing(&["a", "b"], &[]);

    skills.see(&names(&["b", "a"]), |_| false);
    let reordered: Vec<String> = skills
        .pins(false, row_of_exchange)
        .iter()
        .map(|pin| pin.name.to_owned())
        .collect();
    skills.see(&names(&["b", "a"]), |name| name == "a");
    let held = skills.pins(false, row_of_exchange).len();

    assert_eq!(reordered, ["b", "a"]);
    assert_eq!(held, 1);
}

#[test]
fn glows_live_only_for_the_skills_the_reply_was_asked_to_load() {
    let mut skills = seeing(&["tdd"], &[]);
    skills.ask();
    skills.see(&names(&["tdd", "loaded-during-the-reply"]), |_| false);

    let live = skills.pins(true, row_of_exchange);
    let at_rest = skills.pins(false, row_of_exchange);

    assert_eq!(live[0].glow, Glow::Live);
    assert_eq!(live[1].glow, Glow::Rest);
    assert!(at_rest.iter().all(|pin| pin.glow == Glow::Rest));
}

#[test]
fn asks_nothing_of_a_skill_claude_already_has() {
    let mut skills = seeing(&["tdd"], &["tdd"]);

    skills.ask();
    skills.see(&names(&["tdd"]), |_| false);

    assert_eq!(skills.pins(true, row_of_exchange)[0].glow, Glow::Rest);
}

#[test]
fn pins_a_skill_claude_has_beside_the_answer_that_loaded_it() {
    let start = Instant::now();
    let mut skills = seeing(&["tdd"], &[]);
    launched(&mut skills, "toolu_1", "tdd", 2);
    skills.land(start);
    skills.see(&names(&["tdd"]), |_| true);

    let pins = skills.pins(false, row_of_exchange);

    assert_eq!(
        pins,
        [Pin {
            name: "tdd",
            spot: Spot::Beside { row: 120, slot: 0 },
            glow: Glow::Landed(start),
        }]
    );
}

#[test]
fn stacks_the_skills_one_answer_loaded_under_each_other() {
    let start = Instant::now();
    let mut skills = LoadedSkills::default();
    launched(&mut skills, "toolu_1", "tdd", 1);
    launched(&mut skills, "toolu_2", "simplify", 1);
    launched(&mut skills, "toolu_3", "rust-router", 3);
    skills.land(start);
    skills.see(&names(&["tdd", "simplify", "rust-router"]), |_| true);

    let spots: Vec<Spot> = skills
        .pins(false, row_of_exchange)
        .iter()
        .map(|pin| pin.spot)
        .collect();

    assert_eq!(
        spots,
        [
            Spot::Beside { row: 110, slot: 0 },
            Spot::Beside { row: 110, slot: 1 },
            Spot::Beside { row: 130, slot: 0 },
        ]
    );
}

#[test]
fn pins_a_skill_loaded_again_beside_the_latest_answer() {
    let start = Instant::now();
    let mut skills = LoadedSkills::default();
    launched(&mut skills, "toolu_1", "tdd", 1);
    skills.land(start);
    launched(&mut skills, "toolu_2", "tdd", 4);
    let later = start + Duration::from_secs(9);
    skills.land(later);
    skills.see(&names(&["tdd"]), |_| true);

    let pins = skills.pins(false, row_of_exchange);

    assert_eq!(pins[0].spot, Spot::Beside { row: 140, slot: 0 });
    assert_eq!(pins[0].glow, Glow::Landed(later));
}

#[test]
fn waits_again_when_a_summary_left_a_loaded_skill_out() {
    let mut skills = LoadedSkills::default();
    launched(&mut skills, "toolu_1", "tdd", 1);
    skills.land(Instant::now());
    skills.see(&names(&["tdd"]), |_| false);

    let pins = skills.pins(false, row_of_exchange);

    assert_eq!(pins[0].spot, Spot::Waiting { place: 0, of: 1 });
}

#[test]
fn pins_nothing_it_cannot_place() {
    let mut skills = LoadedSkills::default();
    launched(&mut skills, "toolu_1", "out-of-sight", 12);
    skills.land(Instant::now());
    launched(&mut skills, "toolu_2", "loading-now", 2);
    skills.see(&names(&["unheard", "out-of-sight", "loading-now"]), |_| {
        true
    });

    assert_eq!(skills.pins(false, row_of_exchange), []);
}

#[test]
fn keeps_only_the_launches_that_ended_well() {
    let mut skills = LoadedSkills::default();
    skills.start("toolu_1", "failed");
    skills.start("toolu_2", "refused");
    skills.start("toolu_3", "stopped");

    skills.end("toolu_1", ToolEnd::Failed, 0);
    skills.end("toolu_2", ToolEnd::Refused, 0);
    skills.end("toolu_3", ToolEnd::Stopped, 0);
    skills.end("toolu_unknown", DONE, 0);

    assert_eq!(skills.launches, []);
    assert_eq!(skills.loading, []);
}

#[test]
fn lands_each_launch_once_and_forgets_what_the_reply_asked() {
    let start = Instant::now();
    let mut skills = seeing(&["tdd"], &[]);
    skills.ask();
    launched(&mut skills, "toolu_1", "tdd", 0);
    skills.start("toolu_2", "never-ended");

    skills.land(start);
    skills.land(start + Duration::from_secs(5));

    assert_eq!(skills.launches[0].landed, Some(start));
    assert_eq!(skills.loading, []);
    assert_eq!(skills.asked, Vec::<String>::new());
}

#[test]
fn cools_for_1_2_seconds_after_an_answer_loaded_a_skill() {
    let start = Instant::now();
    let mut skills = LoadedSkills::default();
    assert!(!skills.is_cooling(start));
    launched(&mut skills, "toolu_1", "tdd", 0);
    assert!(!skills.is_cooling(start));

    skills.land(start);

    assert!(skills.is_cooling(start + Duration::from_millis(1_100)));
    assert!(!skills.is_cooling(start + Duration::from_millis(1_200)));
}

#[test]
fn a_conversation_sees_the_skills_its_session_loaded() {
    let mut conversation = Conversation::default();

    conversation.see_loaded(&names(&["tdd"]), |_| false);

    assert_eq!(conversation.loaded.pins(false, row_of_exchange).len(), 1);
}
