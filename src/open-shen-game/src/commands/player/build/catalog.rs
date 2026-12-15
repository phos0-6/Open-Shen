//! The `build` command's artifact builds, read from `builds.toml`.

use std::sync::LazyLock;

use open_shen_types::ItemId;
use serde::Deserialize;

static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    toml::from_str(include_str!("builds.toml")).expect("builds.toml parses, as its test checks")
});

pub(super) fn catalog() -> &'static Catalog {
    &CATALOG
}

#[derive(Debug, Deserialize)]
pub(super) struct Catalog {
    #[serde(rename = "character")]
    characters: Vec<Character>,
}

impl Catalog {
    /// The character one of whose `avatars` is the icon name, in any case.
    pub(super) fn character(&self, icon: &str) -> Option<&Character> {
        self.characters.iter().find(|character| {
            character
                .avatars
                .iter()
                .any(|avatar| avatar.eq_ignore_ascii_case(icon))
        })
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct Character {
    pub(super) name: String,
    /// Icon names without `UI_AvatarIcon_`: `Qin` for Jean, both Travelers for the Traveler.
    avatars: Vec<String>,
    #[serde(rename = "build")]
    builds: Vec<Build>,
}

impl Character {
    pub(super) fn build(&self, name: &str) -> Option<&Build> {
        self.builds
            .iter()
            .find(|build| build.name.eq_ignore_ascii_case(name))
    }

    pub(super) fn build_names(&self) -> Vec<&str> {
        self.builds
            .iter()
            .map(|build| build.name.as_str())
            .collect()
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct Build {
    pub(super) name: String,
    /// The build's heading in the source document.
    pub(super) title: String,
    pub(super) relics: Vec<Relic>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub(super) struct Relic {
    pub(super) item: ItemId,
    /// As shown in game: 20 is +20.
    pub(super) level: u32,
    pub(super) main_prop: u32,
    /// One affix id per roll, each sub stat once before its extra rolls.
    pub(super) append_props: Vec<u32>,
}

impl TryFrom<String> for Relic {
    type Error = String;

    /// `80544 lv20 15001 501064,2 501204`: item, level, main prop, then affixes and their rolls.
    fn try_from(line: String) -> Result<Self, String> {
        let malformed =
            || format!("\"{line}\" is not `<item> lv<level> <main prop> <affix>[,<rolls>]...`");
        let number = |word: Option<&str>| word.and_then(|word| word.parse::<u32>().ok());

        let mut words = line.split_whitespace();
        let item = number(words.next()).ok_or_else(malformed)?;
        let level = number(words.next().and_then(|word| word.strip_prefix("lv")));
        let level = level.ok_or_else(malformed)?;
        let main_prop = number(words.next()).ok_or_else(malformed)?;

        let mut affixes = Vec::new();
        for word in words {
            let (affix, rolls) = word.split_once(',').unwrap_or((word, "1"));
            let affix = number(Some(affix)).ok_or_else(malformed)?;
            let rolls = number(Some(rolls)).filter(|rolls| *rolls > 0);
            affixes.push((affix, rolls.ok_or_else(malformed)?));
        }

        let mut append_props: Vec<u32> = affixes.iter().map(|(affix, _)| *affix).collect();
        for (affix, rolls) in affixes {
            append_props.extend(std::iter::repeat_n(affix, rolls as usize - 1));
        }

        Ok(Self { item: ItemId(item), level, main_prop, append_props })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// A flower, a plume, sands, a goblet and a circlet.
    const PIECES: usize = 5;

    fn relic(line: &str) -> Result<Relic, String> {
        Relic::try_from(line.to_owned())
    }

    #[test]
    fn every_embedded_build_parses_with_five_pieces_and_a_unique_name() {
        let mut avatars = BTreeSet::new();
        for character in &catalog().characters {
            let mut names = BTreeSet::new();
            for build in &character.builds {
                assert_eq!(build.relics.len(), PIECES, "{}", build.title);
                assert!(
                    names.insert(build.name.to_ascii_lowercase()),
                    "{}",
                    build.title
                );
            }
            for avatar in &character.avatars {
                let fresh = avatars.insert(avatar.to_ascii_lowercase());
                assert!(fresh, "{avatar} names two characters");
            }
        }
    }

    #[test]
    fn a_line_lists_each_sub_stat_once_before_its_extra_rolls() {
        let parsed = relic("80544 lv20 15001 501064,2 501204 501224,3");
        let expected = Relic {
            item: ItemId(80544),
            level: 20,
            main_prop: 15001,
            append_props: vec![501064, 501204, 501224, 501064, 501224, 501224],
        };

        assert_eq!(parsed, Ok(expected));
    }

    #[test]
    fn a_line_without_its_level_or_with_a_zero_roll_is_refused() {
        for line in [
            "80544 15001 501064",
            "80544 lv20 15001 501064,0",
            "lv20",
            "",
        ] {
            assert!(relic(line).is_err(), "{line}");
        }
    }

    #[test]
    fn characters_and_builds_are_found_in_any_case() {
        let traveler = catalog().character("playergirl").unwrap();
        assert_eq!(
            catalog().character("PlayerBoy").unwrap().name,
            traveler.name
        );
        assert_eq!(traveler.build("ANEMO").unwrap().name, "anemo");
        assert!(catalog().character("Qin").is_some());
        assert!(catalog().character("Nobody").is_none());
    }
}
