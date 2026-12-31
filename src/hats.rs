//! What each hat does for the Skylander wearing it, as the game keeps it:
//! the hat's number, its name and what it adds. Written as `hats.json`
//! beside the figures' pictures; the README says what is in the file. Read
//! from Spyro's Adventure on the Wii, Giants on the PS3 and Trap Team.
//!
//! The bonuses are numbers in the game's start-up script (`Game::setup`),
//! not the lines of text its shop shows, so no translation can change which
//! stat is which. The script calls the macro "Game - Add Hat Buff" once for
//! each hat, and its list of operations, an `OpCodeList`, has each call as an
//! `OpUseMacro` with its parameters after it: the hat, "crit", "armor",
//! "speed" and "elemental power". A parameter the call leaves alone is the
//! macro's own, which is 0. The hat is a place in the set `HatsUI_Names` of
//! `permanent/global.bld`, whose members are the hats' names.
//!
//! The game adds a speed as it is and any other bonus two and a half times
//! over, without the fraction ("System - Get/Set Hat Buff Vals" in
//! `global.bld`). All of this was worked out from the games' files, 30
//! December 2026. The shop's own lines (`Hat_Desc_...` in
//! `misc/storeitem_hat_...bld`) say the same for 47 of the 52 hats sold in
//! Giants and 62 of the 72 in Trap Team. For the others the script is
//! followed, as it is what the game adds up: where the shop says the Pirate
//! Hat, the Royal Crown, the Santa Hat and the Pumpkin Hat give armor for
//! critical hits or the other way round, SuperCheats' list of Trap Team's
//! hats has them as the script does (read the same day).

use crate::copy::Copy;
use crate::hat_pictures;
use crate::igz::Objects;
use crate::output::Output;
use crate::pak;
use crate::upgrades::{by_path, entry, quoted, texts, ENGLISH, LANGUAGES, PARAMETER, PARAMETER_MACRO, PARAMETER_NAME, PARAMETER_VALUE, SCRIPT, SET, SET_LIST, TEXT};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// The format of `hats.json`. A change an older reader of it would get wrong
/// gives it the next number.
const VERSION: u32 = 1;
const FILE: &str = "hats.json";
/// What went wrong when it couldn't be written.
const NOT_WRITTEN: &str = "Couldn't write the hats into the folder.";

pub const NAMES: &str = "permanent/global.bld";
const NAMES_SET: &str = "HatsUI_Names";
const MACRO: &str = "Game - Add Hat Buff";
const CODE: &str = "OpCodeList";
const USE_MACRO: &str = "OpUseMacro";
const INTERFACE: &str = "OpMacroInterface";
const HAT: &str = "hat";
/// Where the parameter for a member of a set keeps the member's place.
const PARAMETER_PLACE: usize = 0x34;
const VALUE: &str = "ValueRHSVariant";
const VALUE_STACK: usize = 0x08;
/// What a value is worked out from, none for a plain number.
const STACK_COUNT: usize = 0x08;

/// The bonuses, by the macro's names for them and by those in `hats.json`,
/// in the order the games show them.
const STATS: [(&str, &str); 4] = [("crit", "critical"), ("armor", "armor"), ("speed", "speed"), ("elemental power", "elemental")];
/// More than any hat adds, so a number read from the wrong place is told.
const MOST: u32 = 100;

/// What differs between the games.
pub struct Game {
    pub root: &'static str,
    /// The archive with the start-up script.
    setup: &'static str,
    /// Where a plain number is in its stack.
    number: usize,
    /// The place in the set of names from which a hat's place is its number
    /// on a figure. Before it the number is one more. Trap Team's place 96
    /// has no hat, and the names on both sides of it are those of the numbers
    /// 96 and 97 in the public notes Omoio's own list of hats is from.
    own_number_from: u32,
}

pub const SPYROS_ADVENTURE_WII: Game = Game { root: "files/", setup: "misc/init_setup.bld", number: 0x20, own_number_from: u32::MAX };
pub const GIANTS: Game = Game { root: "PS3_GAME/USRDIR/", setup: "character/init_setup.bld", ..SPYROS_ADVENTURE_WII };
pub const TRAP_TEAM: Game = Game { root: "", number: 0x24, own_number_from: 96, ..GIANTS };

impl Game {
    /// The number a figure keeps a hat by, from its place in the set.
    fn number(&self, place: u32) -> u32 {
        if place < self.own_number_from { place + 1 } else { place }
    }
}

/// What a hat adds to each of `STATS`.
type Bonuses = [u32; STATS.len()];

/// Everything a copy of a game has on its hats, ready to be written.
pub struct Hats {
    game: &'static Game,
    pictures: Option<hat_pictures::Hats>,
    read: Option<(&'static str, BTreeMap<u32, (String, Bonuses)>)>,
}

impl Hats {
    /// The hats of a copy of a game, their names in `language` or in English
    /// when the game doesn't have it. One with neither a name nor bonuses
    /// that read is no hat a player can have, a leftover of Giants' such as
    /// its seven without a name, and isn't drawn, unless none read.
    pub fn find(path: &Path, game: &'static Game, language: Option<&str>) -> Self {
        let read = read(path, game, language);
        let mut pictures = hat_pictures::Hats::find(path, game.root);
        if let (Some(pictures), Some((_, hats))) = (&mut pictures, &read) {
            pictures.keep(|place| hats.contains_key(&game.number(place)));
        }
        Hats { game, pictures, read }
    }

    /// How many hats there are to draw, for the progress.
    pub fn count(&self) -> usize {
        self.pictures.as_ref().map_or(0, hat_pictures::Hats::count)
    }

    /// Writes them, telling `done` as each picture is finished, and gives how
    /// many the list has: 0, and no list, for a copy whose hats don't read.
    /// Only a folder that can't be written to is an error.
    pub fn write(self, out: &mut Output, done: &(dyn Fn() + Sync)) -> Result<usize, String> {
        if let Some(pictures) = self.pictures {
            pictures.write(|place| self.game.number(place), out, done)?;
        }
        let Some((language, hats)) = self.read else {
            return Ok(0);
        };
        let lines = hats.iter().map(|(&id, (name, bonuses))| {
            let bonuses: Vec<Bonus> = STATS.iter().zip(bonuses).map(|(&(_, stat), &amount)| (stat, amount)).filter(|&(_, amount)| amount > 0).collect();
            line(id, name, Some(&bonuses), &[], None)
        });
        write_list(out, language, lines)?;
        Ok(hats.len())
    }
}

/// The hats that have both a name and bonuses, by their numbers.
fn read(path: &Path, game: &Game, language: Option<&str>) -> Option<(&'static str, BTreeMap<u32, (String, Bonuses)>)> {
    let mut copy = Copy::open(path).ok()?;
    let files = by_path(&copy, game.root);
    let mut whole = |path: &str| copy.whole(*files.get(path)?).ok();
    let setup = whole(game.setup)?;
    let bonuses = bonuses(&entry(&pak::open(&setup).ok()?, SCRIPT)?, game)?;
    let (language, names) = names(&whole(NAMES)?, language)?;
    let hats: BTreeMap<_, _> = bonuses
        .into_iter()
        .filter_map(|(place, bonuses)| {
            let name = names.get(place as usize)?.trim();
            (!name.is_empty()).then(|| (game.number(place), (name.to_string(), bonuses)))
        })
        .collect();
    (!hats.is_empty()).then_some((language, hats))
}

/// What each hat adds, by its place in the set of names. One with a bonus
/// that doesn't read is left out.
fn bonuses(script: &[u8], game: &Game) -> Option<BTreeMap<u32, Bonuses>> {
    let script = Objects::scripts(script)?;
    let number = |value: usize| {
        let stack = script.object(value, VALUE_STACK).filter(|_| script.kind(value) == Some(VALUE))?;
        script.word(stack, game.number).filter(|_| script.word(stack, STACK_COUNT) == Some(0))
    };
    let mut hats = BTreeMap::new();
    for list in script.of_kind(CODE) {
        let mut operations = script.list(list).unwrap_or_default().into_iter().peekable();
        while let Some(operation) = operations.next() {
            if script.kind(operation) != Some(USE_MACRO) {
                continue;
            }
            operations.next_if(|&next| script.kind(next) == Some(INTERFACE));
            let mut given = BTreeMap::new();
            while let Some(parameter) = operations.next_if(|&next| script.kind(next) == Some(PARAMETER)) {
                if script.object(parameter, PARAMETER_MACRO).and_then(|used| script.name(used)) == Some(MACRO) {
                    given.insert(script.text(parameter, PARAMETER_NAME).unwrap_or_default(), parameter);
                }
            }
            let Some(place) = given.get(HAT).and_then(|&hat| number(script.object(hat, PARAMETER_PLACE)?)) else {
                continue;
            };
            let adds = |(name, stat): (&str, &str)| {
                let kept = number(script.object(*given.get(name)?, PARAMETER_VALUE)?).filter(|&kept| kept <= MOST)?;
                Some(if stat == "speed" { kept } else { kept * 5 / 2 })
            };
            if let [Some(critical), Some(armor), Some(speed), Some(elemental)] = STATS.map(adds) {
                hats.insert(place, [critical, armor, speed, elemental]);
            }
        }
    }
    Some(hats)
}

/// The hats' names in their places, in the language asked for or in English,
/// and which.
fn names(archive: &[u8], language: Option<&str>) -> Option<(&'static str, Vec<String>)> {
    let pak = pak::open(archive).ok()?;
    let script = entry(&pak, SCRIPT)?;
    let script = Objects::scripts(&script)?;
    let (language, words) = words(&pak, &script, language)?;
    Some((language, set_texts(&script, &words, NAMES_SET)?))
}

/// Every text of an archive's script by where its object is, in the language
/// asked for or in English, and which.
pub fn words(pak: &pak::Pak, script: &Objects, language: Option<&str>) -> Option<(&'static str, HashMap<usize, String>)> {
    let mut all: Vec<usize> = script.of_kind(TEXT).collect();
    all.sort_unstable();
    let read = |wanted: &str| {
        let &(code, name) = LANGUAGES.iter().find(|(code, _)| *code == wanted)?;
        let texts = texts(&entry(pak, &format!("{name}.pak"))?).filter(|texts| texts.len() == all.len())?;
        Some((code, all.iter().copied().zip(texts).collect()))
    };
    language.and_then(read).or_else(|| read(ENGLISH))
}

/// The texts of the set called `named`, in their places.
pub fn set_texts(script: &Objects, words: &HashMap<usize, String>, named: &str) -> Option<Vec<String>> {
    let set = script.of_kind(SET).find(|&set| script.name(set) == Some(named))?;
    script.list(script.object(set, SET_LIST)?)?.iter().map(|text| words.get(text).cloned()).collect()
}

/// A stat as `hats.json` names it, and what a hat adds to it.
pub type Bonus = (&'static str, u32);

/// A hat's line in `hats.json`: what it adds to the four stats every game
/// has, `None` for a hat that adds only to others, to those others, and the
/// game's own sentence on where it is found, for a game that has one.
pub fn line(id: u32, name: &str, bonuses: Option<&[Bonus]>, more: &[Bonus], place: Option<&str>) -> String {
    let list = |field: &str, bonuses: &[Bonus]| {
        let bonuses: Vec<String> = bonuses.iter().map(|(stat, amount)| format!("{{\"stat\":\"{stat}\",\"amount\":{amount}}}")).collect();
        format!(",\"{field}\":[{}]", bonuses.join(","))
    };
    let bonuses = bonuses.map_or(String::new(), |bonuses| list("bonuses", bonuses));
    let more = if more.is_empty() { String::new() } else { list("more", more) };
    let place = place.map_or(String::new(), |place| format!(",\"where\":{}", quoted(place)));
    format!("{{\"id\":{id},\"name\":{}{bonuses}{more}{place}}}", quoted(name))
}

/// Writes the hats' lines as `hats.json`.
pub fn write_list(out: &Output, language: &str, lines: impl Iterator<Item = String>) -> Result<(), String> {
    let lines: Vec<String> = lines.collect();
    let list = format!("{{\"version\":{VERSION},\"language\":{},\"hats\":[\n{}\n]}}\n", quoted(language), lines.join(",\n"));
    std::fs::write(out.folder().join(FILE), list).map_err(|_| NOT_WRITTEN.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pak::tests::{build_trap_team, build_wii};
    use crate::upgrades::tests::{language, put, temporary, Build};

    fn write(path: &Path, game: &'static Game, out: &mut Output, language: Option<&str>) -> Result<usize, String> {
        Hats::find(path, game, language).write(out, &|| ())
    }

    /// A start-up script with a call for each hat: its place, and the
    /// bonuses the call gives itself, by where they are in `STATS`.
    fn setup(version: u32, game: &Game, calls: &[(u32, &[(usize, u32)])]) -> Vec<u8> {
        let mut build = Build::new(version);
        let used = build.add("OpDefineMacro", MACRO, &[]);
        let other = build.add("OpDefineMacro", "Another macro", &[]);
        let call = build.add(USE_MACRO, "use macro", &[]);
        let interface = build.add(INTERFACE, "INTERFACE", &[]);
        let end = build.add("OpFlowMacro", "flow macro", &[]);
        let mut parameter = |used: u32, name: &str, field: usize, number: u32| {
            let stack = build.add("RHSValueStack", "", &[(game.number, number)]);
            let value = build.add(VALUE, "", &[(VALUE_STACK, stack)]);
            let name = build.string(name);
            build.add(PARAMETER, "parameter", &[(PARAMETER_NAME, name), (field, value), (PARAMETER_MACRO, used)])
        };
        let own: Vec<u32> = STATS.iter().map(|(name, _)| parameter(used, name, PARAMETER_VALUE, 0)).collect();
        let mut code = vec![call, interface, parameter(other, HAT, PARAMETER_PLACE, 1), end];
        for (place, given) in calls {
            code.extend([call, interface, parameter(used, HAT, PARAMETER_PLACE, *place)]);
            for (at, (name, _)) in STATS.iter().enumerate() {
                code.push(given.iter().find(|(stat, _)| *stat == at).map_or(own[at], |&(_, number)| parameter(used, name, PARAMETER_VALUE, number)));
            }
            code.push(end);
        }
        build.list(CODE, &code);
        build.finish()
    }

    /// The script with the set of names, whose texts come after another one.
    fn named(version: u32, count: usize) -> Vec<u8> {
        let mut build = Build::new(version);
        build.add(TEXT, "a text", &[]);
        let texts: Vec<u32> = (0..count).map(|_| build.add(TEXT, "a name", &[])).collect();
        let list = build.list("ScriptSetList", &texts);
        build.add(SET, NAMES_SET, &[(SET_LIST, list)]);
        build.finish()
    }

    fn words(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    #[test]
    fn a_hats_bonuses_are_read_from_the_calls() {
        for (version, game) in [(5, &SPYROS_ADVENTURE_WII), (6, &GIANTS), (8, &TRAP_TEAM)] {
            let script = setup(version, game, &[(0, &[(3, 6)]), (2, &[(0, 3), (1, 5), (2, 9)]), (3, &[]), (4, &[(1, 4000)])]);
            let read = bonuses(&script, game).unwrap();
            // The fifth has a number no hat could have.
            assert_eq!(read, BTreeMap::from([(0, [0, 0, 0, 15]), (2, [7, 12, 9, 0]), (3, [0; 4])]), "version {version}");
        }
        assert_eq!(bonuses(b"not a script", &GIANTS), None);
    }

    #[test]
    fn trap_teams_hats_are_written_in_the_language_asked_for() {
        let game = temporary("hats-trap-team");
        let names: Vec<String> = (0..50).map(|at| if at == 3 { String::new() } else { format!("Hat \"{at}\"\n") }).collect();
        let english = [words(&["other"]), names].concat();
        let danish: Vec<String> = english.iter().map(|text| text.replace("Hat", "Hue")).collect();
        let global = build_trap_team(&[
            ("level.bld", &named(8, 50)),
            ("ENGLISH.pak", &language(8, &english)),
            ("DANISH.pak", &language(8, &danish)),
            // A text short, so the places don't fit.
            ("GERMAN.pak", &language(8, &english[1..])),
        ]);
        // The fourth has no name and the last none of the names.
        let script = setup(8, &TRAP_TEAM, &[(0, &[(3, 6)]), (1, &[]), (3, &[(0, 1)]), (49, &[(2, 1)]), (60, &[(2, 1)])]);
        let files = [("character/init_setup.bld", build_trap_team(&[("level.bld", &script)])), ("permanent/global.bld", global)];
        // The PS3's folder, and the Wii U's.
        for root in ["PS3_GAME/USRDIR", "content"] {
            let game = game.join(root.split('/').next().unwrap());
            put(&game.join(root), &files);
            assert_eq!(write(&game, &TRAP_TEAM, &mut Output::new(&game), Some("da")), Ok(3));
            assert_eq!(
                std::fs::read_to_string(game.join(FILE)).unwrap(),
                r#"{"version":1,"language":"da","hats":[
{"id":1,"name":"Hue \"0\"","bonuses":[{"stat":"elemental","amount":15}]},
{"id":2,"name":"Hue \"1\"","bonuses":[]},
{"id":50,"name":"Hue \"49\"","bonuses":[{"stat":"speed","amount":1}]}
]}
"#
            );
            for asked in [Some("de"), Some("xx"), None] {
                assert_eq!(read(&game, &TRAP_TEAM, asked).unwrap().0, "en");
            }
        }
        std::fs::remove_dir_all(game).unwrap();
    }

    #[test]
    fn a_hats_number_is_its_place_from_97_on_in_trap_team() {
        // Enough places for the split, in a made-up game that has it early.
        let split = Game { own_number_from: 2, ..TRAP_TEAM };
        let game = temporary("hats-split");
        let global = build_trap_team(&[("level.bld", &named(8, 5)), ("ENGLISH.pak", &language(8, &words(&["", "a", "b", "", "d", "e"])))]);
        let script = setup(8, &split, &[(0, &[]), (1, &[]), (2, &[]), (3, &[]), (4, &[])]);
        put(&game.join("content"), &[("character/init_setup.bld", build_trap_team(&[("level.bld", &script)])), ("permanent/global.bld", global)]);
        let (_, hats) = read(&game, &split, None).unwrap();
        let hats: Vec<(u32, &str)> = hats.iter().map(|(id, (name, _))| (*id, name.as_str())).collect();
        assert_eq!(hats, [(1, "a"), (2, "b"), (3, "d"), (4, "e")]);
        std::fs::remove_dir_all(game).unwrap();
    }

    #[test]
    fn a_copy_whose_hats_dont_read_has_none() {
        let game = temporary("hats-none");
        let script = setup(5, &SPYROS_ADVENTURE_WII, &[(0, &[(0, 2)])]);
        let global = build_wii(&[("level.bld", &named(5, 1))], ("ENGLISH.pak", &language(5, &words(&["other", "A hat\n"]))));
        put(&game.join("DATA/files"), &[("permanent/global.bld", global)]);
        // A copy Omoio made for an older version of this program.
        assert_eq!(write(&game, &SPYROS_ADVENTURE_WII, &mut Output::new(&game), None), Ok(0));
        put(&game.join("DATA/files"), &[("misc/Init_Setup.bld", b"IGA\x1a".to_vec())]);
        assert_eq!(write(&game, &SPYROS_ADVENTURE_WII, &mut Output::new(&game), None), Ok(0));
        assert!(!game.join(FILE).exists());
        put(&game.join("DATA/files"), &[("misc/Init_Setup.bld", build_wii(&[("level.bld", &script)], ("ENGLISH.pak", b"words")))]);
        assert_eq!(write(&game, &SPYROS_ADVENTURE_WII, &mut Output::new(&game), None), Ok(1));
        std::fs::remove_dir_all(game).unwrap();
    }
}
