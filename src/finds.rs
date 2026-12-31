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
//! comes before each four, and another set in the same places has the
//! pictures the game's own list of them shows. Those are used and not the
//! models, `level/ship_part_<number>.bld`: a paint is only a colour there,
//! and an engine lies in pieces where they go on the ship.
//!
//! Both games name their levels in a set of `permanent/global.bld`, and
//! another has the levels' files in the same places, `Level_<number>...`.
//! All of this was worked out from the PS3 games' files, 30 and 31 December
//! 2026.

use crate::copy::Copy;
use crate::hat_pictures::{shown_in_shop, trap_team_model, write_into, NOTHING_SHOWN};
use crate::hats::{self, set_texts, words, Bonus};
use crate::igz::Objects;
use crate::output::{Output, Shown};
use crate::pak;
use crate::render::{draw, Part};
use crate::upgrades::{self, by_path, entry, quoted, SCRIPT, SET, SET_LIST, TEXT};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Mutex;

/// The format of both files. A change an older reader of them would get
/// wrong gives them the next number.
const VERSION: u32 = 1;
pub const TRINKETS: &str = "trinkets";
pub const TREASURES: &str = "treasures";
const NOT_READ: &str = "Its model doesn't read.";
const NO_PICTURE: &str = "The game has no picture of it.";
const NONE_READ: &str = "None of their pictures read.";
const NO_NAME: &str = "Its file doesn't read.";
const NO_NAMES: &str = "None of their files read.";

const TRINKET_NAMES: &str = "BaublesUI_Names";
const TRINKET_FILES: &str = "outfit/bauble_";
/// The trinket whose script gives it one of five colours each time, Batterson's
/// Bubble. Its model is grey, so it gets the first of them.
const COLOURED: u32 = 1;
/// The trinkets shown with the shop's own picture, on its round ground:
/// Ullysses Uniclops, whose pink isn't among its model's colours, and the
/// Elemental Opal, whose stone is grey until someone wears it. The other two
/// such stones aren't sold, so the game has no picture of them.
const SHOP_FILES: [(u32, &str); 2] = [(8, "misc/storeitem_bauble_008.arc"), (24, "misc/storeitem_bauble_024.arc")];
const VALUE: &str = "RHSValueStack";
const VALUE_COUNT: usize = 0x08;
const VALUE_KIND: usize = 0x20;
const VALUE_NUMBER: usize = 0x24;
const COLOUR: u32 = 0x0c;
const TREASURE_FILES: &str = "item/levelcollectablestream_lt_";
const FILE_END: &str = ".bld";
const LEVEL_NAMES: &str = "Level_AdventureTitles";
const LEVEL_FILES: &str = "Level_Loads";

const SHIP: &str = "level/level_hub_2_stage_1.bld";
const SHIP_NAMES: &str = "LegendaryTreasure_Names";
const SHIP_PICTURES: &str = "LegendaryTreasure_Icons";
const PICTURE: &str = "igImage2";
/// The level each part of the ship is found in, by the part's number: the
/// order in which the start-up script lists the levels.
const SHIP_LEVELS: [u32; 16] = [203, 215, 207, 210, 202, 211, 205, 200, 213, 208, 209, 206, 214, 204, 212, 201];
/// How many of a kind of part there are besides the one the ship starts with.
const OF_A_KIND: u32 = 4;
/// How many places the ship's sets have, the four it starts with among them.
const SHIP_PLACES: usize = 20;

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
    pictures: Vec<(u32, Kept)>,
}

/// A picture there is, or is to be drawn from the model in a file.
enum Kept {
    Ready(Result<Shown, String>),
    Model(usize, fn(&[u8], u32) -> Option<Vec<Part>>),
}

/// Everything a copy of Trap Team or Giants has on these, ready to be
/// written. What doesn't read isn't in it.
pub struct Finds {
    copy: Copy,
    kinds: Vec<Kind>,
    /// The treasures whose file is there but gives no name, so that one
    /// missing from the list is told of.
    unread: Vec<u32>,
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
            let finds = (0..).zip(&names).filter_map(|(place, name)| Find::named(place, name)).collect();
            let mut kind = Kind::drawn(TRINKETS, language, finds, numbered(&files, TRINKET_FILES), trinket_model);
            for (id, kept) in &mut kind.pictures {
                let shop = SHOP_FILES.iter().find(|(own, _)| own == id).and_then(|(_, path)| files.get(*path));
                if let Some(picture) = shop.and_then(|&file| shown_in_shop(&copy.whole(file).ok()?)) {
                    *kept = Kept::Ready(Ok(picture));
                }
            }
            kinds.push(kind);
        }
        let treasures = numbered(&files, TREASURE_FILES);
        let mut written_in = None;
        let (mut finds, mut unread) = (Vec::new(), Vec::new());
        for (&level, &file) in &treasures {
            let named = copy.whole(file).ok().and_then(|archive| treasure_name(&archive, level, language));
            let Some((language, find)) = named.and_then(|(language, name)| Some((language, Find::named(level, &name)?))) else {
                unread.push(level);
                continue;
            };
            written_in.get_or_insert(language);
            finds.push(Find { level: levels.get(&level).cloned(), ..find });
        }
        if let Some(language) = written_in {
            kinds.push(Kind::drawn(TREASURES, language, finds, treasures, |script, level| trap_team_model(script, &treasure_actor(level), false)));
        }
        Some(Finds { copy, kinds, unread })
    }

    /// The same for the parts of Giants' ship. The game has no trinkets.
    pub fn giants(path: &Path, language: Option<&str>) -> Option<Self> {
        let mut copy = Copy::open(path).ok()?;
        let files = by_path(&copy, hats::GIANTS.root);
        let mut whole = |path: &str| copy.whole(*files.get(path)?).ok();
        let (language, names, mut pictures) = with_words(&whole(SHIP)?, language, |language, script, words| Some((language, set_texts(script, words, SHIP_NAMES)?, ship_pictures(script))))?;
        let levels = whole(hats::NAMES).and_then(|archive| with_words(&archive, Some(language), |_, script, words| Some(levels(script, words)))).unwrap_or_default();
        let place = |part: u32| (part + part / OF_A_KIND + 1) as usize;
        let finds: Vec<Find> = (0..)
            .zip(SHIP_LEVELS)
            .filter_map(|(part, level)| Some(Find { level: levels.get(&level).cloned(), ..Find::named(part, names.get(place(part))?)? }))
            .collect();
        let pictures = finds.iter().map(|find| (find.id, Kept::Ready(pictures.remove(&place(find.id)).unwrap_or_else(|| Err(NO_PICTURE.to_string()))))).collect();
        Some(Finds { copy, kinds: vec![Kind { called: TREASURES, language, finds, pictures }], unread: Vec::new() })
    }

    /// How many pictures there are, for the progress.
    pub fn count(&self) -> usize {
        self.kinds.iter().map(|kind| kind.pictures.len()).sum()
    }

    /// Writes the lists and the pictures, telling `done` as each picture is
    /// finished. One that doesn't read is passed over. Only a folder that
    /// can't be written to is an error.
    pub fn write(self, out: &mut Output, done: &(dyn Fn() + Sync)) -> Result<(), String> {
        if self.unread.len() > 1 && !self.kinds.iter().any(|kind| kind.called == TREASURES) {
            out.skip(TREASURES, NO_NAMES);
        } else {
            self.unread.iter().for_each(|level| out.skip(&format!("{TREASURES}/{level}"), NO_NAME));
        }
        let copy = Mutex::new(self.copy);
        for Kind { called, language, finds, pictures } in self.kinds.into_iter().filter(|kind| !kind.finds.is_empty()) {
            let pictures: Vec<_> = pictures.into_iter().map(|(id, kept)| (id, (id, kept))).collect();
            let picture = |(id, kept): &(u32, Kept)| match kept {
                Kept::Ready(picture) => picture.clone(),
                Kept::Model(file, model) => {
                    let archive = copy.lock().map_err(|_| NOT_READ)?.whole(*file)?;
                    let parts = entry(&pak::open(&archive)?, SCRIPT).and_then(|script| model(&script, *id)).ok_or(NOT_READ)?;
                    draw(&parts).ok_or_else(|| NOTHING_SHOWN.to_string())
                }
            };
            write_into(called, NONE_READ, &pictures, picture, out, done)?;
            write_list(out, called, language, &finds)?;
        }
        Ok(())
    }
}

impl Kind {
    /// Those with a model in one of `files`, by their numbers.
    fn drawn(called: &'static str, language: &'static str, finds: Vec<Find>, files: BTreeMap<u32, usize>, model: fn(&[u8], u32) -> Option<Vec<Part>>) -> Self {
        let pictures = finds.iter().filter_map(|find| Some((find.id, Kept::Model(*files.get(&find.id)?, model)))).collect();
        Kind { called, language, finds, pictures }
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

fn trinket_model(script: &[u8], place: u32) -> Option<Vec<Part>> {
    let mut parts = trap_team_model(script, &format!("Bauble_{place:03}"), true)?;
    if let Some(colour) = Some(place).filter(|&place| place == COLOURED).and_then(|_| first_colour(script)) {
        parts.iter_mut().for_each(|part| part.look.tint = colour);
    }
    Some(parts)
}

/// The first colour a script gives as a plain number, its cover first.
fn first_colour(script: &[u8]) -> Option<[f32; 4]> {
    let script = Objects::scripts(script)?;
    let plain = |&value: &usize| script.word(value, VALUE_COUNT) == Some(0) && script.word(value, VALUE_KIND) == Some(COLOUR);
    let [_, red, green, blue] = script.word(script.of_kind(VALUE).find(plain)?, VALUE_NUMBER)?.to_be_bytes().map(|byte| f32::from(byte) / 255.0);
    Some([red, green, blue, 1.0])
}

/// The pictures of the ship's parts, by their places among the names.
/// They are all kept until they are written, so a damaged list that says it has
/// thousands isn't read past the last place.
fn ship_pictures(script: &Objects) -> HashMap<usize, Result<Shown, String>> {
    let sprites = script.of_kind(SET).find(|&set| script.name(set) == Some(SHIP_PICTURES)).and_then(|set| script.list(script.object(set, SET_LIST)?));
    let picture = |sprite: usize| {
        let source = upgrades::GIANTS.source(script, sprite)?;
        let image = script.of_kind(PICTURE).find(|&image| script.name(image).is_some_and(|name| name.eq_ignore_ascii_case(source)))?;
        Some(super::shown(&script.image(image)?))
    };
    sprites.unwrap_or_default().into_iter().take(SHIP_PLACES).enumerate().filter_map(|(place, sprite)| Some((place, picture(sprite)?))).collect()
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
    use crate::hat_pictures::tests::{add_actor, colour_of, BLUE, GREEN, RED};
    use crate::pak::tests::build_trap_team;
    use crate::upgrades::tests::{language, put, temporary, Build};
    use crate::upgrades::{SPRITE, SPRITE_SOURCE};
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

    /// The script of Giants' ship: the names of its parts, and for some of
    /// those places a picture, 4 pixels square, with this many bytes.
    fn ship(names: &[&str], pictures: &[(usize, usize)]) -> Vec<u8> {
        let mut build = Build::new(6);
        let texts: Vec<u32> = names.iter().map(|_| build.add(TEXT, "a text", &[])).collect();
        let list = build.list("ScriptSetList", &texts);
        build.add(SET, SHIP_NAMES, &[(SET_LIST, list)]);
        let sprites: Vec<u32> = (0..20)
            .map(|place| {
                if let Some(&(_, bytes)) = pictures.iter().find(|(own, _)| *own == place) {
                    build.picture(&format!("a/part_{place}.png"), crate::DXT5_PS3[0], 4, &vec![0; bytes]);
                }
                let source = build.add(SPRITE_SOURCE, &format!("A/Part_{place}.png"), &[]);
                build.add(SPRITE, "a sprite", &[(0xd0, source)])
            })
            .collect();
        let list = build.list("ScriptSetList", &sprites);
        build.add(SET, SHIP_PICTURES, &[(SET_LIST, list)]);
        build.finish()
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
            assert_eq!(write(finds, &game), ["treasures/302", "trinkets/3", "trinkets/4"]);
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
        assert_eq!(write(Finds::trap_team(&game, None), &game), ["treasures/302"]);
        assert_eq!(list(&game, TRINKETS), None);
        assert!(!list(&game, TREASURES).unwrap().contains("level"));
        std::fs::remove_dir_all(&game).unwrap();
        put(&game.join("content"), &[("permanent/other.bld", Vec::new())]);
        assert_eq!(write(Finds::trap_team(&game, None), &game), [""; 0]);
        assert!(list(&game, TREASURES).is_none() && !game.join(TREASURES).exists());
        assert!(Finds::giants(&game, None).is_none());
        // One line when not one of the treasures' files reads.
        put(&game.join("content"), &[("item/levelcollectablestream_lt_300.bld", Vec::new()), ("item/levelcollectablestream_lt_301.bld", vec![0; 64])]);
        assert_eq!(write(Finds::trap_team(&game, None), &game), [TREASURES]);
        assert!(list(&game, TREASURES).is_none());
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
        for length in (0..script.len()).step_by(3) {
            trinket_model(&script[..length], 1);
        }
        let ship = ship(&["A part"], &[(1, 64)]);
        for length in (0..ship.len()).step_by(3) {
            Objects::scripts(&ship[..length]).map(|script| ship_pictures(&script));
        }
        let archive = treasure(300, "The egg");
        for length in 0..archive.len() {
            treasure_name(&archive[..length], 300, None);
        }
    }

    #[test]
    fn a_damaged_list_of_the_ships_pictures_ends_at_its_last_place() {
        let mut build = Build::new(6);
        build.picture("a/part.png", crate::DXT5_PS3[0], 4, &[0; 16]);
        let source = build.add(SPRITE_SOURCE, "a/part.png", &[]);
        let sprite = build.add(SPRITE, "a sprite", &[(0xd0, source)]);
        let list = build.list("ScriptSetList", &[sprite; 50]);
        build.add(SET, SHIP_PICTURES, &[(SET_LIST, list)]);
        assert_eq!(ship_pictures(&Objects::scripts(&build.finish()).unwrap()).len(), SHIP_PLACES);
    }

    #[test]
    fn the_bubble_gets_the_first_colour_of_its_script() {
        let mut build = Build::new(8);
        // A number, a colour worked out from another, and two plain ones.
        for (count, kind, number) in [(0, 9, 7), (1, COLOUR, 7), (0, COLOUR, 0xbeff_0033), (0, COLOUR, 0)] {
            build.add(VALUE, "", &[(VALUE_COUNT, count), (VALUE_KIND, kind), (VALUE_NUMBER, number)]);
        }
        add_actor(&mut build, "Bauble_001", "a.ma", GREEN);
        let script = build.finish();
        assert_eq!(trinket_model(&script, 1).unwrap()[0].look.tint, [1.0, 0.0, 0.2, 1.0]);
        // One without them keeps its own.
        let mut build = Build::new(8);
        add_actor(&mut build, "Bauble_001", "a.ma", GREEN);
        assert_eq!(trinket_model(&build.finish(), 1).unwrap()[0].look.tint, [1.0; 4]);
    }

    #[test]
    fn giants_treasures_are_its_ships_parts() {
        let game = temporary("finds-giants");
        let names: Vec<String> = (0..20).map(|at| if at % 5 == 0 { "The standard one".to_string() } else { format!("The part {at}") }).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        // Two are of parts the ship starts with, and one is too short.
        let ship = ship(&names, &[(0, 16), (1, 16), (5, 16), (6, 16), (9, 4), (19, 16)]);
        put(
            &game.join("PS3_GAME/USRDIR"),
            &[
                (SHIP, archive(6, &ship, &names)),
                ("permanent/global.bld", sets(6, &[(LEVEL_NAMES, &["The rig", "The troll home", "The giants"]), (LEVEL_FILES, &["Level_203_The_Machine", "Level_206", "Level_213_Tutotial"])])),
            ],
        );
        let finds = Finds::giants(&game, None);
        assert_eq!(finds.as_ref().map(Finds::count), Some(16));
        assert_eq!(write(finds, &game).len(), 13);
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
        let drawn: Vec<u32> = (0..20).filter(|part| game.join(format!("treasures/{part}.png")).exists()).collect();
        assert_eq!(drawn, [0, 4, 15]);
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
