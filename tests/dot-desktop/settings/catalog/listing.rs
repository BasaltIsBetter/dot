use dot_api::Listing;

use super::*;
use crate::app::tests::IdTranslator;
use crate::settings::tests::test_settings;

fn tuning_after(listed: Listed, option: usize) -> Tuning {
    let mut tuning = test_settings().tuning;
    listed.choose(option, &mut tuning);
    tuning
}

#[test]
fn offers_when_named_then_always() {
    assert_eq!(Listed::options(), 2);
    assert_eq!(
        Listed::option_name(0, &IdTranslator),
        Text::ListingWhenNamed.id()
    );
    assert_eq!(
        Listed::option_name(1, &IdTranslator),
        Text::ListingAlways.id()
    );
    assert_eq!(Listed::option_name(2, &IdTranslator), "");
}

#[test]
fn sets_the_skills_alone() {
    let tuning = tuning_after(Listed::Skills, 1);

    assert_eq!(tuning.skills, Listing::Always);
    assert_eq!(tuning.agents, test_settings().tuning.agents);
    assert_eq!(Listed::Skills.chosen(&tuning), 1);
    assert_eq!(Listed::Agents.chosen(&tuning), 0);
}

#[test]
fn sets_the_agents_alone() {
    let tuning = tuning_after(Listed::Agents, 1);

    assert_eq!(tuning.agents, Listing::Always);
    assert_eq!(tuning.skills, test_settings().tuning.skills);
    assert_eq!(Listed::Agents.chosen(&tuning), 1);
    assert_eq!(Listed::Skills.chosen(&tuning), 0);
}

#[test]
fn ignores_an_option_past_the_last() {
    assert_eq!(tuning_after(Listed::Skills, 2), test_settings().tuning);
    assert_eq!(tuning_after(Listed::Agents, 2), test_settings().tuning);
}

#[test]
fn gives_each_its_own_label_and_hint() {
    assert_eq!(Listed::Skills.label(), Text::SettingSkills);
    assert_eq!(Listed::Skills.hint(), Text::SettingSkillsHint);
    assert_eq!(Listed::Agents.label(), Text::SettingAgents);
    assert_eq!(Listed::Agents.hint(), Text::SettingAgentsHint);
}
