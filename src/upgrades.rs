//! What each character's upgrades are, as the game's own upgrade menu shows
//! them: their names, descriptions, prices, order and pictures. Written as
//! `upgrades.json` and a folder of icons, `upgrades`, beside the figures'
//! pictures; the README says what is in the file. Read from Spyro's
//! Adventure on the Wii, Giants on the PS3 and Trap Team.
//!
//! Each character has two archives, `character/<id>_<code name>.bld` with
//! its script, `level.bld`, and its texts, `<LANGUAGE>.pak`, and an `.arc`
//! with its pictures. The script uses a macro that defines a character
//! (`Game::macros`), whose parameters are objects of their own, named at
//! 0x1C, with the macro at 0x38 and the value at 0x30: a stack that holds a
//! list, at 0x14, of the one object meant. That is a set of the character's
//! upgrade names, descriptions or pictures, whose list is at 0x18, or the
//! name or description of one of its two paths. The sets are found by the
//! parameters and not by their own names, which vary between characters.
//!
//! A text is a `StringInfo` in the script, and the n-th of them by where
//! they lie is the n-th text of a language file, whose last section has them
//! from its fourth byte, UTF-16 big-endian and each ended by a zero.
//!
//! A picture is a `tfbSpriteInfo`, which points to the path of the file it
//! was made from; the `.arc` has it under that path in lower or mixed case,
//! after `<drive>:/tfb/build/<console>/`, in a file named by a hash. The
//! file names often disagree with the order, so the order is the sets'.
//!
//! The order is the games' own too: their save tables put the bit for
//! upgrade n at n, and their menus read the lists by it (Giants'
//! `init_setup.bld`, the Wii's `misc/Init_Setup.bld` and Trap Team's
//! `character/init_setup.bld`). All of this was worked out from the games'
//! files, 22 December 2026.

use crate::copy::{list, Copy};
use crate::{igz, pak};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// The format of `upgrades.json`. A change an older reader of it would get
/// wrong gives it the next number.
const VERSION: u32 = 1;
const FILE: &str = "upgrades.json";
const FOLDER: &str = "upgrades";
/// The widest an icon is written, in pixels. Giants keeps them 512 wide and
/// Trap Team most of them 341, but Trap Team has over 1500, which at 256 wide
/// took 121 MB and at this takes 80.
const ICON_WIDE: usize = 192;

/// The languages the games have, as Omoio asks for them and as they name
/// their files. Spyro's Adventure on the Wii has the first six.
pub const LANGUAGES: [(&str, &str); 12] = [
    ("en", "ENGLISH"),
    ("fr", "FRENCH"),
    ("de", "GERMAN"),
    ("es", "SPANISH"),
    ("it", "ITALIAN"),
    ("nl", "DUTCH"),
    ("da", "DANISH"),
    ("sv", "SWEDISH"),
    ("no", "NORWEGIAN"),
    ("fi", "FINNISH"),
    ("pt", "PORTUGUESE"),
    ("es-mx", "HISPANIC"),
];
pub const ENGLISH: &str = "en";

pub const PARAMETER: &str = "OpMacroParameter";
pub const PARAMETER_NAME: usize = 0x1c;
pub const PARAMETER_VALUE: usize = 0x30;
pub const PARAMETER_MACRO: usize = 0x38;
const STACK: &str = "RHSReferenceStack";
const STACK_LIST: usize = 0x14;
pub const SET: &str = "ScriptSet";
pub const SET_LIST: usize = 0x18;
pub const TEXT: &str = "StringInfo";
pub const SPRITE: &str = "tfbSpriteInfo";
pub const SPRITE_SOURCE: &str = "AnimatableTextureDataInfo";
pub const SCRIPT: &str = "level.bld";
const TEXTS_START: usize = 4;
/// Files numbered like a character's that never are one: Trap Team's music
/// for each figure, and the scenes of its levels.
const NOT_CHARACTERS: [&str; 2] = ["_musicmini", "_stream"];

/// What differs between the games.
pub struct Game {
    /// Where its files start.
    root: &'static str,
    /// The macros that define a character, a swapper's bottom by one of its
    /// own in Trap Team.
    macros: &'static [&'static str],
    /// Where a sprite points to its source.
    sprite_source: usize,
    prices: Prices,
    /// The characters its font draws as the controller's buttons, and what
    /// is written instead. Which is which is read from the texts: Giants'
    /// first attacks are described with `[` and its second with `]`, and the
    /// same descriptions in Trap Team have `]` and `{` there.
    buttons: [(char, &'static str); 4],
    /// A button left over in some translations from the game before, and the
    /// one it stands for where the English text doesn't have it.
    left_over: Option<(char, char)>,
    /// Files that hold another character's data as a stand-in, with texts
    /// such as "Your Upgrade 1", under the number of a real one.
    stand_ins: &'static [&'static str],
    /// The files numbered otherwise than the figure, and the figure's number.
    renumbered: &'static [(u16, u16)],
}

/// The figures with a number of their own whose file is a variant of another
/// character's, with the same upgrades in all three games: Dark Spyro, and
/// Legendary Bash, Spyro, Trigger Happy and Chop Chop.
const SAME_AS: [(u16, u16); 5] = [(28, 16), (404, 4), (416, 16), (419, 19), (430, 30)];

/// Where a game keeps what its upgrades cost, nine prices from the first
/// upgrade to the Wow Pow, or eight without one.
enum Prices {
    /// The set of this name in this file, of `ValueInfo`s.
    Set(&'static str, &'static str),
    /// The parameters "upgrade (1)" to "upgrade (9)" of this macro.
    Macro(&'static str, &'static str),
}

/// Only two Finnish texts have `}`, both where the others have `{`.
const EARLY_BUTTONS: [(char, &str); 4] = [('[', "{attack1}"), (']', "{attack2}"), ('{', "{attack3}"), ('}', "{attack3}")];

pub const SPYROS_ADVENTURE_WII: Game = Game {
    root: "files/",
    macros: &["Portal - Define Minion"],
    sprite_source: 0xd0,
    prices: Prices::Set("permanent/global.bld", "Minion_UpgradeCosts"),
    buttons: EARLY_BUTTONS,
    left_over: None,
    stand_ins: &[],
    renumbered: &[],
};
pub const GIANTS: Game = Game {
    root: "PS3_GAME/USRDIR/",
    stand_ins: &["113_sniper"],
    ..SPYROS_ADVENTURE_WII
};
pub const TRAP_TEAM: Game = Game {
    root: "",
    macros: &["Portal - Define - Minion", "Portal - Define - Swap Force Bottom"],
    sprite_source: 0xd8,
    prices: Prices::Macro("character/init_setup.bld", "Minion - Define Upgrade Costs"),
    buttons: [(']', "{attack1}"), ('{', "{attack2}"), ('}', "{attack3}"), ('[', "{jump}")],
    left_over: Some(('[', ']')),
    stand_ins: &["475_life_harvester"],
    // The sidekicks new as playable figures. File 505 is Drobit's, while
    // figure 505 is Terrabite, as the game's own figure pictures show.
    renumbered: &[(494, 543), (495, 505), (496, 542), (497, 540), (498, 514), (499, 526), (500, 541), (501, 519), (505, 510)],
};

/// What an upgrade is in the game's menu.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Basic,
    /// On the first or the second of the two paths.
    Path(u8),
    SoulGem,
    /// For the figures of one year's series.
    WowPow(u16),
}

/// An upgrade's place in the game's lists.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    kind: Kind,
    /// Its place among those of its kind, from 1.
    order: usize,
    /// Which of the game's prices it has.
    price: usize,
}

/// The first Wow Pow is for the figures of Giants' year, and the next two
/// for SWAP Force's and Trap Team's.
const FIRST_WOW_POW: u16 = 2012;
const SWAPPERS: [std::ops::Range<u16>; 2] = [1000..1016, 2000..2016];

/// The place of every upgrade of a character with `count` of them. `None`
/// for a count the games' own characters don't have. The path not chosen
/// costs the same, and half a swapper has one upgrade fewer in each part.
fn places(id: u16, count: usize) -> Option<Vec<Place>> {
    let half = SWAPPERS.iter().any(|range| range.contains(&id));
    let (basic, path) = if half { (3, 2) } else { (4, 3) };
    let soul_gem = basic + path * 2;
    let wow_pows = count.checked_sub(soul_gem + 1).filter(|&more| more <= if half { 0 } else { 3 })?;
    let place = |kind, order, price| Place { kind, order, price };
    let mut places: Vec<Place> = (0..basic).map(|at| place(Kind::Basic, at + 1, at)).collect();
    for number in 1..=2 {
        places.extend((0..path).map(|at| place(Kind::Path(number), at + 1, basic + at)));
    }
    places.push(place(Kind::SoulGem, 1, basic + path));
    places.extend((0..wow_pows).map(|at| place(Kind::WowPow(FIRST_WOW_POW + at as u16), at + 1, basic + path + 1)));
    Some(places)
}

/// The characters of a copy of a game, ready to be read.
pub struct Characters {
    game: &'static Game,
    copy: Copy,
    /// The files that may be each character's, without their endings, by its
    /// number.
    stems: BTreeMap<u16, Vec<String>>,
    /// Where each file is in `copy`, by its path from the game's root.
    files: HashMap<String, usize>,
}

/// One character as written to `upgrades.json`.
#[derive(Clone)]
struct Character {
    /// The name and the description of each path.
    paths: [(String, String); 2],
    upgrades: Vec<Upgrade>,
}

#[derive(Clone)]
struct Upgrade {
    place: Place,
    name: String,
    description: String,
    icon: Option<String>,
}

impl Characters {
    /// `None` for a copy without the characters' files, as Omoio makes one
    /// of a disc image for an older version of this program.
    pub fn find(path: &Path, game: &'static Game) -> Option<Self> {
        let copy = Copy::open(path).ok()?;
        let files = by_path(&copy, game.root);
        let mut stems: BTreeMap<u16, Vec<String>> = BTreeMap::new();
        for path in files.keys() {
            let Some(stem) = path.strip_prefix("character/").and_then(|name| name.strip_suffix(".bld")) else {
                continue;
            };
            let number = stem.split_once('_').and_then(|(number, _)| number.parse().ok());
            if let Some(number) = number.filter(|_| !game.stand_ins.contains(&stem) && !NOT_CHARACTERS.iter().any(|end| stem.ends_with(end))) {
                stems.entry(number).or_default().push(stem.to_string());
            }
        }
        for own in stems.values_mut() {
            own.sort();
            // A variant's file, `016_spyro_dark`, has the plain one's
            // upgrades, `016_spyro`.
            let all = own.clone();
            own.retain(|stem| !all.iter().any(|plain| stem.strip_prefix(plain.as_str()).is_some_and(|rest| rest.starts_with('_'))));
        }
        (!stems.is_empty()).then_some(Characters { game, copy, stems, files })
    }

    /// How many numbers have files, for the progress.
    pub fn count(&self) -> usize {
        self.stems.len()
    }

    /// Writes the upgrades of every character that reads, in `language` or
    /// in English when the game doesn't have it, and gives how many that
    /// was. `done` is told each one as it is finished.
    pub fn write(mut self, folder: &Path, language: Option<&str>, done: &mut dyn FnMut()) -> Result<usize, String> {
        let prices = self.prices().unwrap_or_default();
        let mut characters: BTreeMap<u16, (&str, Character)> = BTreeMap::new();
        for (number, stems) in std::mem::take(&mut self.stems) {
            let mut found: Vec<_> = stems.iter().filter_map(|stem| Some((stem, self.script(stem)?))).collect();
            // Two characters under one number can't be told apart here.
            if let (Some((stem, script)), true) = (found.pop(), found.is_empty()) {
                let id = self.game.renumbered.iter().find(|(file, _)| *file == number).map_or(number, |&(_, figure)| figure);
                if let Some(read) = self.character(id, stem, &script, language, folder)? {
                    characters.insert(id, read);
                }
            }
            done();
        }
        if characters.is_empty() {
            return Ok(0);
        }
        for (id, same) in SAME_AS {
            if let Some(read) = characters.get(&same).cloned() {
                characters.insert(id, read);
            }
        }
        std::fs::write(folder.join(FILE), json(&characters, &prices)).map_err(|_| "Couldn't write the upgrades into the folder.".to_string())?;
        Ok(characters.len())
    }

    /// A file of the game's archives, whole.
    fn whole(&mut self, path: &str) -> Option<Vec<u8>> {
        let &index = self.files.get(path)?;
        self.copy.whole(index).ok()
    }

    /// The archive a character's script and texts are in, and its script,
    /// when it is one with upgrades.
    fn script(&mut self, stem: &str) -> Option<Script> {
        let archive = self.whole(&format!("character/{stem}.bld"))?;
        let lists = {
            let pak = pak::open(&archive).ok()?;
            Lists::read(&entry(&pak, SCRIPT)?, self.game)?
        };
        Some(Script { archive, lists })
    }

    fn character(
        &mut self,
        id: u16,
        stem: &str,
        script: &Script,
        language: Option<&str>,
        folder: &Path,
    ) -> Result<Option<(&'static str, Character)>, String> {
        let lists = &script.lists;
        let Some(places) = places(id, lists.names.len()) else {
            return Ok(None);
        };
        let Some((language, texts, english)) = script.texts(language) else {
            return Ok(None);
        };
        let text = |at: usize| self.game.worded(&texts[at], &english[at]);
        let mut upgrades: Vec<(usize, Upgrade)> = Vec::new();
        for (at, place) in places.into_iter().enumerate() {
            let upgrade = Upgrade { place, name: text(lists.names[at]), description: text(lists.descriptions[at]), icon: None };
            if let Kind::WowPow(_) = place.kind {
                // A character without a Wow Pow that year has a blank name,
                // one without a picture, or another of its upgrades again:
                // Jet-Vac, new in 2012, has his Soul Gem there.
                let again = upgrades.iter().any(|(_, other)| other.name == upgrade.name);
                if upgrade.name.is_empty() || again || lists.pictures.get(at).is_none_or(Option::is_none) {
                    continue;
                }
            } else if upgrade.name.is_empty() {
                return Ok(None);
            }
            upgrades.push((at, upgrade));
        }
        let paths = lists.paths.map(|(name, description)| (text(name), text(description)));
        self.icons(id, stem, &lists.pictures, &mut upgrades, folder)?;
        let upgrades = upgrades.into_iter().map(|(_, upgrade)| upgrade).collect();
        Ok(Some((language, Character { paths, upgrades })))
    }

    /// Writes the icon of each upgrade, numbered by its place in the game's
    /// list from 1. One that isn't there or doesn't read is left out.
    fn icons(&mut self, id: u16, stem: &str, pictures: &[Option<String>], upgrades: &mut [(usize, Upgrade)], folder: &Path) -> Result<(), String> {
        let Some(&archive) = self.files.get(&format!("character/{stem}.arc")) else {
            return Ok(());
        };
        let start = self.copy.read(archive, 0, 0x40).unwrap_or_default();
        let Some(files) = list(&mut self.copy, archive, &start) else {
            return Ok(());
        };
        let stored: HashMap<String, (usize, usize)> =
            files.iter().filter_map(|file| Some((source(&file.name)?, file.stored_at()?))).collect();
        for (at, upgrade) in upgrades {
            let Some(Some(picture)) = pictures.get(*at) else {
                continue;
            };
            let Some(&(from, length)) = stored.get(&plain_path(picture)) else {
                continue;
            };
            let Some((rgba, width, height)) = self.copy.read(archive, from as u64, length as u64).ok().and_then(|bytes| icon(&bytes)) else {
                continue;
            };
            let name = format!("{FOLDER}/{id}-{}.png", *at + 1);
            std::fs::create_dir_all(folder.join(FOLDER)).map_err(|_| "Couldn't make the folder for the pictures.".to_string())?;
            super::write(&folder.join(&name), width, height, &rgba)?;
            upgrade.icon = Some(name);
        }
        Ok(())
    }

    /// What the game's upgrades cost, in the order `Place::price` counts.
    fn prices(&mut self) -> Option<Vec<u32>> {
        let (Prices::Set(path, name) | Prices::Macro(path, name)) = self.game.prices;
        let archive = self.whole(path)?;
        let script = entry(&pak::open(&archive).ok()?, SCRIPT)?;
        let script = igz::Objects::scripts(&script)?;
        match self.game.prices {
            Prices::Set(..) => {
                let set = script.of_kind(SET).find(|&set| script.name(set) == Some(name))?;
                script.list(script.object(set, SET_LIST)?)?.into_iter().map(|price| script.word(price, 0x20)).collect()
            }
            Prices::Macro(..) => {
                let own = |parameter: &usize| script.object(*parameter, PARAMETER_MACRO).and_then(|used| script.name(used)) == Some(name);
                let parameters: HashMap<_, _> =
                    script.of_kind(PARAMETER).filter(own).filter_map(|parameter| Some((script.text(parameter, PARAMETER_NAME)?, parameter))).collect();
                let price = |number: usize| {
                    let value = script.object(*parameters.get(format!("upgrade ({number})").as_str())?, PARAMETER_VALUE)?;
                    script.word(script.object(value, 0x08)?, 0x24)
                };
                (1..=9).map(price).collect()
            }
        }
    }
}

/// A character's archive and what its script says of its upgrades.
struct Script {
    archive: Vec<u8>,
    lists: Lists,
}

/// The upgrades as the script lists them: each text by its number, each
/// picture by the path it was made from.
#[derive(Debug, PartialEq)]
struct Lists {
    names: Vec<usize>,
    descriptions: Vec<usize>,
    pictures: Vec<Option<String>>,
    paths: [(usize, usize); 2],
    /// How many texts the script has, which a language file must match.
    texts: usize,
}

impl Script {
    /// The texts in the language asked for, or in English, and which, and
    /// the English ones.
    fn texts(&self, language: Option<&str>) -> Option<(&'static str, Vec<String>, Vec<String>)> {
        let pak = pak::open(&self.archive).ok()?;
        let read = |wanted: &str| {
            let &(code, name) = LANGUAGES.iter().find(|(code, _)| *code == wanted)?;
            let texts = texts(&entry(&pak, &format!("{name}.pak"))?)?;
            (texts.len() == self.lists.texts).then_some((code, texts))
        };
        let (english_code, english) = read(ENGLISH)?;
        let (code, texts) = language.filter(|&asked| asked != ENGLISH).and_then(read).unwrap_or_else(|| (english_code, english.clone()));
        Some((code, texts, english))
    }
}

impl Lists {
    /// `None` for the script of anything but a character with upgrades, a
    /// villain's for one.
    fn read(script: &[u8], game: &Game) -> Option<Self> {
        let script = igz::Objects::scripts(script)?;
        let mut given = HashMap::new();
        for parameter in script.of_kind(PARAMETER) {
            let used = script.object(parameter, PARAMETER_MACRO).and_then(|used| script.name(used));
            if !used.is_some_and(|used| game.macros.contains(&used)) {
                continue;
            }
            let stack = script.object(parameter, PARAMETER_VALUE).filter(|&stack| script.kind(stack) == Some(STACK));
            let meant = stack.and_then(|stack| script.object(script.object(stack, STACK_LIST)?, 0));
            if let (Some(name), Some(meant)) = (script.text(parameter, PARAMETER_NAME), meant) {
                given.entry(name).or_insert(meant);
            }
        }
        let mut texts: Vec<usize> = script.of_kind(TEXT).collect();
        texts.sort_unstable();
        let text = |object: &usize| texts.binary_search(object).ok();
        let set = |name: &str| {
            let set = given.get(name).filter(|&&set| script.kind(set) == Some(SET))?;
            script.list(script.object(*set, SET_LIST)?)
        };
        let names = set("unlock names")?.iter().map(text).collect::<Option<Vec<_>>>()?;
        let descriptions = set("unlock descriptions")?.iter().map(text).collect::<Option<Vec<_>>>()?;
        let path = |number: u8| Some((text(given.get(format!("upgrade path {number} name").as_str())?)?, text(given.get(format!("upgrade path {number} desc").as_str())?)?));
        let picture = |&sprite: &usize| game.source(&script, sprite).map(str::to_string);
        let lists = Lists {
            pictures: set("unlock images").unwrap_or_default().iter().map(picture).collect(),
            paths: [path(1)?, path(2)?],
            texts: texts.len(),
            names,
            descriptions,
        };
        (lists.names.len() == lists.descriptions.len()).then_some(lists)
    }
}

/// Where each of the game's files is in `copy`, by its path in lower case
/// from `root`, or from either of `ROOTS` for a game on both consoles.
pub fn by_path(copy: &Copy, root: &str) -> HashMap<String, usize> {
    let inside = |path: &str| match root {
        "" => super::ROOTS.iter().find_map(|root| path.split_once(root)).map(|(_, inside)| inside.to_ascii_lowercase()),
        root => path.split_once(root).map(|(_, inside)| inside.to_ascii_lowercase()),
    };
    copy.files.iter().enumerate().filter_map(|(index, (path, _))| Some((inside(path)?, index))).collect()
}

/// A file of an archive by the end of its name.
pub fn entry(pak: &pak::Pak, name: &str) -> Option<Vec<u8>> {
    let file = pak.files.iter().find(|file| file.name.rsplit(['/', '\\']).next() == Some(name))?;
    pak.read(file).ok()
}

/// The texts of a language file.
pub fn texts(bytes: &[u8]) -> Option<Vec<String>> {
    let section = igz::Objects::scripts(bytes)?.last_section()?.get(TEXTS_START..)?;
    let letters: Vec<u16> = section.chunks_exact(2).map(|pair| u16::from_be_bytes([pair[0], pair[1]])).collect();
    // Every text ends with a zero, so nothing follows the last one.
    let whole = letters.strip_suffix(&[0]).unwrap_or(&letters);
    whole.split(|&letter| letter == 0).map(|text| String::from_utf16(text).ok()).collect()
}

impl Game {
    /// The name of the picture a sprite of the game's shows.
    pub fn source<'a>(&self, script: &'a igz::Objects, sprite: usize) -> Option<&'a str> {
        let source = script.object(sprite, self.sprite_source).filter(|_| script.kind(sprite) == Some(SPRITE))?;
        script.name(source).filter(|_| script.kind(source) == Some(SPRITE_SOURCE))
    }

    /// A text without the space around it, its buttons named.
    fn worded(&self, text: &str, english: &str) -> String {
        let mut out = String::new();
        for mut letter in text.trim().chars() {
            if let Some((_, meant)) = self.left_over.filter(|&(old, _)| letter == old && !english.contains(old)) {
                letter = meant;
            }
            match self.buttons.iter().find(|(button, _)| *button == letter) {
                Some((_, name)) => out.push_str(name),
                None => out.push(letter),
            }
        }
        out
    }
}

/// A path as the archive's names and the scripts' sources can be compared.
fn plain_path(path: &str) -> String {
    path.replace('\\', "/").to_ascii_lowercase()
}

/// The source a picture in an `.arc` was made from: its name without the
/// build's folder before it and the hash after it.
fn source(name: &str) -> Option<String> {
    let name = plain_path(name);
    let (_, inside) = name.strip_suffix(".tex.igz")?.split_once("/build/")?;
    let (_console, inside) = inside.split_once('/')?;
    inside.rsplit_once('/').map(|(source, _)| source.to_string())
}

/// The Wii keeps each icon in the middle rows of a picture 512 square, with
/// 76 clear rows above it and below it.
const WII_SQUARE: usize = 512;
const WII_CLEAR: usize = 76;

/// An icon as RGBA, `ICON_WIDE` wide at most, with its width and height.
/// `None` for one that doesn't read, or too flat to have a row left at that
/// width.
fn icon(bytes: &[u8]) -> Option<(Vec<u8>, usize, usize)> {
    let picture = match igz::screen(bytes) {
        Some(pictures) => pictures.into_iter().next()?,
        None => igz::read(bytes)?,
    };
    let (width, mut height) = (picture.width, picture.height);
    let mut rgba = if picture.format == super::CMPR {
        super::wii_upright(&picture)?
    } else if super::dxt5(picture.format) || picture.format == super::DXT1_PS3 {
        super::upright(&picture).ok()?
    } else {
        return None;
    };
    if picture.format == super::CMPR && (width, height) == (WII_SQUARE, WII_SQUARE) {
        height -= WII_CLEAR * 2;
        rgba = rgba[WII_CLEAR * width * 4..][..height * width * 4].to_vec();
    }
    if width <= ICON_WIDE {
        return Some((rgba, width, height));
    }
    let high = (height * ICON_WIDE + width / 2) / width;
    if high == 0 {
        return None;
    }
    Some((super::shrink(&rgba, (width, height), (ICON_WIDE, high)), ICON_WIDE, high))
}

/// The characters as `upgrades.json`, each on a line of its own.
fn json(characters: &BTreeMap<u16, (&str, Character)>, prices: &[u32]) -> String {
    let lines: Vec<String> = characters
        .iter()
        .map(|(id, (language, character))| {
            let paths: Vec<String> =
                character.paths.iter().map(|(name, description)| format!("{{\"name\":{},\"description\":{}}}", quoted(name), quoted(description))).collect();
            let upgrades: Vec<String> = character.upgrades.iter().map(|upgrade| upgrade.json(prices)).collect();
            format!(
                "{{\"id\":{id},\"language\":{},\"paths\":[{}],\"upgrades\":[{}]}}",
                quoted(language),
                paths.join(","),
                upgrades.join(",")
            )
        })
        .collect();
    format!("{{\"version\":{VERSION},\"characters\":[\n{}\n]}}\n", lines.join(",\n"))
}

impl Upgrade {
    fn json(&self, prices: &[u32]) -> String {
        let place = self.place;
        let mut fields = match place.kind {
            Kind::Basic => "\"kind\":\"basic\"".to_string(),
            Kind::Path(path) => format!("\"kind\":\"path\",\"path\":{path}"),
            Kind::SoulGem => "\"kind\":\"soul_gem\"".to_string(),
            Kind::WowPow(year) => format!("\"kind\":\"wow_pow\",\"year\":{year}"),
        };
        fields += &format!(",\"order\":{},\"name\":{},\"description\":{}", place.order, quoted(&self.name), quoted(&self.description));
        if let Some(price) = prices.get(place.price) {
            fields += &format!(",\"price\":{price}");
        }
        if let Some(icon) = &self.icon {
            fields += &format!(",\"icon\":{}", quoted(icon));
        }
        format!("{{{fields}}}")
    }
}

/// A text as JSON writes one.
pub fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for letter in text.chars() {
        match letter {
            '"' | '\\' => out.extend(['\\', letter]),
            '\n' => out.push_str("\\n"),
            letter if letter < ' ' => out.push_str(&format!("\\u{:04x}", u32::from(letter))),
            letter => out.push(letter),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::igz::tests as igz_tests;
    use crate::pak::tests::{build_trap_team, build_wii};
    use std::path::PathBuf;

    const KINDS: [&str; 39] = [
        "OpDefineMacro",
        PARAMETER,
        STACK,
        SET,
        "ScriptSetList",
        TEXT,
        SPRITE,
        SPRITE_SOURCE,
        "ValueRHSVariant",
        "RHSValueStack",
        "ValueInfo",
        "OpCodeList",
        "OpUseMacro",
        "OpMacroInterface",
        "OpFlowMacro",
        // What a hat's model is made of (see `hat_pictures`).
        "tfbActorInfo",
        "tfbPhysicsModel",
        "tfbPhysicsBody",
        "tfbBodyEntityInfo",
        "BoneAttachInfo",
        "CIridescentParametersAttr",
        "igGroup",
        "igTransform",
        "igNodeList",
        "tfbRuntimeTechniqueInstance",
        "DrawableList",
        "Drawable",
        "tfbRuntimeMaterial",
        "igCachedAttrList",
        "igEdgeGeometryAttr",
        "igPS3EdgeGeometrySegment",
        "igGeometryAttr",
        "igVertexBuffer",
        "igVertexFormat",
        "igIndexBuffer",
        "tfbTextureBindAttr",
        "tfbAlphaTextureUnitIDAttr",
        "tfbMulti2TextureAttr",
        "igImage2",
    ];
    const OBJECT: usize = 0x100;

    /// A script of made-up objects, each 0x100 long, the first at 4, with
    /// their strings in a section after theirs and blocks of memory in one
    /// after that.
    pub struct Build {
        version: u32,
        objects: Vec<u8>,
        strings: Vec<u8>,
        blocks: Vec<u8>,
        /// The table of the blocks known by their numbers.
        numbered: Vec<u8>,
        /// The one outside thing, a picture's pixel format.
        format: u32,
    }

    impl Build {
        pub fn new(version: u32) -> Self {
            Build { version, objects: vec![0; 4], strings: vec![0], blocks: Vec::new(), numbered: Vec::new(), format: 0 }
        }

        pub fn version(&self) -> u32 {
            self.version
        }

        pub fn string(&mut self, text: &str) -> u32 {
            let at = self.strings.len() as u32;
            self.strings.extend_from_slice(text.as_bytes());
            self.strings.push(0);
            at | 1 << self.section_bit()
        }

        fn section_bit(&self) -> u32 {
            if self.version == 8 { 27 } else { 24 }
        }

        /// A block of memory: its size and the pointer to it.
        pub fn block(&mut self, bytes: &[u8]) -> [u32; 2] {
            let at = self.blocks.len() as u32;
            self.blocks.extend_from_slice(bytes);
            // Above a block's size is how it is lined up.
            [bytes.len() as u32 | 0x1800_0000, at | 2 << self.section_bit()]
        }

        /// A block of memory known by its number.
        pub fn numbered(&mut self, bytes: &[u8]) -> u32 {
            let block = self.block(bytes);
            self.numbered.extend(block.iter().flat_map(|word| word.to_be_bytes()));
            (self.numbered.len() / 8 - 1) as u32 | 0x8000_0000
        }

        /// A texture with a picture of this format and size.
        pub fn texture(&mut self, format: u32, side: u32, pixels: &[u8]) -> u32 {
            let picture = self.picture("a picture", format, side, pixels);
            self.add(TEXT, "a texture", &[(0x30, picture)])
        }

        pub fn picture(&mut self, name: &str, format: u32, side: u32, pixels: &[u8]) -> u32 {
            self.format = format;
            let pixels = self.numbered(pixels);
            let fields = if self.version == 5 { [(0x0c, side << 16 | side), (0x24, pixels)] } else { [(0x30, side << 16 | side), (0x48, pixels)] };
            self.add("igImage2", name, &fields)
        }

        pub fn add(&mut self, kind: &str, name: &str, fields: &[(usize, u32)]) -> u32 {
            let at = self.objects.len();
            self.objects.resize(at + OBJECT, 0);
            let name = if name.is_empty() { 0 } else { self.string(name) };
            let kind = KINDS.iter().position(|own| *own == kind).unwrap() as u32;
            for &(field, value) in [(0, kind), (8, name)].iter().chain(fields) {
                self.objects[at + field..at + field + 4].copy_from_slice(&value.to_be_bytes());
            }
            at as u32
        }

        /// A list of these objects.
        pub fn list(&mut self, kind: &str, members: &[u32]) -> u32 {
            let items = self.objects.len() as u32 + 0x24;
            let mut fields = vec![(8, members.len() as u32), (0x14, items)];
            fields.extend(members.iter().enumerate().map(|(at, &member)| (0x24 + at * 4, member)));
            self.add(kind, "", &fields)
        }

        /// A set of these objects.
        fn set(&mut self, members: &[u32]) -> u32 {
            let list = self.list("ScriptSetList", members);
            self.add(SET, "a set by any name", &[(SET_LIST, list)])
        }

        /// A parameter of `used` that means one object.
        fn parameter(&mut self, used: u32, name: &str, meant: u32) {
            let items = self.objects.len() as u32 + 0x30;
            let stack = self.add(STACK, "", &[(8, 1), (STACK_LIST, items), (0x30, meant)]);
            let name = self.string(name);
            self.add(PARAMETER, "parameter", &[(PARAMETER_NAME, name), (PARAMETER_VALUE, stack), (PARAMETER_MACRO, used)]);
        }

        pub fn finish(self) -> Vec<u8> {
            let count = self.objects.len() / OBJECT;
            // The first start is 4 and each other 0x100 on: no fours more
            // than the four bytes every start moves by, then 63.
            let nibbles: Vec<u8> = std::iter::once(0).chain((1..count).flat_map(|_| [15, 7])).chain([0]).collect();
            let starts: Vec<u8> = nibbles.chunks(2).map(|pair| pair[0] | pair.get(1).copied().unwrap_or(0) << 4).collect();
            let format = [self.format.to_be_bytes(), [0; 4]].concat();
            let more = [(*b"EXID", 2, 1, &format[..]), (*b"TMHN", 10, self.numbered.len() / 8, &self.numbered[..])];
            file(self.version, count, &starts, &more, &[&self.objects, &self.strings, &self.blocks])
        }
    }

    /// A file of version 5, 6 or 8 with these sections after its tables, and
    /// `more` tables than the two each has: the tag and the number of each,
    /// how many it has and what is in it.
    fn file(version: u32, count: usize, starts: &[u8], more: &[([u8; 4], u32, usize, &[u8])], sections: &[&[u8]]) -> Vec<u8> {
        let words = |words: &[u32]| words.iter().flat_map(|word| word.to_be_bytes()).collect::<Vec<u8>>();
        let mut kinds = Vec::new();
        for kind in KINDS {
            kinds.extend_from_slice(kind.as_bytes());
            kinds.push(0);
            // Version 8 pads each string to an even length.
            if version == 8 {
                kinds.resize(kinds.len().next_multiple_of(2), 0);
            }
        }
        let mut tables = Vec::new();
        let named = [&[(*b"TMET", 0, KINDS.len(), &kinds[..]), (*b"RVTB", 5, count, starts)], more].concat();
        if version != 8 {
            tables.extend(words(&[0, 0, 0, 0, named.len() as u32, 0x18]));
        }
        for (tag, number, count, body) in named.iter().copied() {
            let body = [body, &[0; 4][..(4 - body.len() % 4) % 4]].concat();
            let length = body.len() as u32;
            match version {
                8 => tables.extend(words(&[u32::from_le_bytes(tag), count as u32, 16 + length, 16])),
                _ => tables.extend(words(&[number, 0, 0, count as u32, 24 + length, 24])),
            }
            tables.extend(body);
        }
        let mut out = vec![0; 0x800];
        out[..8].copy_from_slice(&words(&[0x4947_5a01, version]));
        let first = if version == 8 { 0x18 } else { 0x10 };
        if version == 8 {
            out[0x10..0x14].copy_from_slice(&(named.len() as u32).to_be_bytes());
        }
        for (index, section) in std::iter::once(&&tables[..]).chain(sections).enumerate() {
            let at = first + index * 16;
            let start = out.len() as u32;
            out[at..at + 8].copy_from_slice(&words(&[start, section.len() as u32]));
            out.extend_from_slice(section);
        }
        out
    }

    pub fn language(version: u32, texts: &[String]) -> Vec<u8> {
        let mut section = vec![0; 4];
        for text in texts {
            section.extend(text.encode_utf16().chain([0]).flat_map(u16::to_be_bytes));
        }
        file(version, 0, &[], &[], &[&[0; 4], &section])
    }

    /// A character with `count` upgrades, the names' texts first, then the
    /// descriptions' and the paths', and pictures for the first `pictures`.
    fn character(version: u32, game: &Game, count: usize, pictures: usize) -> Vec<u8> {
        let mut build = Build::new(version);
        let old = build.add("OpDefineMacro", "A macro no longer used", &[]);
        let used = build.add("OpDefineMacro", game.macros[0], &[]);
        let texts: Vec<u32> = (0..count * 2 + 4).map(|_| build.add(TEXT, "a text", &[])).collect();
        let sprites: Vec<u32> = (0..pictures)
            .map(|at| {
                let source = build.add(SPRITE_SOURCE, &format!("Made\\Up/Sample_{at}.png"), &[]);
                build.add(SPRITE, "a sprite", &[(game.sprite_source, source)])
            })
            .collect();
        let names = build.set(&texts[..count]);
        // The same parameter of another macro doesn't count.
        build.parameter(old, "unlock names", sprites[0]);
        build.parameter(used, "unlock names", names);
        let descriptions = build.set(&texts[count..count * 2]);
        build.parameter(used, "unlock descriptions", descriptions);
        let images = build.set(&sprites);
        build.parameter(used, "unlock images", images);
        for (at, name) in ["path 1 name", "path 1 desc", "path 2 name", "path 2 desc"].into_iter().enumerate() {
            build.parameter(used, &format!("upgrade {name}"), texts[count * 2 + at]);
        }
        build.finish()
    }

    fn sample_texts(count: usize, word: &str) -> Vec<String> {
        let names = (1..=count).map(|at| format!("{word} name {at}\n"));
        let descriptions = (1..=count).map(|at| format!("{word} \"text\" {at}, press ]"));
        names.chain(descriptions).chain(["one", "about one", "two", "about two"].map(|text| format!("{word} {text}"))).collect()
    }

    pub fn put(root: &Path, files: &[(&str, Vec<u8>)]) {
        for (name, bytes) in files {
            let path = root.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, bytes).unwrap();
        }
    }

    pub fn temporary(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("omoio-portraits-{}-upgrades-{name}", std::process::id()))
    }

    #[test]
    fn every_upgrade_has_its_place_and_price() {
        let of = |id, count| places(id, count).unwrap();
        let regular = of(16, 13);
        assert_eq!(regular.iter().map(|place| place.price).collect::<Vec<_>>(), [0, 1, 2, 3, 4, 5, 6, 4, 5, 6, 7, 8, 8]);
        assert_eq!(regular[6], Place { kind: Kind::Path(1), order: 3, price: 6 });
        assert_eq!(regular[7], Place { kind: Kind::Path(2), order: 1, price: 4 });
        assert_eq!((regular[10].kind, regular[11].kind, regular[12].kind), (Kind::SoulGem, Kind::WowPow(2012), Kind::WowPow(2013)));
        let half = of(2014, 8);
        assert_eq!(half.iter().map(|place| place.price).collect::<Vec<_>>(), [0, 1, 2, 3, 4, 3, 4, 5]);
        assert_eq!((half[2].kind, half[3].kind, half[6].kind), (Kind::Basic, Kind::Path(1), Kind::Path(2)));
        // Counts no character of the games has.
        assert!([(16, 8), (16, 10), (16, 15), (1014, 11), (1014, 9)].into_iter().all(|(id, count)| places(id, count).is_none()));
    }

    #[test]
    fn a_script_of_every_version_gives_its_lists() {
        for (version, game) in [(5, &SPYROS_ADVENTURE_WII), (6, &GIANTS), (8, &TRAP_TEAM)] {
            let lists = Lists::read(&character(version, game, 11, 2), game).unwrap();
            assert_eq!(lists.names, (0..11).collect::<Vec<_>>(), "version {version}");
            assert_eq!(lists.descriptions, (11..22).collect::<Vec<_>>());
            assert_eq!((lists.paths, lists.texts), ([(22, 23), (24, 25)], 26));
            assert_eq!(lists.pictures, [Some("Made\\Up/Sample_0.png".to_string()), Some("Made\\Up/Sample_1.png".to_string())]);
            assert_eq!(texts(&language(version, &["É, ok".to_string(), String::new(), "b".to_string()])).unwrap(), ["É, ok", "", "b"]);
        }
        // A villain's script has no such parameters.
        assert_eq!(Lists::read(&Build::new(8).finish(), &TRAP_TEAM), None);
        assert_eq!(Lists::read(b"not a script", &GIANTS), None);
    }

    #[test]
    fn buttons_are_named_as_each_game_draws_them() {
        assert_eq!(GIANTS.worded(" [ ] {\n", ""), "{attack1} {attack2} {attack3}");
        assert_eq!(TRAP_TEAM.worded("] { } [", "["), "{attack1} {attack2} {attack3} {jump}");
        // A translation kept from Giants, where [ was the first attack.
        assert_eq!(TRAP_TEAM.worded("Hold [", "Hold ]"), "Hold {attack1}");
    }

    #[test]
    fn json_escapes_what_it_must() {
        assert_eq!(quoted("a \"b\" \\ c\nd\u{1}é"), r#""a \"b\" \\ c\nd\u0001é""#);
    }

    #[test]
    fn a_picture_is_found_by_the_file_it_was_made_from() {
        let name = "C:/tfb/build/ps3/Made/Up/Sample_1.png/0x0123abcd.png.igb.tex.igz";
        assert_eq!(source(name).as_deref(), Some("made/up/sample_1.png"));
        assert_eq!(source("c:/tfb/build/wii/made/up/line.wav/0x0123abcd.wav.enc"), None);
    }

    #[test]
    fn trap_teams_characters_are_written_with_their_icons() {
        let game = temporary("trap-team");
        let picture = |format: u32, block: usize| igz_tests::build(8, None, format, 8, 4, &vec![0xff; block * 2]);
        let bld = |count, pictures, danish: &[String]| {
            let script = character(8, &TRAP_TEAM, count, pictures);
            build_trap_team(&[("level.bld", &script), ("ENGLISH.pak", &language(8, &sample_texts(count, "English"))), ("DANISH.pak", &language(8, danish))])
        };
        let icons = build_trap_team(&[
            ("C:/tfb/build/ps3/made/up/sample_0.png/0x00000001.png.igb.tex.igz", &picture(crate::DXT1_PS3, 8)),
            ("C:/tfb/build/ps3/made/up/sample_1.png/0x00000002.png.igb.tex.igz", &picture(crate::DXT5_PS3[1], 16)),
            ("C:/tfb/build/ps3/made/up/sample_2.png/0x00000003.png.igb.tex.igz", &picture(0x1234_5678, 16)),
        ]);
        let mut prices = Build::new(8);
        let used = prices.add("OpDefineMacro", "Minion - Define Upgrade Costs", &[]);
        for number in 1..=9u32 {
            let stack = prices.add("RHSValueStack", "", &[(0x24, number * 10)]);
            let value = prices.add("ValueRHSVariant", "", &[(8, stack)]);
            let name = prices.string(&format!("upgrade ({number})"));
            prices.add(PARAMETER, "parameter", &[(PARAMETER_NAME, name), (PARAMETER_VALUE, value), (PARAMETER_MACRO, used)]);
        }
        let empty = Build::new(8).finish();
        put(
            &game.join("PS3_GAME/USRDIR/character"),
            &[
                ("016_sample.bld", bld(13, 12, &sample_texts(13, "Dansk"))),
                ("016_sample.arc", icons),
                // A variant, whose own file isn't used, and music.
                ("016_sample_dark.bld", bld(11, 1, &[])),
                ("016_musicmini.bld", b"not an archive".to_vec()),
                // A swapper's half, its Danish texts short of one.
                ("1014_other_bot.bld", bld(8, 1, &sample_texts(7, "Dansk"))),
                // A villain with the half's number.
                ("1014_villain.bld", build_trap_team(&[("level.bld", &empty)])),
                // Two characters with one number, and one that doesn't read.
                ("020_first.bld", bld(11, 1, &[])),
                ("020_second.bld", bld(11, 1, &[])),
                ("021_broken.bld", b"IGA\x1a".to_vec()),
                ("475_life_harvester.bld", bld(11, 1, &[])),
                // Sidekicks, under the numbers of their files.
                ("495_mini_other.bld", bld(11, 1, &[])),
                ("505_mini_sample.bld", bld(11, 1, &[])),
                ("init_setup.bld", build_trap_team(&[("level.bld", &prices.finish())])),
            ],
        );
        let folder = game.join("pictures");
        std::fs::create_dir_all(&folder).unwrap();
        let characters = Characters::find(&game, &TRAP_TEAM).unwrap();
        assert_eq!(characters.count(), 6);
        let mut done = 0;
        assert_eq!(characters.write(&folder, Some("da"), &mut || done += 1), Ok(6));
        assert_eq!(done, 6);
        let written = std::fs::read_to_string(folder.join(FILE)).unwrap();
        let lines: Vec<&str> = written.lines().collect();
        assert_eq!((lines[0], lines.len()), ("{\"version\":1,\"characters\":[", 8));
        let ids: Vec<&str> = lines[1..7].iter().map(|line| line[6..].split_once(',').unwrap().0).collect();
        assert_eq!(ids, ["16", "28", "416", "505", "510", "1014"]);
        // Dark Spyro has Spyro's, icons and all.
        assert_eq!(lines[2][10..], lines[1][10..]);
        assert!(lines[1].starts_with(
            r#"{"id":16,"language":"da","paths":[{"name":"Dansk one","description":"Dansk about one"},{"name":"Dansk two","description":"Dansk about two"}],"upgrades":[{"kind":"basic","order":1,"name":"Dansk name 1","description":"Dansk \"text\" 1, press {attack1}","price":10,"icon":"upgrades/16-1.png"},"#
        ));
        assert!(lines[1].contains(r#"{"kind":"path","path":2,"order":1,"name":"Dansk name 8","description":"Dansk \"text\" 8, press {attack1}","price":50}"#));
        // The twelfth has a picture named, which isn't in the archive; the
        // thirteenth has none, so it is no upgrade.
        assert!(lines[1].ends_with(r#"{"kind":"wow_pow","year":2012,"order":1,"name":"Dansk name 12","description":"Dansk \"text\" 12, press {attack1}","price":90}]},"#));
        assert!(lines[6].starts_with(r#"{"id":1014,"language":"en","#));
        let icon = |name: &str| std::fs::metadata(folder.join(FOLDER).join(name)).is_ok();
        assert_eq!((icon("16-1.png"), icon("16-2.png"), icon("16-3.png"), icon("1014-1.png")), (true, true, false, false));
        std::fs::remove_dir_all(game).unwrap();
    }

    #[test]
    fn spyros_adventure_on_the_wii_has_its_prices_in_a_set() {
        let game = temporary("wii");
        let mut prices = Build::new(5);
        let values: Vec<u32> = (1..=8).map(|number| prices.add("ValueInfo", "a price", &[(0x20, number * 100)])).collect();
        let items = prices.objects.len() as u32 + 0x24;
        let fields: Vec<(usize, u32)> = [(8, 8), (0x14, items)].into_iter().chain(values.iter().enumerate().map(|(at, &value)| (0x24 + at * 4, value))).collect();
        let list = prices.add("ScriptSetList", "", &fields);
        prices.add(SET, "Minion_UpgradeCosts", &[(SET_LIST, list)]);
        let bld = build_wii(&[("level.bld", &character(5, &SPYROS_ADVENTURE_WII, 11, 1))], ("ENGLISH.pak", &language(5, &sample_texts(11, "English"))));
        put(
            &game.join("DATA/files"),
            &[
                ("character/016_Sample.bld", bld),
                ("permanent/global.bld", build_wii(&[("level.bld", &prices.finish())], ("ENGLISH.pak", b"words"))),
            ],
        );
        // Omoio gives the folder DATA, or the one above it.
        for given in [game.join("DATA"), game.clone()] {
            let characters = Characters::find(&given, &SPYROS_ADVENTURE_WII).unwrap();
            assert_eq!(characters.write(&game, Some("xx"), &mut || ()), Ok(3));
            let written = std::fs::read_to_string(game.join(FILE)).unwrap();
            assert!(written.contains(r#""kind":"soul_gem","order":1,"name":"English name 11","description":"English \"text\" 11, press {attack2}","price":800}"#));
        }
        std::fs::remove_dir_all(game).unwrap();
    }

    #[test]
    fn an_icon_without_a_size_is_no_icon() {
        // Enough pixels for 1024 x 4 in every format.
        let pixels = vec![0xff; 1024 * 8];
        let ps3 = |width, height| icon(&igz_tests::build(8, None, crate::DXT5_PS3[1], width, height, &pixels));
        let wii = |width, height| icon(&igz_tests::build_wii(&[("", 1, width, height, &pixels)]));
        for icon in [&ps3 as &dyn Fn(u16, u16) -> _, &wii] {
            let size = |width, height| icon(width, height).map(|(rgba, width, height): (Vec<u8>, _, _)| (rgba.len(), width, height));
            assert_eq!(size(8, 4), Some((8 * 4 * 4, 8, 4)));
            for (width, height) in [(0, 4), (4, 0), (0, 0), (0, 512), (512, 0)] {
                assert_eq!(size(width, height), None, "{width} x {height}");
            }
            // One row of 1024 leaves none once it is shrunk.
            assert_eq!(size(1024, 1), None);
        }
    }

    #[test]
    fn a_copy_without_the_characters_has_no_upgrades() {
        let game = temporary("none");
        put(&game, &[("PS3_GAME/USRDIR/misc/ui_collection_champions.bld", b"IGA".to_vec())]);
        assert!(Characters::find(&game, &GIANTS).is_none());
        std::fs::remove_dir_all(game).unwrap();
    }
}
