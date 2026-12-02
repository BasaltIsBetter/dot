use super::*;

#[test]
fn says_why_the_settings_were_not_saved() {
    let error = PreferencesError("disk full".to_owned());

    assert_eq!(error.text(), Text::SettingsUnsaved);
    assert_eq!(error.to_string(), "settings-unsaved: disk full");
}

struct Forgetful;

impl Preferences for Forgetful {
    fn load(&self, defaults: &Settings) -> Settings {
        *defaults
    }

    fn save(&self, _settings: &Settings, _defaults: &Settings) -> Result<(), PreferencesError> {
        Ok(())
    }
}

#[test]
fn preferences_that_keep_no_favourites_keep_none_and_refuse_nothing() {
    let forgetful = Forgetful;

    let kept = forgetful.keep_favorite_skills(&["rust-router".to_owned()]);

    assert_eq!(kept, Ok(()));
    assert_eq!(forgetful.favorite_skills(), Vec::<String>::new());
}
