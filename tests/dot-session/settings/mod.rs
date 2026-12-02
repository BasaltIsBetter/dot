use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};

use dot_api::{Column, Effort, PermissionMode};

use super::*;
use crate::git::tests::ScratchFolder;
use crate::private::{BEING_WRITTEN, PRIVATE_FILE, PRIVATE_FOLDER};
use crate::settings::stored::tests::defaults;

#[test]
fn starts_from_the_defaults_without_a_file() {
    let folder = ScratchFolder::new("settings-none");

    assert_eq!(
        FilePreferences::new(Some(folder.path().to_path_buf())).load(&defaults()),
        defaults()
    );
}

#[test]
fn keeps_what_it_saved_for_the_next_launch() {
    let folder = ScratchFolder::new("settings-kept");
    let preferences = FilePreferences::new(Some(folder.path().to_path_buf()));
    let mut settings = defaults();
    settings.tuning.effort = Effort::Max;
    settings.column = Column::Narrow;

    preferences.save(&settings, &defaults()).unwrap();

    assert_eq!(preferences.load(&defaults()), settings);
    assert!(
        !folder
            .path()
            .join(format!("{FILE_NAME}{BEING_WRITTEN}"))
            .exists()
    );
}

#[test]
fn creates_its_folder_for_its_owner_only() {
    let parent = ScratchFolder::new("settings-folder");
    let folder = parent.path().join("Dot");
    let preferences = FilePreferences::new(Some(folder.clone()));

    preferences.save(&defaults(), &defaults()).unwrap();

    let folder_mode = fs::metadata(&folder).unwrap().permissions().mode() & 0o777;
    let file_mode = fs::metadata(folder.join(FILE_NAME))
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(folder_mode, PRIVATE_FOLDER);
    assert_eq!(file_mode, PRIVATE_FILE);
}

#[test]
fn without_a_folder_keeps_nothing_and_says_so() {
    let preferences = FilePreferences::new(None);

    assert_eq!(preferences.load(&defaults()), defaults());
    assert_eq!(
        preferences.save(&defaults(), &defaults()),
        Err(PreferencesError(NO_FOLDER.to_owned()))
    );
}

#[test]
fn reads_no_more_than_its_largest_file() {
    let folder = ScratchFolder::new("settings-large");
    let padding = " ".repeat(usize::try_from(LARGEST_FILE).unwrap());
    folder.write(FILE_NAME, &format!("{padding}{{\"effort\":\"low\"}}"));

    let loaded = FilePreferences::new(Some(folder.path().to_path_buf())).load(&defaults());

    assert_eq!(loaded, asking(defaults()));
}

#[test]
fn reads_a_file_just_under_its_largest_size() {
    let folder = ScratchFolder::new("settings-fits");
    let setting = "{\"effort\":\"low\"}";
    let padding = " ".repeat(usize::try_from(LARGEST_FILE).unwrap() - setting.len());
    folder.write(FILE_NAME, &format!("{padding}{setting}"));

    let loaded = FilePreferences::new(Some(folder.path().to_path_buf())).load(&defaults());

    assert_eq!(loaded.tuning.effort, Effort::Low);
}

#[test]
fn a_folder_in_place_of_the_file_gives_the_defaults_asking_first() {
    let folder = ScratchFolder::new("settings-dir");
    fs::create_dir(folder.path().join(FILE_NAME)).unwrap();

    let preferences = FilePreferences::new(Some(folder.path().to_path_buf()));

    assert_eq!(preferences.load(&defaults()), asking(defaults()));
}

#[test]
fn a_file_it_cannot_open_makes_claude_ask_first() {
    let folder = ScratchFolder::new("settings-locked");
    let path = folder.write(FILE_NAME, "{}");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    let readable_anyway = fs::File::open(&path).is_ok();

    let loaded = FilePreferences::new(Some(folder.path().to_path_buf())).load(&defaults());

    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    if !readable_anyway {
        assert_eq!(loaded, asking(defaults()));
    }
}

#[test]
fn a_missing_file_keeps_the_default_actions() {
    let folder = ScratchFolder::new("settings-missing");

    let loaded = FilePreferences::new(Some(folder.path().to_path_buf())).load(&defaults());

    assert_eq!(loaded.permissions, PermissionMode::Bypass);
}

#[test]
fn replaces_a_link_instead_of_writing_where_it_leads() {
    let folder = ScratchFolder::new("settings-link");
    let elsewhere = folder.write("elsewhere.json", "untouched");
    symlink(&elsewhere, folder.path().join(FILE_NAME)).unwrap();
    let mut settings = defaults();
    settings.tuning.effort = Effort::Low;

    FilePreferences::new(Some(folder.path().to_path_buf()))
        .save(&settings, &defaults())
        .unwrap();

    assert_eq!(fs::read_to_string(&elsewhere).unwrap(), "untouched");
    assert!(
        !fs::symlink_metadata(folder.path().join(FILE_NAME))
            .unwrap()
            .is_symlink()
    );
}

#[test]
fn says_why_it_could_not_save() {
    let folder = ScratchFolder::new("settings-blocked");
    let blocked = folder.write("not-a-folder", "");

    let saved = FilePreferences::new(Some(blocked)).save(&defaults(), &defaults());

    assert!(saved.is_err());
}

#[test]
fn reads_a_file_of_sixty_kibibytes() {
    let folder = ScratchFolder::new("settings-sixty");
    let padding = " ".repeat(60 * 1_024);
    folder.write(FILE_NAME, &format!("{padding}{{\"effort\":\"low\"}}"));

    let loaded = FilePreferences::new(Some(folder.path().to_path_buf())).load(&defaults());

    assert_eq!(loaded.tuning.effort, Effort::Low);
}

fn asking(settings: Settings) -> Settings {
    Settings {
        permissions: PermissionMode::Ask,
        ..settings
    }
}

#[test]
fn trusts_no_project_without_a_file() {
    let folder = ScratchFolder::new("trusted-none");
    let preferences = FilePreferences::new(Some(folder.path().to_path_buf()));

    assert_eq!(preferences.trusted_projects(), Vec::<String>::new());
}

#[test]
fn keeps_the_trusted_projects_for_the_next_launch() {
    let folder = ScratchFolder::new("trusted-kept");
    let preferences = FilePreferences::new(Some(folder.path().to_path_buf()));
    let trusted = vec!["/Users/me/dot".to_owned(), "/Users/me/web".to_owned()];

    preferences.keep_trusted_projects(&trusted).unwrap();

    assert_eq!(preferences.trusted_projects(), trusted);
    let mode = fs::metadata(folder.path().join(TRUSTED_FILE_NAME))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, PRIVATE_FILE);
}

#[test]
fn reads_back_a_thousand_long_trusted_projects() {
    let folder = ScratchFolder::new("trusted-many");
    let preferences = FilePreferences::new(Some(folder.path().to_path_buf()));
    let trusted: Vec<String> = (0..1_024).map(|index| format!("/{index:0>4095}")).collect();

    preferences.keep_trusted_projects(&trusted).unwrap();

    assert_eq!(preferences.trusted_projects(), trusted);
}

#[test]
fn trusts_none_from_a_file_it_cannot_read() {
    let folder = ScratchFolder::new("trusted-unreadable");
    fs::create_dir(folder.path().join(TRUSTED_FILE_NAME)).unwrap();
    let preferences = FilePreferences::new(Some(folder.path().to_path_buf()));

    assert_eq!(preferences.trusted_projects(), Vec::<String>::new());
}

#[test]
fn trusts_nothing_and_keeps_nothing_without_a_folder() {
    let preferences = FilePreferences::new(None);

    assert_eq!(preferences.trusted_projects(), Vec::<String>::new());
    assert!(
        preferences
            .keep_trusted_projects(&["/a".to_owned()])
            .is_err()
    );
}

#[test]
fn keeps_the_favourite_skills_beside_the_settings() {
    let folder = ScratchFolder::new("settings-favourites");
    let preferences = FilePreferences::new(Some(folder.path().to_path_buf()));
    let favourites = vec!["simplify".to_owned(), "rust-router".to_owned()];

    assert_eq!(preferences.favorite_skills(), Vec::<String>::new());
    preferences.keep_favorite_skills(&favourites).unwrap();

    assert_eq!(preferences.favorite_skills(), favourites);
    assert_eq!(preferences.load(&defaults()), defaults());
    let mode = fs::metadata(folder.path().join(SKILLS_FILE_NAME))
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, PRIVATE_FILE);
}

#[test]
fn without_a_folder_keeps_no_favourite_and_says_so() {
    let preferences = FilePreferences::new(None);

    assert_eq!(preferences.favorite_skills(), Vec::<String>::new());
    assert!(
        preferences
            .keep_favorite_skills(&["simplify".to_owned()])
            .is_err()
    );
}

#[test]
fn favourites_too_large_to_read_are_none() {
    let folder = ScratchFolder::new("settings-favourites-large");
    let preferences = FilePreferences::new(Some(folder.path().to_path_buf()));
    let large = format!(
        "{{\"favorites\":[\"{}\"]}}",
        "a".repeat(usize::try_from(LARGEST_SKILLS_FILE).unwrap())
    );
    fs::write(folder.path().join(SKILLS_FILE_NAME), large).unwrap();

    assert_eq!(preferences.favorite_skills(), Vec::<String>::new());
}

#[test]
fn reads_back_a_thousand_long_favourites() {
    let folder = ScratchFolder::new("settings-favourites-many");
    let preferences = FilePreferences::new(Some(folder.path().to_path_buf()));
    let favourites: Vec<String> = (0..1_024)
        .map(|index| format!("{index:04}-{}", "x".repeat(200)))
        .collect();

    preferences.keep_favorite_skills(&favourites).unwrap();

    assert!(
        fs::metadata(folder.path().join(SKILLS_FILE_NAME))
            .unwrap()
            .len()
            > 200_000
    );
    assert_eq!(preferences.favorite_skills(), favourites);
}
