use std::io;

use super::*;

const CAUSE: &str = "claude: command not found";

#[test]
fn explains_each_failure_with_its_own_text() {
    let failures = [
        (
            CatalogFailure::NotThroughClaudeCode,
            Text::SkillsOnlyThroughClaudeCode,
        ),
        (
            CatalogFailure::ClaudeCodeSilent,
            Text::SkillsClaudeCodeSilent,
        ),
        (CatalogFailure::Stopped, Text::SkillsStopped),
    ];

    for (failure, text) in failures {
        assert_eq!(failure.text(), text);
    }
}

#[test]
fn displays_the_id_of_its_text() {
    let error = CatalogError::new(CatalogFailure::ClaudeCodeSilent);

    assert_eq!(error.to_string(), "skills-claude-code-silent");
    assert_eq!(error.failure(), CatalogFailure::ClaudeCodeSilent);
    assert!(error.source().is_none());
}

#[test]
fn keeps_its_technical_cause_as_source() {
    let error = CatalogError::caused_by(CatalogFailure::ClaudeCodeSilent, io::Error::other(CAUSE));

    assert_eq!(error.source().map(ToString::to_string), Some(CAUSE.into()));
    assert_eq!(error.failure(), CatalogFailure::ClaudeCodeSilent);
}
