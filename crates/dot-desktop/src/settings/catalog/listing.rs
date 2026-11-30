use dot_api::{Listing, Text, Translator, Tuning};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Listed {
    Skills,
    Agents,
}

impl Listed {
    pub(crate) const fn label(self) -> Text {
        match self {
            Self::Skills => Text::SettingSkills,
            Self::Agents => Text::SettingAgents,
        }
    }

    pub(crate) const fn hint(self) -> Text {
        match self {
            Self::Skills => Text::SettingSkillsHint,
            Self::Agents => Text::SettingAgentsHint,
        }
    }

    pub(crate) const fn options() -> usize {
        Listing::ALL.len()
    }

    pub(crate) fn chosen(self, tuning: &Tuning) -> usize {
        let listing = self.of(tuning);
        Listing::ALL
            .iter()
            .position(|each| *each == listing)
            .unwrap_or(0)
    }

    pub(crate) fn choose(self, option: usize, tuning: &mut Tuning) {
        let Some(&chosen) = Listing::ALL.get(option) else {
            return;
        };
        match self {
            Self::Skills => tuning.skills = chosen,
            Self::Agents => tuning.agents = chosen,
        }
    }

    pub(crate) fn option_name(option: usize, translator: &impl Translator) -> String {
        Listing::ALL
            .get(option)
            .map_or_default(|listing| translator.translate(listing.text()).into_owned())
    }

    const fn of(self, tuning: &Tuning) -> Listing {
        match self {
            Self::Skills => tuning.skills,
            Self::Agents => tuning.agents,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/settings/catalog/listing.rs"]
mod tests;
