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

fn launched(skills: &mut LoadedSkills, id: &str, name: &str) {
    skills.start(id, name);
    skills.end(id, DONE);
}

#[test]
fn stacks_the_skills_claude_does_not_have_yet_in_their_order() {
    let skills = seeing(&["tdd", "simplify", "rust-router"], &["simplify"]);

    let pins = skills.pins(false);

    assert_eq!(
        pins,
        [
            Pin {
                name: "tdd",
                spot: Spot::Waiting { place: 0, of: 2 },
                glow: Glow::Rest,
            },
            Pin {
                name: "simplify",
                spot: Spot::Pinned { place: 0 },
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
        .pins(false)
        .iter()
        .map(|pin| pin.name.to_owned())
        .collect();
    skills.see(&names(&["b", "a"]), |name| name == "a");
    let spots: Vec<Spot> = skills.pins(false).iter().map(|pin| pin.spot).collect();

    assert_eq!(reordered, ["b", "a"]);
    assert_eq!(
        spots,
        [Spot::Waiting { place: 0, of: 1 }, Spot::Pinned { place: 0 }]
    );
}

#[test]
fn glows_live_only_for_the_skills_the_reply_was_asked_to_load() {
    let mut skills = seeing(&["tdd"], &[]);
    skills.ask();
    skills.see(&names(&["tdd", "loaded-during-the-reply"]), |_| false);

    let live = skills.pins(true);
    let at_rest = skills.pins(false);

    assert_eq!(live[0].glow, Glow::Live);
    assert_eq!(live[1].glow, Glow::Rest);
    assert!(at_rest.iter().all(|pin| pin.glow == Glow::Rest));
}

#[test]
fn asks_nothing_of_a_skill_claude_already_has() {
    let mut skills = seeing(&["tdd"], &["tdd"]);

    skills.ask();
    skills.see(&names(&["tdd"]), |_| false);

    assert_eq!(skills.pins(true)[0].glow, Glow::Rest);
}

#[test]
fn pins_a_skill_claude_has_in_a_fixed_stack_whatever_the_answer() {
    let start = Instant::now();
    let mut skills = seeing(&["tdd"], &[]);
    launched(&mut skills, "toolu_1", "tdd");
    skills.land(start);
    skills.see(&names(&["tdd"]), |_| true);

    let pins = skills.pins(false);

    assert_eq!(
        pins,
        [Pin {
            name: "tdd",
            spot: Spot::Pinned { place: 0 },
            glow: Glow::Landed(start),
        }]
    );
}

#[test]
fn stacks_the_skills_claude_has_in_their_order() {
    let start = Instant::now();
    let mut skills = LoadedSkills::default();
    launched(&mut skills, "toolu_1", "tdd");
    launched(&mut skills, "toolu_2", "simplify");
    skills.land(start);
    skills.see(&names(&["tdd", "waiting", "simplify", "page"]), |name| {
        name != "waiting"
    });

    let spots: Vec<Spot> = skills.pins(false).iter().map(|pin| pin.spot).collect();

    assert_eq!(
        spots,
        [
            Spot::Pinned { place: 0 },
            Spot::Waiting { place: 0, of: 1 },
            Spot::Pinned { place: 1 },
            Spot::Pinned { place: 2 },
        ]
    );
}

#[test]
fn a_skill_loaded_from_the_page_is_pinned_at_rest_and_a_relaunch_glows_anew() {
    let start = Instant::now();
    let mut skills = LoadedSkills::default();
    skills.see(&names(&["page"]), |_| true);
    assert_eq!(skills.pins(false)[0].glow, Glow::Rest);

    launched(&mut skills, "toolu_1", "page");
    skills.land(start);
    launched(&mut skills, "toolu_2", "page");
    let later = start + Duration::from_secs(9);
    skills.land(later);

    assert_eq!(skills.pins(false)[0].glow, Glow::Landed(later));
}

#[test]
fn waits_again_when_a_summary_left_a_loaded_skill_out() {
    let mut skills = LoadedSkills::default();
    launched(&mut skills, "toolu_1", "tdd");
    skills.land(Instant::now());
    skills.see(&names(&["tdd"]), |_| false);

    let pins = skills.pins(false);

    assert_eq!(pins[0].spot, Spot::Waiting { place: 0, of: 1 });
}

#[test]
fn keeps_only_the_launches_that_ended_well() {
    let mut skills = LoadedSkills::default();
    skills.start("toolu_1", "failed");
    skills.start("toolu_2", "refused");
    skills.start("toolu_3", "stopped");

    skills.end("toolu_1", ToolEnd::Failed);
    skills.end("toolu_2", ToolEnd::Refused);
    skills.end("toolu_3", ToolEnd::Stopped);
    skills.end("toolu_unknown", DONE);

    assert_eq!(skills.launches, []);
    assert_eq!(skills.loading, []);
}

#[test]
fn lands_each_launch_once_and_forgets_what_the_reply_asked() {
    let start = Instant::now();
    let mut skills = seeing(&["tdd"], &[]);
    skills.ask();
    launched(&mut skills, "toolu_1", "tdd");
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
    launched(&mut skills, "toolu_1", "tdd");
    assert!(!skills.is_cooling(start));

    skills.land(start);

    assert!(skills.is_cooling(start + Duration::from_millis(1_100)));
    assert!(!skills.is_cooling(start + Duration::from_millis(1_200)));
}

#[test]
fn a_conversation_sees_the_skills_its_session_loaded() {
    let mut conversation = Conversation::default();

    conversation.see_loaded(&names(&["tdd"]), |_| false);

    assert_eq!(conversation.loaded.pins(false).len(), 1);
}
