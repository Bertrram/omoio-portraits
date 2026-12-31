//! The trinkets and Legendary Treasures of a copy of a game, written as
//! `trinkets.json` and `treasures.json` with a picture of each beside them,
//! `trinkets/<id>.png` and `treasures/<id>.png`. The README says what is in
//! the files. Trap Team's and Giants' are read here, and those of the later
//! games in `treasures`.
//!
//! Trap Team calls its trinkets baubles. Their names are a set of its
//! `permanent/global.bld`, as the hats' are, and a trinket's number is its
//! place in it. Its model is in `outfit/bauble_<place>.bld`, by the actor
//! `Bauble_<place>`. A Legendary Treasure is one to a level and has the
//! level's number, 300 to 327. Its name, the text `Legendary_Loot_<level>`,
//! and its model, by the actor of the same name, are both in
//! `item/levelcollectablestream_lt_<level>.bld`.
//!
//! The treasures of Giants are 16 parts for the ship: engines, mastheads,
//! paint and roofs, four of each, numbered in that order from 0. Their names
//! are a set in the script of the ship, where the one the ship starts with
//! comes before each four. The model is in `level/ship_part_<number>.bld`,
//! by the actor `ShipPart_<number>`. The files after 15 are those the ship
//! starts with.
//!
//! Both games name their levels in a set of `permanent/global.bld`, and
//! another has the levels' files in the same places, `Level_<number>...`.
//! All of this was worked out from the PS3 games' files, 30 and 31 December
//! 2026.

use crate::copy::Copy;
use crate::hat_pictures::{giants_model, trap_team_model, write_into, NOTHING_SHOWN};
use crate::hats::{self, set_texts, words, Bonus};
use crate::igz::Objects;
use crate::output::Output;
use crate::pak;
use crate::render::{draw, Part};
use crate::upgrades::{by_path, entry, quoted, SCRIPT, TEXT};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Mutex;

/// The format of both files. A change an older reader of them would get
/// wrong gives them the next number.
const VERSION: u32 = 1;
pub const TRINKETS: &str = "trinkets";
pub const TREASURES: &str = "treasures";
const NOT_READ: &str = "Its model doesn't read.";
const NONE_READ: &str = "None of their models read.";

const TRINKET_NAMES: &str = "BaublesUI_Names";
const TRINKET_FILES: &str = "outfit/bauble_";
const TREASURE_FILES: &str = "item/levelcollectablestream_lt_";
const FILE_END: &str = ".bld";
const LEVEL_NAMES: &str = "Level_AdventureTitles";
const LEVEL_FILES: &str = "Level_Loads";

const SHIP: &str = "level/level_hub_2_stage_1.bld";
const SHIP_NAMES: &str = "LegendaryTreasure_Names";
const SHIP_FILES: &str = "level/ship_part_";
/// The level each part of the ship is found in, by the part's number: the
/// order in which the start-up script lists the levels.
const SHIP_LEVELS: [u32; 16] = [203, 215, 207, 210, 202, 211, 205, 200, 213, 208, 209, 206, 214, 204, 212, 201];
/// How many of a kind of part there are besides the one the ship starts with.
const OF_A_KIND: u32 = 4;

/// A trinket or treasure as the files have it. All but the number and the
/// name may be left out.
#[derive(Default, Debug, PartialEq)]
pub struct Find {
    pub id: u32,
    pub name: String,
    /// The level it is in, by the game's own name for it.
    pub level: Option<String>,
    /// The game's own sentence on where it is found.
    pub place: Option<String>,
    pub adds: Vec<Bonus>,
    /// What it costs, and the Portal Master rank it takes, for what is sold.
    pub price: Option<u32>,
    pub rank: Option<u32>,
}

impl Find {
    fn line(&self) -> String {
        let mut line = format!("{{\"id\":{},\"name\":{}", self.id, quoted(&self.name));
        for (field, text) in [("level", &self.level), ("where", &self.place)] {
            if let Some(text) = text {
                line += &format!(",\"{field}\":{}", quoted(text));
            }
        }
        if !self.adds.is_empty() {
            let adds: Vec<String> = self.adds.iter().map(|(stat, amount)| format!("{{\"stat\":\"{stat}\",\"amount\":{amount}}}")).collect();
            line += &format!(",\"adds\":[{}]", adds.join(","));
        }
        for (field, number) in [("price", self.price), ("rank", self.rank)] {
            if let Some(number) = number {
                line += &format!(",\"{field}\":{number}");
            }
        }
        line + "}"
    }
}

/// The trinkets or the treasures of a copy, and where their models are.
struct Kind {
    called: &'static str,
    language: &'static str,
    finds: Vec<Find>,
    /// The file with each one's model, for those that have one.
    models: Vec<(u32, usize)>,
    model: fn(&[u8], u32) -> Option<Vec<Part>>,
}

/// Everything a copy of Trap Team or Giants has on these, ready to be
/// written. What doesn't read isn't in it.
pub struct Finds {
    copy: Copy,
    kinds: Vec<Kind>,
}

impl Finds {
    /// Trap Team's trinkets and treasures, their names in `language` or in
    /// English when the game doesn't have it.
    pub fn trap_team(path: &Path, language: Option<&str>) -> Option<Self> {
        let mut copy = Copy::open(path).ok()?;
        let files = by_path(&copy, hats::TRAP_TEAM.root);
        let (named, levels) = files
            .get(hats::NAMES)
            .and_then(|&file| {
                let archive = copy.whole(file).ok()?;
                with_words(&archive, language, |language, script, words| {
                    let names = set_texts(script, words, TRINKET_NAMES).map(|names| (language, names));
                    Some((names, levels(script, words)))
                })
            })
            .unwrap_or_default();
        let mut kinds = Vec::new();
        if let Some((language, names)) = named {
            let finds = names.iter().enumerate().filter_map(|(place, name)| Find::named(place as u32, name)).collect();
            kinds.push(Kind::new(TRINKETS, language, finds, numbered(&files, TRINKET_FILES), |script, place| trap_team_model(script, &format!("Bauble_{place:03}"), true)));
        }
        let treasures = numbered(&files, TREASURE_FILES);
        let mut written_in = None;
        let mut finds = Vec::new();
        for (&level, &file) in &treasures {
            let Some((language, name)) = copy.whole(file).ok().and_then(|archive| treasure_name(&archive, level, language)) else {
                continue;
            };
            written_in.get_or_insert(language);
            finds.extend(Find::named(level, &name).map(|find| Find { level: levels.get(&level).cloned(), ..find }));
        }
        if let Some(language) = written_in {
            kinds.push(Kind::new(TREASURES, language, finds, treasures, |script, level| trap_team_model(script, &treasure_actor(level), false)));
        }
        Some(Finds { copy, kinds })
    }

    /// The same for the parts of Giants' ship. The game has no trinkets.
    pub fn giants(path: &Path, language: Option<&str>) -> Option<Self> {
        let mut copy = Copy::open(path).ok()?;
        let files = by_path(&copy, hats::GIANTS.root);
        let mut whole = |path: &str| copy.whole(*files.get(path)?).ok();
        let (language, names) = with_words(&whole(SHIP)?, language, |language, script, words| Some((language, set_texts(script, words, SHIP_NAMES)?)))?;
        let levels = whole(hats::NAMES).and_then(|archive| with_words(&archive, Some(language), |_, script, words| Some(levels(script, words)))).unwrap_or_default();
        let finds = (0..).zip(SHIP_LEVELS).filter_map(|(part, level)| {
            let name = names.get((part + part / OF_A_KIND + 1) as usize)?;
            Some(Find { level: levels.get(&level).cloned(), ..Find::named(part, name)? })
        });
        let kind = Kind::new(TREASURES, language, finds.collect(), numbered(&files, SHIP_FILES), |script, part| giants_model(script, &format!("ShipPart_{part:03}")));
        Some(Finds { copy, kinds: vec![kind] })
    }

    /// How many there are to draw, for the progress.
    pub fn count(&self) -> usize {
        self.kinds.iter().map(|kind| kind.models.len()).sum()
    }

    /// Writes the lists and the pictures, telling `done` as each picture is
    /// finished. A model that doesn't read is passed over. Only a folder that
    /// can't be written to is an error.
    pub fn write(self, out: &mut Output, done: &(dyn Fn() + Sync)) -> Result<(), String> {
        let copy = Mutex::new(self.copy);
        for kind in self.kinds.iter().filter(|kind| !kind.finds.is_empty()) {
            let models: Vec<_> = kind.models.iter().map(|&(id, file)| (id, (id, file))).collect();
            let picture = |&(id, file): &(u32, usize)| {
                let archive = copy.lock().map_err(|_| NOT_READ)?.whole(file)?;
                let parts = entry(&pak::open(&archive)?, SCRIPT).and_then(|script| (kind.model)(&script, id)).ok_or(NOT_READ)?;
                draw(&parts).ok_or_else(|| NOTHING_SHOWN.to_string())
            };
            write_into(kind.called, NONE_READ, &models, picture, out, done)?;
            write_list(out, kind.called, kind.language, &kind.finds)?;
        }
        Ok(())
    }
}

impl Kind {
    /// Only what has a name is drawn.
    fn new(called: &'static str, language: &'static str, finds: Vec<Find>, files: BTreeMap<u32, usize>, model: fn(&[u8], u32) -> Option<Vec<Part>>) -> Self {
        let models = finds.iter().filter_map(|find| Some((find.id, *files.get(&find.id)?))).collect();
        Kind { called, language, finds, models, model }
    }
}

impl Find {
    /// One with only its number and its name, or none without a name.
    pub fn named(id: u32, name: &str) -> Option<Self> {
        let name = name.trim();
        (!name.is_empty()).then(|| Find { id, name: name.to_string(), ..Find::default() })
    }
}

/// The files called `start` and a number, by the number.
fn numbered(files: &HashMap<String, usize>, start: &str) -> BTreeMap<u32, usize> {
    files.iter().filter_map(|(path, &file)| Some((path.strip_prefix(start)?.strip_suffix(FILE_END)?.parse().ok()?, file))).collect()
}

/// What `read` makes of an archive's script and its texts, given with the
/// language they are in.
fn with_words<T>(archive: &[u8], language: Option<&str>, read: impl FnOnce(&'static str, &Objects, &HashMap<usize, String>) -> Option<T>) -> Option<T> {
    let pak = pak::open(archive).ok()?;
    let script = entry(&pak, SCRIPT)?;
    let script = Objects::scripts(&script)?;
    let (language, words) = words(&pak, &script, language)?;
    read(language, &script, &words)
}

/// The levels' names by their numbers.
fn levels(script: &Objects, words: &HashMap<usize, String>) -> BTreeMap<u32, String> {
    let set = |named: &str| set_texts(script, words, named).unwrap_or_default();
    let number = |file: &str| file.split('_').nth(1)?.parse().ok();
    let named = set(LEVEL_FILES).into_iter().zip(set(LEVEL_NAMES));
    named.filter_map(|(file, name)| Some((number(&file)?, name.trim().to_string())).filter(|(_, name)| !name.is_empty())).collect()
}

fn treasure_actor(level: u32) -> String {
    format!("Legendary_Loot_{level}")
}

fn treasure_name(archive: &[u8], level: u32, language: Option<&str>) -> Option<(&'static str, String)> {
    with_words(archive, language, |language, script, words| {
        let named = script.of_kind(TEXT).find(|&text| script.name(text) == Some(&treasure_actor(level)))?;
        Some((language, words.get(&named)?.clone()))
    })
}

/// Writes the list as `<kind>.json`, `kind` being `TRINKETS` or `TREASURES`.
/// The pictures go through `hat_pictures::write_into` with the same `kind`.
pub fn write_list(out: &Output, kind: &str, language: &str, finds: &[Find]) -> Result<(), String> {
    let lines: Vec<String> = finds.iter().map(Find::line).collect();
    let list = format!("{{\"version\":{VERSION},\"language\":{},\"{kind}\":[\n{}\n]}}\n", quoted(language), lines.join(",\n"));
    std::fs::write(out.folder().join(format!("{kind}.json")), list).map_err(|_| format!("Couldn't write the {kind} into the folder."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hat_pictures::tests::{add_actor, colour_of, thing, BLUE, GREEN, RED};
    use crate::pak::tests::build_trap_team;
    use crate::upgrades::tests::{language, put, temporary, Build};
    use crate::upgrades::{SET, SET_LIST};
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// An archive with a script, and the texts that belong to it.
    fn archive(version: u32, script: &[u8], texts: &[&str]) -> Vec<u8> {
        let texts: Vec<String> = texts.iter().map(|text| text.to_string()).collect();
        let danish: Vec<String> = texts.iter().map(|text| text.replace("The ", "Den ")).collect();
        build_trap_team(&[("level.bld", script), ("ENGLISH.pak", &language(version, &texts)), ("DANISH.pak", &language(version, &danish))])
    }

    /// An archive with these sets of texts.
    fn sets(version: u32, sets: &[(&str, &[&str])]) -> Vec<u8> {
        let mut build = Build::new(version);
        for (name, texts) in sets {
            let texts: Vec<u32> = texts.iter().map(|_| build.add(TEXT, "a text", &[])).collect();
            let list = build.list("ScriptSetList", &texts);
            build.add(SET, name, &[(SET_LIST, list)]);
        }
        archive(version, &build.finish(), &sets.iter().flat_map(|(_, texts)| texts.iter().copied()).collect::<Vec<_>>())
    }

    /// A trinket's file, with actors of these names, bodies and colours.
    fn trinket(actors: &[(&str, &str, u16)]) -> Vec<u8> {
        let mut build = Build::new(8);
        for (actor, body, colour) in actors {
            add_actor(&mut build, actor, body, *colour);
        }
        build_trap_team(&[("level.bld", &build.finish())])
    }

    /// A treasure's file: its model, a light with one of its own, and its
    /// name after another text.
    fn treasure(level: u32, name: &str) -> Vec<u8> {
        let mut build = Build::new(8);
        add_actor(&mut build, "a glow", "a glow", RED);
        add_actor(&mut build, &treasure_actor(level), "a treasure", GREEN);
        build.add(TEXT, "a text", &[]);
        build.add(TEXT, &treasure_actor(level), &[]);
        // A made-up texture counts as a text too, so the two get one each.
        archive(8, &build.finish(), &["", "", "another", name])
    }

    fn list(folder: &Path, kind: &str) -> Option<String> {
        std::fs::read_to_string(folder.join(format!("{kind}.json"))).ok()
    }

    fn write(finds: Option<Finds>, folder: &Path) -> Vec<String> {
        let (mut out, done) = (Output::new(folder), AtomicUsize::new(0));
        let finds = finds.unwrap();
        let count = finds.count();
        finds.write(&mut out, &|| _ = done.fetch_add(1, Ordering::Relaxed)).unwrap();
        assert_eq!(done.into_inner(), count);
        out.skipped().map(|(name, _)| name.to_string()).collect()
    }

    fn trap_team_files() -> Vec<(&'static str, Vec<u8>)> {
        let whole = trinket(&[("Bauble_004", "a.ma", RED)]);
        vec![
            (
                "permanent/global.bld",
                sets(
                    8,
                    &[
                        (TRINKET_NAMES, &["The tie", "The daisy", "", "The clock\n", "The horn", "The \"pin\""]),
                        (LEVEL_NAMES, &["The second", "The first\n", ""]),
                        (LEVEL_FILES, &["Level_314_Tutorial_2", "Level_300", "Level_301_The_Machine"]),
                    ],
                ),
            ),
            ("outfit/bauble_000.bld", trinket(&[("_Register_Bauble_000", "a/inviso.ma", RED), ("Bauble_000", "a.ma", BLUE)])),
            // Its own model isn't seen, and the one hung on it is.
            ("outfit/bauble_001.bld", trinket(&[("Bauble_001", "a/inviso.ma", RED), ("Bauble_01_Daisy", "b.ma", GREEN)])),
            // One without a name, another one's model, and a cut-off file.
            ("outfit/bauble_002.bld", trinket(&[("Bauble_002", "a.ma", RED)])),
            ("outfit/bauble_003.bld", trinket(&[("Bauble_001", "a.ma", RED)])),
            ("outfit/bauble_004.bld", whole[..whole.len() / 2].to_vec()),
            ("item/levelcollectablestream_lt_300.bld", treasure(300, "The egg\n\n\n")),
            ("item/levelcollectablestream_lt_301.bld", treasure(301, "The robot")),
            ("item/levelcollectablestream_lt_302.bld", b"not an archive".to_vec()),
        ]
    }

    #[test]
    fn trap_teams_trinkets_and_treasures_are_written() {
        let game = temporary("finds-trap-team");
        // The PS3's folder, and the Wii U's.
        for root in ["PS3_GAME/USRDIR", "content"] {
            let game = game.join(root.split('/').next().unwrap());
            put(&game.join(root), &trap_team_files());
            let finds = Finds::trap_team(&game, Some("da"));
            assert_eq!(finds.as_ref().map(Finds::count), Some(4 + 2));
            assert_eq!(write(finds, &game), ["trinkets/3", "trinkets/4"]);
            // The last has no file, and is in the list all the same.
            assert_eq!(
                list(&game, TRINKETS).unwrap(),
                r#"{"version":1,"language":"da","trinkets":[
{"id":0,"name":"Den tie"},
{"id":1,"name":"Den daisy"},
{"id":3,"name":"Den clock"},
{"id":4,"name":"Den horn"},
{"id":5,"name":"Den \"pin\""}
]}
"#
            );
            assert_eq!(
                list(&game, TREASURES).unwrap(),
                r#"{"version":1,"language":"da","treasures":[
{"id":300,"name":"Den egg","level":"Den first"},
{"id":301,"name":"Den robot"}
]}
"#
            );
            let colours = ["trinkets/0", "trinkets/1", "trinkets/2", "treasures/300", "treasures/301"].map(|name| colour_of(&game.join(format!("{name}.png"))));
            assert_eq!(colours, [Some(BLUE), Some(GREEN), None, Some(GREEN), Some(GREEN)]);
        }
        std::fs::remove_dir_all(game).unwrap();
    }

    #[test]
    fn what_is_missing_or_damaged_leaves_the_rest() {
        let game = temporary("finds-part");
        let files: Vec<_> = trap_team_files().into_iter().filter(|(path, _)| !path.starts_with("permanent")).collect();
        put(&game.join("content"), &files);
        // No names of trinkets or levels, but the treasures have their own.
        assert_eq!(write(Finds::trap_team(&game, None), &game), [""; 0]);
        assert_eq!(list(&game, TRINKETS), None);
        assert!(!list(&game, TREASURES).unwrap().contains("level"));
        std::fs::remove_dir_all(&game).unwrap();
        put(&game.join("content"), &[("permanent/other.bld", Vec::new())]);
        assert_eq!(write(Finds::trap_team(&game, None), &game), [""; 0]);
        assert!(list(&game, TREASURES).is_none() && !game.join(TREASURES).exists());
        assert!(Finds::giants(&game, None).is_none());
        std::fs::remove_dir_all(game).unwrap();
    }

    #[test]
    fn a_file_cut_off_anywhere_is_no_crash() {
        let mut build = Build::new(8);
        add_actor(&mut build, "Bauble_001", "a.ma", RED);
        add_actor(&mut build, "a hand", "b.ma", GREEN);
        let script = build.finish();
        assert_eq!(trap_team_model(&script, "Bauble_001", true).unwrap().len(), 2);
        assert_eq!(trap_team_model(&script, "Bauble_001", false).unwrap().len(), 1);
        assert!(trap_team_model(&script, "Bauble_002", true).is_none());
        let ship = thing(6, "ShipPart_001", RED);
        assert_eq!(giants_model(&ship, "ShipPart_001").unwrap().len(), 1);
        for length in (0..script.len()).step_by(3) {
            trap_team_model(&script[..length], "Bauble_001", true);
        }
        for length in (0..ship.len()).step_by(3) {
            giants_model(&ship[..length], "ShipPart_001");
        }
        let archive = treasure(300, "The egg");
        for length in 0..archive.len() {
            treasure_name(&archive[..length], 300, None);
        }
    }

    #[test]
    fn giants_treasures_are_its_ships_parts() {
        let game = temporary("finds-giants");
        let names: Vec<String> = (0..20).map(|at| if at % 5 == 0 { "The standard one".to_string() } else { format!("The part {at}") }).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let part = |place: u32, colour| build_trap_team(&[("level.bld", &thing(6, &format!("ShipPart_{place:03}"), colour))]);
        put(
            &game.join("PS3_GAME/USRDIR"),
            &[
                (SHIP, sets(6, &[(SHIP_NAMES, &names)])),
                ("permanent/global.bld", sets(6, &[(LEVEL_NAMES, &["The rig", "The troll home", "The giants"]), (LEVEL_FILES, &["Level_203_The_Machine", "Level_206", "Level_213_Tutotial"])])),
                ("level/ship_part_000.bld", part(0, RED)),
                ("level/ship_part_004.bld", part(4, BLUE)),
                ("level/ship_part_005.bld", part(4, BLUE)),
                // One the ship starts with.
                ("level/ship_part_016.bld", part(16, RED)),
            ],
        );
        let finds = Finds::giants(&game, None);
        assert_eq!(finds.as_ref().map(Finds::count), Some(3));
        assert_eq!(write(finds, &game), ["treasures/5"]);
        let list = list(&game, TREASURES).unwrap();
        assert_eq!(list.lines().count(), 16 + 2);
        for line in [
            r#"{"id":0,"name":"The part 1","level":"The rig"},"#,
            r#"{"id":3,"name":"The part 4"},"#,
            r#"{"id":4,"name":"The part 6"},"#,
            // The two an actor's own number has the wrong way round.
            r#"{"id":8,"name":"The part 11","level":"The giants"},"#,
            r#"{"id":11,"name":"The part 14","level":"The troll home"},"#,
            r#"{"id":15,"name":"The part 19"}"#,
        ] {
            assert!(list.lines().any(|own| own == line), "{line} in {list}");
        }
        assert_eq!([0, 4, 5, 16].map(|part| colour_of(&game.join(format!("treasures/{part}.png")))), [Some(RED), Some(BLUE), None, None]);
        std::fs::remove_dir_all(game).unwrap();
    }

    #[test]
    fn a_list_has_only_what_is_known() {
        let folder = temporary("finds-list");
        std::fs::create_dir_all(&folder).unwrap();
        let bare = Find { id: 0, name: "A \"thing\"".into(), ..Find::default() };
        let full = Find { id: 314, name: "B".into(), level: Some("L".into()), place: Some("W".into()), adds: vec![("luck", 15)], price: Some(900), rank: Some(37) };
        write_list(&Output::new(&folder), TREASURES, "en", &[bare, full]).unwrap();
        assert_eq!(
            std::fs::read_to_string(folder.join("treasures.json")).unwrap(),
            r#"{"version":1,"language":"en","treasures":[
{"id":0,"name":"A \"thing\""},
{"id":314,"name":"B","level":"L","where":"W","adds":[{"stat":"luck","amount":15}],"price":900,"rank":37}
]}
"#
        );
        std::fs::remove_dir_all(folder).unwrap();
    }
}
