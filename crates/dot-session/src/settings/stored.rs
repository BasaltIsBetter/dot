use dot_api::{
    CaretBlink, Column, CutLevel, Effort, Hue, InterfaceSize, Language, Listing, Model,
    PermissionMode, ReadingLine, SessionsColumn, Settings, Summaries, Toggle, Volume,
};
use serde_json::{Map, Value};

const ACTIONS: &str = "actions";
const SUMMARIES: [(Summaries, &str); 2] = [
    (Summaries::WhenTheyPay, "when-they-pay"),
    (Summaries::LeftToClaude, "left-to-claude"),
];
const LISTINGS: [(Listing, &str); 2] = [
    (Listing::WhenNamed, "when-named"),
    (Listing::Always, "always"),
];
const PERMISSIONS: [(PermissionMode, &str); 2] = [
    (PermissionMode::Bypass, "bypass"),
    (PermissionMode::Ask, "ask"),
];
const HUES: [(Hue, &str); 8] = [
    (Hue::Orange, "orange"),
    (Hue::Red, "red"),
    (Hue::Amber, "amber"),
    (Hue::Green, "green"),
    (Hue::Cyan, "cyan"),
    (Hue::Blue, "blue"),
    (Hue::Violet, "violet"),
    (Hue::Pink, "pink"),
];
const TOGGLES: [(Toggle, &str); 2] = [(Toggle::On, "on"), (Toggle::Off, "off")];
const COLUMNS: [(Column, &str); 3] = [
    (Column::Narrow, "64"),
    (Column::Medium, "80"),
    (Column::Wide, "96"),
];
const READING_LINES: [(ReadingLine, &str); 2] = [
    (ReadingLine::Middle, "middle"),
    (ReadingLine::Third, "third"),
];
const CARETS: [(CaretBlink, &str); 2] = [
    (CaretBlink::Blinking, "blinking"),
    (CaretBlink::Steady, "steady"),
];
const SESSIONS_COLUMNS: [(SessionsColumn, &str); 2] = [
    (SessionsColumn::Auto, "auto"),
    (SessionsColumn::Never, "never"),
];

const VOLUMES: [&str; 21] = [
    "0", "5", "10", "15", "20", "25", "30", "35", "40", "45", "50", "55", "60", "65", "70", "75",
    "80", "85", "90", "95", "100",
];

const CUT_LEVELS: [(CutLevel, &str); 4] = [
    (CutLevel::Never, "never"),
    (CutLevel::Late, "late"),
    (CutLevel::Measured, "measured"),
    (CutLevel::Early, "early"),
];

const SIZES: [(InterfaceSize, &str); 5] = [
    (InterfaceSize::Small, "80"),
    (InterfaceSize::Medium, "90"),
    (InterfaceSize::Large, "100"),
    (InterfaceSize::Larger, "115"),
    (InterfaceSize::Largest, "130"),
];

struct Field {
    key: &'static str,
    name: fn(&Settings) -> &'static str,
    set: fn(&mut Settings, &str) -> Option<()>,
}

const FIELDS: [Field; 24] = [
    Field {
        key: "model",
        name: |settings| settings.tuning.model.id,
        set: |settings, name| {
            settings.tuning.model = Model::with_id(name)?;
            Some(())
        },
    },
    Field {
        key: "effort",
        name: |settings| settings.tuning.effort.api_name(),
        set: |settings, name| {
            settings.tuning.effort = Effort::with_api_name(name)?;
            Some(())
        },
    },
    Field {
        key: "summaries",
        name: |settings| named(&SUMMARIES, settings.tuning.summaries),
        set: |settings, name| {
            settings.tuning.summaries = by_name(&SUMMARIES, name)?;
            Some(())
        },
    },
    Field {
        key: "skills",
        name: |settings| named(&LISTINGS, settings.tuning.skills),
        set: |settings, name| {
            settings.tuning.skills = by_name(&LISTINGS, name)?;
            Some(())
        },
    },
    Field {
        key: "agents",
        name: |settings| named(&LISTINGS, settings.tuning.agents),
        set: |settings, name| {
            settings.tuning.agents = by_name(&LISTINGS, name)?;
            Some(())
        },
    },
    Field {
        key: ACTIONS,
        name: |settings| named(&PERMISSIONS, settings.permissions),
        set: |settings, name| {
            settings.permissions = by_name(&PERMISSIONS, name)?;
            Some(())
        },
    },
    Field {
        key: "color",
        name: |settings| named(&HUES, settings.color),
        set: |settings, name| {
            settings.color = by_name(&HUES, name)?;
            Some(())
        },
    },
    Field {
        key: "state-colors",
        name: |settings| named(&TOGGLES, settings.state_colors),
        set: |settings, name| {
            settings.state_colors = by_name(&TOGGLES, name)?;
            Some(())
        },
    },
    Field {
        key: "tool-colors",
        name: |settings| named(&TOGGLES, settings.tool_colors),
        set: |settings, name| {
            settings.tool_colors = by_name(&TOGGLES, name)?;
            Some(())
        },
    },
    Field {
        key: "output-cleaning",
        name: |settings| named(&TOGGLES, settings.tuning.compaction.cleaning),
        set: |settings, name| {
            settings.tuning.compaction.cleaning = by_name(&TOGGLES, name)?;
            Some(())
        },
    },
    Field {
        key: "output-rewriting",
        name: |settings| named(&TOGGLES, settings.tuning.compaction.rewriting),
        set: |settings, name| {
            settings.tuning.compaction.rewriting = by_name(&TOGGLES, name)?;
            Some(())
        },
    },
    Field {
        key: "output-progress",
        name: |settings| named(&TOGGLES, settings.tuning.compaction.progress),
        set: |settings, name| {
            settings.tuning.compaction.progress = by_name(&TOGGLES, name)?;
            Some(())
        },
    },
    Field {
        key: "contents-cut",
        name: |settings| named(&CUT_LEVELS, settings.tuning.compaction.contents_cut),
        set: |settings, name| {
            settings.tuning.compaction.contents_cut = by_name(&CUT_LEVELS, name)?;
            Some(())
        },
    },
    Field {
        key: "outputs-cut",
        name: |settings| named(&CUT_LEVELS, settings.tuning.compaction.outputs_cut),
        set: |settings, name| {
            settings.tuning.compaction.outputs_cut = by_name(&CUT_LEVELS, name)?;
            Some(())
        },
    },
    Field {
        key: "language",
        name: |settings| settings.language.code(),
        set: |settings, name| {
            settings.language = Language::with_code(name)?;
            Some(())
        },
    },
    Field {
        key: "size",
        name: |settings| named(&SIZES, settings.size),
        set: |settings, name| {
            settings.size = by_name(&SIZES, name)?;
            Some(())
        },
    },
    Field {
        key: "column",
        name: |settings| named(&COLUMNS, settings.column),
        set: |settings, name| {
            settings.column = by_name(&COLUMNS, name)?;
            Some(())
        },
    },
    Field {
        key: "reading-line",
        name: |settings| named(&READING_LINES, settings.reading_line),
        set: |settings, name| {
            settings.reading_line = by_name(&READING_LINES, name)?;
            Some(())
        },
    },
    Field {
        key: "caret",
        name: |settings| named(&CARETS, settings.caret),
        set: |settings, name| {
            settings.caret = by_name(&CARETS, name)?;
            Some(())
        },
    },
    Field {
        key: "sessions-column",
        name: |settings| named(&SESSIONS_COLUMNS, settings.sessions_column),
        set: |settings, name| {
            settings.sessions_column = by_name(&SESSIONS_COLUMNS, name)?;
            Some(())
        },
    },
    Field {
        key: "status-bar",
        name: |settings| named(&TOGGLES, settings.status_bar),
        set: |settings, name| {
            settings.status_bar = by_name(&TOGGLES, name)?;
            Some(())
        },
    },
    Field {
        key: "skill-sprites",
        name: |settings| named(&TOGGLES, settings.skill_sprites),
        set: |settings, name| {
            settings.skill_sprites = by_name(&TOGGLES, name)?;
            Some(())
        },
    },
    Field {
        key: "sound",
        name: |settings| named(&TOGGLES, settings.sound),
        set: |settings, name| {
            settings.sound = by_name(&TOGGLES, name)?;
            Some(())
        },
    },
    Field {
        key: "volume",
        name: |settings| volume_name(settings.volume),
        set: |settings, name| {
            settings.volume = volume_named(name)?;
            Some(())
        },
    },
];

pub(crate) fn read(written: &[u8], defaults: &Settings) -> Settings {
    let mut settings = *defaults;
    let Ok(Value::Object(fields)) = serde_json::from_slice::<Value>(written) else {
        tracing::warn!("the settings are not JSON Dot reads: Claude asks before it acts");
        return cautious(defaults);
    };
    for field in &FIELDS {
        if let Some(name) = fields.get(field.key).and_then(Value::as_str) {
            let mut changed = settings;
            if (field.set)(&mut changed, name).is_some() {
                settings = changed;
            }
        }
    }
    let actions = fields.get(ACTIONS);
    let known = actions
        .and_then(Value::as_str)
        .is_some_and(|name| by_name(&PERMISSIONS, name).is_some());
    if actions.is_some() && !known {
        tracing::warn!("the actions setting is unknown: Claude asks before it acts");
        settings.permissions = PermissionMode::Ask;
    }
    settings
}

pub(crate) const fn cautious(defaults: &Settings) -> Settings {
    Settings {
        permissions: PermissionMode::Ask,
        ..*defaults
    }
}

pub(crate) fn written(settings: &Settings, defaults: &Settings) -> Vec<u8> {
    let fields: Map<String, Value> = FIELDS
        .iter()
        .map(|field| (field.key, (field.name)(settings), (field.name)(defaults)))
        .filter(|(_, name, default)| name != default)
        .map(|(key, name, _)| (key.to_owned(), Value::from(name)))
        .collect();
    let mut bytes = Value::Object(fields).to_string().into_bytes();
    bytes.push(b'\n');
    bytes
}

pub(crate) fn hue_name(hue: Hue) -> &'static str {
    named(&HUES, hue)
}

pub(crate) fn hue_named(name: &str) -> Option<Hue> {
    by_name(&HUES, name)
}

fn volume_name(volume: Volume) -> &'static str {
    VOLUMES
        .get(usize::from(volume.percent() / Volume::STEP))
        .copied()
        .unwrap_or_default()
}

fn volume_named(name: &str) -> Option<Volume> {
    let steps = VOLUMES.iter().position(|each| *each == name)?;
    Volume::new(u8::try_from(steps).ok()?.checked_mul(Volume::STEP)?)
}

fn named<T: Copy + PartialEq>(table: &[(T, &'static str)], value: T) -> &'static str {
    table
        .iter()
        .find(|(each, _)| *each == value)
        .map_or("", |(_, name)| name)
}

fn by_name<T: Copy>(table: &[(T, &'static str)], name: &str) -> Option<T> {
    table
        .iter()
        .find(|(_, each)| *each == name)
        .map(|(value, _)| *value)
}

#[cfg(test)]
#[path = "../../../../tests/dot-session/settings/stored.rs"]
pub(crate) mod tests;
