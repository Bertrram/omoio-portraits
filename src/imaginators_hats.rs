//! The hats of SuperChargers and Imaginators: what each does and a picture
//! of it, which is drawn from the hat's own model as the older games' are.
//!
//! Every hat a figure can wear is a `CHatCollectibleTracker` in
//! `LooseData/CollectibleTrackers.igz` of `archives/permanent.pak`, with the
//! number a figure keeps it by, the hat it is (a file, and an object in it),
//! and a list of `CCharacterAttribute`, each a number for the stat and an
//! amount. The stats' numbers are those of the game's own list of them,
//! `ECharacterAttribute`, whose names are in its program. The hats' names are
//! in `CollectibleTrackers_<language>.lng`, each text with the name of the
//! tracker and of the field it is for. The headgear made for created
//! characters is another kind of tracker, without such a number, and isn't
//! read.
//!
//! The numbers are the older games': 220 of the 246 Imaginators shares
//! with Trap Team have the same name in both to the letter, and the others are
//! the same hats in other words. SuperChargers has the same 266 hats by the
//! same numbers.
//!
//! The two games keep all of this alike, but for where the last three of a
//! tracker's fields are and the numbers of the stats (see `Layout`).
//!
//! A hat's file is an archive of its own, `archives/<file>.pak`. Its `CHat`
//! names the model, an `igModelData`: draw calls, each with a material, the
//! corners and the triangles, and for some of them the transform that moves
//! them into place, counted from 1. A corner's place is four signed 16-bit
//! numbers, the first three divided by the fourth, with up along x; a normal
//! is three of ten bits; a place on the picture is two half floats.
//!
//! A material, in a file of its own, is a list of commands for the graphics
//! chip with the things they name beside it. Those read here set a picture
//! in a slot (0 the colours, 2 the polish, in the green, and how much is
//! metal, in the blue, 5 how much it shines by itself) and the tint.
//! Pictures many models share are in `permanent.pak` or
//! `permanent_cafe.pak`.
//!
//! A material that sways uses the corners' colours for how far each moves,
//! so they aren't drawn as colours. One with a sheen has five colours it
//! goes through as it turns away.
//!
//! SuperChargers has a flat picture of each hat too, 96 pixels square, in
//! `archives/CollectibleTrackerIcons.pak`: a tracker names a material there,
//! and that the picture. All 265 hats drawn from their models are the ones
//! in those pictures (checked by eye), but for some colours: the Runic
//! Headband's runes and the Hedgehog Hat's brim are white here, as their
//! materials set no tint.
//!
//! All of this was worked out from the games' files, 30 and 31 December
//! 2026.

use crate::copy::Copy;
use crate::hat_pictures::{centred, sensible, write_each, MOST_PARTS, NOTHING_SHOWN, NOT_READ};
use crate::hats::{line, write_list, Bonus};
use crate::igz::{self, Objects};
use crate::output::{Output, Shown};
use crate::pak;
use crate::render::{draw, Cover, Look, Part, Sheen, Texture};
use crate::upgrades::{by_path, ENGLISH};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::rc::Rc;
use std::sync::Mutex;

pub const IGZ: &str = ".igz";
pub const TRACKERS: &str = "CollectibleTrackers";
const TRACKER: &str = "CHatCollectibleTracker";
/// Where any tracker has the material of its flat picture.
pub const TRACKER_ICON: usize = 0x0c;
/// From where a tracker's hat is.
const TRACKER_ATTRIBUTES: usize = 0x08;
const TRACKER_NUMBER: usize = 0x0c;
const ATTRIBUTE: usize = 0x08;
const AMOUNT: usize = 0x0c;

/// What differs between the two games.
pub struct Layout {
    /// Where a tracker has its hat, with what it adds and its number after.
    hat: usize,
    /// Where it has the material of the hat's flat picture, for the one hat
    /// without a model. Imaginators' hasn't been looked for.
    icon: Option<usize>,
    /// The four stats the older games have too, by their numbers here and
    /// the names `hats.json` has for them, in the order the games show them.
    stats: [(u32, &'static str); 4],
    /// And those the older games' hats don't add to: health, and how much harder
    /// a critical hit is.
    more_stats: [(u32, &'static str); 2],
}

/// Its stats' numbers are not Imaginators': 41 is a critical hit here and
/// speed there.
pub const SUPERCHARGERS: Layout = Layout {
    hat: 0x78,
    icon: Some(TRACKER_ICON),
    stats: [(41, "critical"), (3, "armor"), (40, "speed"), (35, "elemental")],
    more_stats: [(1, "health"), (54, "critical_damage")],
};
pub const IMAGINATORS: Layout = Layout {
    hat: 0x90,
    icon: None,
    stats: [(43, "critical"), (3, "armor"), (41, "speed"), (36, "elemental")],
    more_stats: [(1, "health"), (56, "critical_damage")],
};
/// The archive of the flat pictures.
pub const ICONS: &str = "archives/CollectibleTrackerIcons.pak";
const IMAGE: &str = "image";
/// Wider or higher than any of them. A square around a damaged size would
/// fill the memory.
const MOST_WIDE: usize = 1024;
/// More than any hat adds, so a number read from the wrong place is told.
const MOST: f32 = 250.0;

const LOCALIZED: &str = "igLocalizedStringData";
const LOCALIZED_TEXT: usize = 0x08;
const LOCALIZED_OBJECT: usize = 0x0c;
const LOCALIZED_FIELD: usize = 0x10;
const FIELDS: &str = "metafield";
pub const HAT_NAME: &str = "CHatCollectibleTracker::_hatName";

const HAT: &str = "CHat";
const HAT_MODEL: usize = 0x08;
const MODEL: &str = "igModelData";
const MODEL_TRANSFORMS: usize = 0x30;
const MODEL_PARENTS: usize = 0x3c;
const MODEL_CALLS: usize = 0x48;
const MODEL_PLACED_BY: usize = 0x54;
const TRANSFORM_MATRIX: usize = 0x10;
/// Where the transform's own movement is, if it has one: a list of moments
/// of as many numbers each, those the flags say, in this order: a turn as a
/// quaternion, a place and a size.
const TRANSFORM_MOVES: usize = 0x50;
const MOVES_NUMBERS: usize = 0x18;
const MOVES_FLAGS: usize = 0x30;
const TURNS: u32 = 2;
const TRAVELS: u32 = 1;
const GROWS: u32 = 8;
const CALL_MATERIAL: usize = 0x30;
const CALL_CORNERS: usize = 0x34;
const CALL_TRIANGLES: usize = 0x38;
/// Where the chip's buffer keeps the buffer it is made from.
const BUFFER: usize = 0x0c;
const BUFFER_COUNT: usize = 0x08;
const BUFFER_BYTES: usize = 0x14;
const BUFFER_FORMAT: usize = 0x18;
const FORMAT_STRIDE: usize = 0x08;
const FORMAT_ELEMENTS: usize = 0x0c;
const ELEMENT: usize = 12;
/// What an element is for, and how its numbers are kept, by the pairs the
/// hats have.
const PLACE: (u8, u8) = (0, 0x23);
/// SWAP Force's places are three plain floats.
const PLAIN_PLACE: (u8, u8) = (0, 0x02);
const NORMAL: (u8, u8) = (1, 0x28);
const COLOUR: (u8, u8) = (4, 0x04);
const ON_PICTURE: (u8, u8) = (5, 0x2a);

const MATERIAL: &str = "igGraphicsMaterial";
const MATERIAL_FLAGS: usize = 0x18;
const WITH_HOLES: u32 = 0x10;
const SEEN_THROUGH: u32 = 0x20;
const MATERIAL_COMMANDS: usize = 0x24;
/// And more of them, a list for each way the material is drawn. Some of
/// those are missing.
const MATERIAL_MORE_COMMANDS: usize = 0x28;
const MATERIAL_THINGS: usize = 0x38;
const THINGS: usize = 0x14;
const TEXTURE: &str = "igGraphicsTexture";
const TEXTURE_IMAGE: usize = 0x10;
const SWAYING: &str = "CVertexWibbleParametersBundle";
const SHEEN: &str = "CIridescentParametersBundle";
const SHEEN_TIMES: usize = 0x10;
const SHEEN_ADDED: usize = 0x20;
const SHEEN_STRENGTH: usize = 0x34;
const SHEEN_COLOURS: usize = 0x40;
const VALUES: &str = "igShaderConstantValueList";
const ADDITIVE: &str = "standard__additive";
/// The commands with more than one word after them.
const SET_PICTURE: u32 = 0x0e;
const SET_SAMPLER: u32 = 0x0f;
const SET_COLOUR: u32 = 0x1f;
const SET_MATRIX: u32 = 0x20;
const SET_NUMBERS: u32 = 0x1c;
/// How much of a gleam a fully polished part has.
pub const GLEAM: f32 = 0.35;
/// The slots of a material's pictures.
pub const COLOURS: u32 = 0;
pub const POLISH: u32 = 2;
pub const SHINE: u32 = 5;

/// A hat as the game's list has it.
struct Hat {
    name: String,
    /// Its archive's name.
    file: String,
    /// The material of its flat picture.
    icon: Option<String>,
    /// Each stat's number and amount.
    adds: Vec<(u32, u32)>,
}

pub struct Hats<'a> {
    copy: Copy,
    paths: HashMap<String, usize>,
    /// `permanent.pak`, which has some of the pictures.
    permanent: &'a pak::Pak<'a>,
    layout: &'static Layout,
    language: &'static str,
    hats: BTreeMap<u32, Hat>,
}

impl<'a> Hats<'a> {
    /// None for a copy whose list of hats doesn't read.
    pub fn find(game: &Path, permanent: &'a pak::Pak<'a>, layout: &'static Layout, language: Option<&str>) -> Option<Self> {
        let copy = Copy::open(game).ok()?;
        let paths = by_path(&copy, "");
        let (language, hats) = read(permanent, layout, language)?;
        Some(Hats { copy, paths, permanent, layout, language, hats })
    }

    pub fn count(&self) -> usize {
        self.hats.len()
    }

    /// Writes the pictures and `hats.json`, telling `done` as each picture
    /// is finished. Only a folder that can't be written to is an error.
    pub fn write(self, out: &mut Output, done: &(dyn Fn() + Sync)) -> Result<(), String> {
        let copy = Mutex::new(self.copy);
        let whole = |path: &str| {
            let index = *self.paths.get(&path.to_ascii_lowercase()).ok_or(NOT_READ)?;
            copy.lock().map_err(|_| NOT_READ.to_string())?.whole(index)
        };
        let cafe = whole("archives/permanent_cafe.pak").unwrap_or_default();
        let cafe = pak::open(&cafe);
        let shared: Vec<&pak::Pak> = std::iter::once(self.permanent).chain(cafe.as_ref().ok()).collect();
        let hats: Vec<(u32, &Hat)> = self.hats.iter().map(|(&number, hat)| (number, hat)).collect();
        write_each(
            &hats,
            |hat| {
                let own = whole(&format!("archives/{}.pak", hat.file))?;
                let own = pak::open(&own)?;
                match model(&[&[&own], shared.as_slice()].concat(), &hat.file) {
                    Some(parts) => draw(&parts).ok_or_else(|| NOTHING_SHOWN.to_string()),
                    None => hat.icon.as_ref().and_then(|icon| flat(&pak::open(&whole(ICONS).ok()?).ok()?, icon)).ok_or_else(|| NOT_READ.to_string()),
                }
            },
            out,
            done,
        )?;
        write_list(out, self.language, self.hats.iter().map(|(&number, hat)| hat.line(number, self.layout)))
    }
}

impl Hat {
    fn line(&self, number: u32, layout: &Layout) -> String {
        let adds = |stats: &[(u32, &'static str)]| -> Vec<Bonus> {
            stats.iter().filter_map(|&(stat, name)| Some((name, self.adds.iter().find(|adds| adds.0 == stat)?.1))).collect()
        };
        full_line(number, &self.name, &adds(&layout.stats), &adds(&layout.more_stats), None)
    }
}

/// A hat's line. One that adds only to stats the older games don't have says
/// nothing of the four they do, so that it isn't taken for one that adds
/// nothing.
pub fn full_line(number: u32, name: &str, bonuses: &[Bonus], more: &[Bonus], place: Option<&str>) -> String {
    line(number, name, (!bonuses.is_empty() || more.is_empty()).then_some(bonuses), more, place)
}

/// A file of one of the archives, the first that has it.
pub fn file(archives: &[&pak::Pak], name: &str) -> Option<Vec<u8>> {
    archives.iter().find_map(|archive| {
        let file = archive.files.iter().find(|file| file.name.rsplit(['/', '\\']).next().is_some_and(|last| last.eq_ignore_ascii_case(name)))?;
        archive.read(file).ok()
    })
}

/// The hats by their numbers, with their names in `language` or in English,
/// and which. One whose name or stats don't read is left out, and so are
/// two with one number, as either could be the figure's.
fn read(permanent: &pak::Pak, layout: &Layout, language: Option<&str>) -> Option<(&'static str, BTreeMap<u32, Hat>)> {
    let trackers = file(&[permanent], &format!("{TRACKERS}{IGZ}"))?;
    let trackers = Objects::read(&trackers)?;
    let (language, names) = language.and_then(|wanted| texts(permanent, wanted, HAT_NAME)).or_else(|| texts(permanent, ENGLISH, HAT_NAME))?;
    let mut hats = BTreeMap::new();
    let mut twice = Vec::new();
    for (object, tracker) in trackers.named()?.into_iter().filter(|&(_, tracker)| trackers.kind(tracker) == Some(TRACKER)) {
        let hat = || {
            let name = names.get(object).map(|name| name.trim()).filter(|name| !name.is_empty())?;
            let (file, _) = trackers.outside(tracker, layout.hat)?;
            let icon = layout.icon.and_then(|icon| Some(trackers.outside(tracker, icon)?.0.to_string()));
            Some(Hat { name: name.to_string(), file: file.to_string(), icon, adds: adds(&trackers, tracker + layout.hat)? })
        };
        let number = trackers.word(tracker, layout.hat + TRACKER_NUMBER)?;
        if let Some(hat) = hat() {
            if hats.insert(number, hat).is_some() {
                twice.push(number);
            }
        }
    }
    hats.retain(|number, _| !twice.contains(number));
    (!hats.is_empty()).then_some((language, hats))
}

/// What the tracker whose hat is at `hat` adds.
fn adds(trackers: &Objects, hat: usize) -> Option<Vec<(u32, u32)>> {
    let Some(list) = trackers.object(hat, TRACKER_ATTRIBUTES) else {
        return Some(Vec::new());
    };
    let amount = |amount: f32| (amount.fract() == 0.0 && (1.0..=MOST).contains(&amount)).then_some(amount as u32);
    trackers.list(list)?.into_iter().map(|one| Some((trackers.word(one, ATTRIBUTE)?, amount(trackers.float(one, AMOUNT)?)?))).collect()
}

/// The texts for one field in a language, such as the hats' names, by the
/// names of their trackers.
pub fn texts(permanent: &pak::Pak, wanted: &str, field: &str) -> Option<(&'static str, HashMap<String, String>)> {
    let &(language, _) = crate::upgrades::LANGUAGES.iter().find(|(code, _)| *code == wanted)?;
    let short = if language == "es-mx" { "mx" } else { language };
    let texts = file(&[permanent], &format!("{TRACKERS}_{short}.lng"))?;
    let texts = Objects::read(&texts)?;
    let fields: Vec<&str> = texts.outside_names().filter(|&(space, _)| space == FIELDS).map(|(_, field)| field).collect();
    let is_wanted = |text: usize| texts.word(text, LOCALIZED_FIELD).and_then(|number| fields.get((number & 0x7fff_ffff) as usize)) == Some(&field);
    let named = texts.of_kind(LOCALIZED).filter(|&text| is_wanted(text));
    Some((language, named.filter_map(|text| Some((texts.outside(text, LOCALIZED_OBJECT)?.1.to_string(), texts.text(text, LOCALIZED_TEXT)?.to_string()))).collect()))
}

/// A flat picture, by its material's name.
pub fn flat(icons: &pak::Pak, material: &str) -> Option<Shown> {
    let material = file(&[icons], &format!("{material}{IGZ}"))?;
    let material = Objects::read(&material)?;
    let picture = material.outside_in(IMAGE).next()?;
    square(icons, picture)
}

/// The picture of this name in the archive, in the middle of a square. A few
/// are wider than they are high, such as SWAP Force's ship in a bottle.
pub fn square(icons: &pak::Pak, picture: &str) -> Option<Shown> {
    let (rgba, width, height) = super::shown(&igz::read(&file(&[icons], &format!("{picture}{IGZ}"))?)?).ok()?;
    let side = width.max(height);
    (side <= MOST_WIDE).then(|| (centred(&super::squared(&rgba, width, height), side), side, side))
}

/// The hat's model, turned so that up is along y, from its own archive, the
/// first, and those with the pictures it shares.
fn model(archives: &[&pak::Pak], hat: &str) -> Option<Vec<Part>> {
    let hat = file(&archives[..1], &format!("{hat}{IGZ}"))?;
    let hat = Objects::read(&hat)?;
    let path = hat.text(hat.of_kind(HAT).next()?, HAT_MODEL)?;
    let name = path.rsplit(['\\', '/']).next()?.rsplit_once('.')?.0;
    let bytes = file(&archives[..1], &format!("{name}{IGZ}"))?;
    let objects = Objects::read(&bytes)?;
    let mut textures = HashMap::new();
    let mut parts = Vec::new();
    for model in objects.of_kind(MODEL) {
        let transforms = transforms(&objects, model)?;
        let placed_by = objects.numbers(model, MODEL_PLACED_BY)?;
        for (index, call) in objects.members(model, MODEL_CALLS)?.into_iter().enumerate() {
            let transform = match placed_by.get(index) {
                Some(0) | None => None,
                Some(&number) => Some(transforms.get(number as usize - 1)?),
            };
            let (file_name, material) = objects.outside(call, CALL_MATERIAL)?;
            let (look, sways) = look(archives, file_name, material, &mut textures)?;
            let buffer = |kept: usize| objects.object(objects.object(call, kept)?, BUFFER);
            let mut part = part(&objects, buffer(CALL_CORNERS)?, buffer(CALL_TRIANGLES)?, transform, look)?;
            if sways {
                part.colours.clear();
            }
            parts.push(part);
            if parts.len() > MOST_PARTS {
                return None;
            }
        }
    }
    for part in &mut parts {
        part.places.iter_mut().chain(&mut part.normals).for_each(|place| *place = upright(*place));
    }
    sensible(parts)
}

/// From up, front and side, as the game has them.
pub fn upright([up, front, side]: [f32; 3]) -> [f32; 3] {
    [side, up, front]
}

/// Rows of a matrix a place is multiplied by from the left.
pub type Matrix = [[f32; 4]; 4];
pub const IDENTITY: Matrix = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

/// Each transform of the model with those of the ones it hangs from.
fn transforms(objects: &Objects, model: usize) -> Option<Vec<Matrix>> {
    let parents = objects.numbers(model, MODEL_PARENTS)?;
    let mut all: Vec<Matrix> = Vec::new();
    for (index, transform) in objects.members(model, MODEL_TRANSFORMS)?.into_iter().enumerate() {
        let mut own = matrix(objects, transform, TRANSFORM_MATRIX)?;
        // What moves is drawn where it starts. Its own matrix says nothing
        // of that: the Crystal Hat's crystals are put together only here.
        if let Some(moves) = objects.object(transform, TRANSFORM_MOVES) {
            own = first_moment(objects, moves)?;
        }
        all.push(match parents.get(index) {
            Some(0) | None => own,
            // One always comes after the one it hangs from.
            Some(&parent) => both(&own, all.get(parent as usize - 1)?),
        });
    }
    Some(all)
}

/// The four rows of four floats a field starts.
pub fn matrix(objects: &Objects, object: usize, field: usize) -> Option<Matrix> {
    let mut rows = IDENTITY;
    for (row, numbers) in rows.iter_mut().enumerate() {
        for (column, number) in numbers.iter_mut().enumerate() {
            *number = objects.float(object, field + row * 16 + column * 4)?;
        }
    }
    Some(rows)
}

/// `own` done first and then `above`.
pub fn both(own: &Matrix, above: &Matrix) -> Matrix {
    own.map(|row| [0, 1, 2, 3].map(|column| (0..4).map(|at| row[at] * above[at][column]).sum()))
}

fn first_moment(objects: &Objects, moves: usize) -> Option<Matrix> {
    let flags = objects.word(moves, MOVES_FLAGS)?;
    let numbers = objects.object(moves, MOVES_NUMBERS)?;
    let mut at = 0;
    let mut take = |flag: u32, count: usize| -> Option<Option<Vec<f32>>> {
        if flags & flag == 0 {
            return Some(None);
        }
        let taken = (at..at + count).map(|index| objects.float(numbers, index * 4)).collect::<Option<Vec<_>>>()?;
        at += count;
        Some(Some(taken))
    };
    let (turn, place, size) = (take(TURNS, 4)?, take(TRAVELS, 3)?, take(GROWS, 3)?);
    let mut matrix = IDENTITY;
    // Which way round a turn goes is told by the Miniature Skylands Hat's
    // propeller, which only this way stays on its axle as it spins.
    if let Some([x, y, z, w]) = turn.as_deref() {
        matrix[0][..3].copy_from_slice(&[1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)]);
        matrix[1][..3].copy_from_slice(&[2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)]);
        matrix[2][..3].copy_from_slice(&[2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)]);
    }
    for (row, size) in size.iter().flatten().enumerate() {
        matrix[row].iter_mut().for_each(|number| *number *= size);
    }
    if let Some(place) = place {
        matrix[3][..3].copy_from_slice(&place);
    }
    Some(matrix)
}

fn moved(place: [f32; 3], one: f32, by: &Matrix) -> [f32; 3] {
    [0, 1, 2].map(|column| (0..3).map(|row| place[row] * by[row][column]).sum::<f32>() + one * by[3][column])
}

/// A part from its buffers of corners and of triangles.
pub fn part(objects: &Objects, corners: usize, triangles: usize, transform: Option<&Matrix>, look: Look) -> Option<Part> {
    let count = objects.word(corners, BUFFER_COUNT)? as usize;
    let format = objects.object(corners, BUFFER_FORMAT)?;
    let stride = objects.word(format, FORMAT_STRIDE)? as usize;
    let bytes = objects.numbered_block(corners, BUFFER_BYTES)?;
    // A damaged count of corners that take no room would fill the memory.
    if count > bytes.len().checked_div(stride)? {
        return None;
    }
    let at = |(what, kept): (u8, u8)| {
        let elements = objects.block(format, FORMAT_ELEMENTS)?;
        let element = elements.chunks_exact(ELEMENT).find(|element| (element[4], element[0], element[5]) == (what, kept, 0))?;
        Some(usize::from(u16::from_be_bytes([element[8], element[9]])))
    };
    let half = |at: usize| Some(u16::from_be_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
    let word = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    let each = |offset: usize| (0..count).map(move |index| index * stride + offset);
    let plain = at(PLAIN_PLACE);
    let places = each(plain.or_else(|| at(PLACE))?).map(|at| {
        if plain.is_some() {
            let place = [word(at)?, word(at + 4)?, word(at + 8)?].map(f32::from_bits);
            return place.iter().all(|number| number.is_finite()).then_some(place);
        }
        let [x, y, z, whole] = [half(at)?, half(at + 2)?, half(at + 4)?, half(at + 6)?].map(|number| f32::from(number as i16));
        (whole != 0.0).then(|| [x / whole, y / whole, z / whole])
    });
    let normals = each(at(NORMAL)?).map(|at| {
        let packed = word(at)?;
        // Ten bits with their sign, moved to the top and back down.
        Some([22, 12, 2].map(|up| ((packed << up) as i32 >> 22) as f32 / 511.0))
    });
    let on_picture = each(at(ON_PICTURE)?).map(|at| Some([half_float(half(at)?), half_float(half(at + 2)?)]));
    let mut places = places.collect::<Option<Vec<_>>>()?;
    let mut normals = normals.collect::<Option<Vec<_>>>()?;
    if let Some(transform) = transform {
        places.iter_mut().for_each(|place| *place = moved(*place, 1.0, transform));
        normals.iter_mut().for_each(|normal| *normal = moved(*normal, 0.0, transform));
    }
    let colours = match at(COLOUR) {
        Some(offset) => each(offset).map(|at| Some(word(at)?.to_le_bytes().map(|byte| f32::from(byte) / 255.0))).collect::<Option<Vec<_>>>()?,
        None => Vec::new(),
    };
    let numbers = objects.numbered_block(triangles, BUFFER_BYTES)?.get(..objects.word(triangles, BUFFER_COUNT)? as usize * 2)?;
    let triangles: Vec<[u16; 3]> = numbers.chunks_exact(6).map(|three| [0, 2, 4].map(|at| u16::from_be_bytes([three[at], three[at + 1]]))).collect();
    if triangles.iter().flatten().any(|&corner| usize::from(corner) >= count) {
        return None;
    }
    Some(Part { places, normals, colours, on_picture: on_picture.collect::<Option<_>>()?, triangles, look })
}

fn half_float(half: u16) -> f32 {
    let sign = if half >> 15 == 1 { -1.0 } else { 1.0 };
    let (power, part) = (i32::from(half >> 10 & 0x1f), f32::from(half & 0x3ff) / 1024.0);
    sign * if power == 0 { part * 2f32.powi(-14) } else { (1.0 + part) * 2f32.powi(power - 15) }
}

/// What a material sets, and all it needs for that: the picture in each slot, and the tint.
struct Set {
    things: Vec<usize>,
    pictures: HashMap<u32, String>,
    tint: Option<[f32; 4]>,
}

/// How a material looks, and whether it sways: the colours of its corners
/// then say how much each of them moves.
fn look(archives: &[&pak::Pak], file_name: &str, name: &str, textures: &mut HashMap<String, Option<Rc<Texture>>>) -> Option<(Look, bool)> {
    let bytes = file(archives, &format!("{file_name}{IGZ}"))?;
    let objects = Objects::read(&bytes)?;
    let (_, material) = objects.named()?.into_iter().find(|&(own, object)| own == name && objects.kind(object) == Some(MATERIAL))?;
    let set = set(&objects, material)?;
    let mut picture = |slot: u32| {
        let name = set.pictures.get(&slot)?;
        textures.entry(name.clone()).or_insert_with(|| texture(archives, name).map(Rc::new)).clone()
    };
    let flags = objects.word(material, MATERIAL_FLAGS)?;
    let cover = if flags & SEEN_THROUGH != 0 {
        if additive(&objects, &set.things) { Cover::Light } else { Cover::Through }
    } else if flags & WITH_HOLES != 0 {
        Cover::Holes
    } else {
        Cover::Solid
    };
    let look = Look { picture: picture(COLOURS), tint: set.tint.unwrap_or([1.0; 4]), cover, glow: 0.0, gleam: GLEAM, polish: picture(POLISH), shine: picture(SHINE), sheen: set.things.iter().find(|&&thing| objects.kind(thing) == Some(SHEEN)).and_then(|&thing| sheen(&objects, thing)), surroundings: None };
    let sways = set.things.iter().any(|&thing| objects.kind(thing) == Some(SWAYING));
    Some((look, sways))
}

pub fn texture(archives: &[&pak::Pak], name: &str) -> Option<Texture> {
    let picture = igz::read(&file(archives, &format!("{name}{IGZ}"))?)?;
    Some(Texture { rgba: super::rows(&picture).ok()?, width: picture.width, height: picture.height })
}

/// The colours of a material that change with how it is seen: five, and for
/// each step from one to the next what the turn is multiplied by and what is
/// added, so that the step ends where that makes 1.
pub fn sheen(objects: &Objects, thing: usize) -> Option<Sheen> {
    let mut colours = Vec::new();
    for index in 0..5 {
        let place = match index {
            0 => 0.0,
            step => (1.0 - objects.float(thing, SHEEN_ADDED + step * 4 - 4)?) / objects.float(thing, SHEEN_TIMES + step * 4 - 4)?,
        };
        let colour = [0, 4, 8].map(|channel| objects.float(thing, SHEEN_COLOURS + index * 16 + channel));
        colours.push((place, [colour[0]?, colour[1]?, colour[2]?]));
        if place > 0.999 {
            break;
        }
    }
    Some(Sheen { colours, strength: objects.float(thing, SHEEN_STRENGTH)? })
}

/// Whether the material's light is added to what is behind it.
fn additive(objects: &Objects, material: &[usize]) -> bool {
    let set = |value: usize| {
        let constant = objects.object(value, 0x08)?;
        Some(objects.text(constant, 0x08)? == ADDITIVE && objects.word(value, 0x0c)? >> 24 != 0)
    };
    material.iter().filter(|&&thing| objects.kind(thing) == Some(VALUES)).filter_map(|&list| things(objects, list)).flatten().any(|value| set(value) == Some(true))
}

/// The objects of a list that has them in itself.
fn things(objects: &Objects, list: usize) -> Option<Vec<usize>> {
    (0..objects.word(list, 0x08)? as usize).map(|index| objects.object(list, THINGS + index * 4)).collect()
}

fn set(objects: &Objects, material: usize) -> Option<Set> {
    let things = things(objects, objects.object(material, MATERIAL_THINGS)?)?;
    let mut found = Set { things, pictures: HashMap::new(), tint: None };
    follow(objects, objects.object(material, MATERIAL_COMMANDS)?, &mut found)?;
    for stream in objects.pointed(material, MATERIAL_MORE_COMMANDS)?.into_iter().flatten() {
        follow(objects, stream, &mut found)?;
    }
    Some(found)
}

/// Goes through a list of commands and keeps what no list before it set.
fn follow(objects: &Objects, stream: usize, found: &mut Set) -> Option<()> {
    let start = objects.object(stream, 0x24)?;
    let count = objects.word(stream, 0x28)? as usize / 4;
    let word = |at: usize| (at < count).then(|| objects.word(start, at * 4)).flatten();
    let mut at = 0;
    while let Some(command) = word(at) {
        match command {
            SET_PICTURE => {
                let (thing, slot) = (word(at + 1)?, word(at + 2)? >> 24);
                if let Some(&texture) = found.things.get(thing as usize).filter(|&&thing| objects.kind(thing) == Some(TEXTURE)) {
                    let name = objects.outside_name(texture, TEXTURE_IMAGE)?;
                    found.pictures.entry(slot).or_insert_with(|| name.to_string());
                }
                at += 3;
            }
            SET_SAMPLER => at += 3,
            SET_NUMBERS => at += 4,
            // Their numbers start on a multiple of 16 bytes, after four words
            // of what they are for.
            SET_COLOUR | SET_MATRIX => {
                let numbers = (at + 2).next_multiple_of(4) + 4;
                if command == SET_COLOUR {
                    let tint = [0, 1, 2, 3].map(|channel| word(numbers + channel).map(f32::from_bits));
                    found.tint.get_or_insert([tint[0]?, tint[1]?, tint[2]?, tint[3]?]);
                }
                at = numbers + if command == SET_COLOUR { 4 } else { 16 };
            }
            _ => at += 2,
        }
    }
    Some(())
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::igz::tests::{build_picture, build_with_memory};
    use crate::pak::tests::build_chunked;
    use crate::upgrades::tests::{put, temporary};

    const HANDLE: u32 = 0x8000_0000;
    /// A list, or a buffer, says its length with this bit too.
    const OWNED: u32 = 0x8000_0000;

    /// A file of the game's, its first object the list of those with a name.
    #[derive(Default)]
    pub struct Build {
        kinds: Vec<String>,
        strings: Vec<String>,
        outside: Vec<(u32, u32)>,
        memory: Vec<(u32, u32)>,
        objects: Vec<Vec<u8>>,
        at: u32,
        named: Vec<(u32, u32)>,
    }

    impl Build {
        pub fn new() -> Self {
            let mut build = Build::default();
            build.object("igObjectList", 0x40, &[]);
            build
        }

        fn block(&mut self, mut bytes: Vec<u8>) -> u32 {
            bytes.resize(bytes.len().next_multiple_of(4), 0);
            let at = self.at;
            self.at += bytes.len() as u32;
            self.objects.push(bytes);
            at
        }

        fn words(&mut self, words: &[u32]) -> u32 {
            self.block(words.iter().flat_map(|word| word.to_be_bytes()).collect())
        }

        pub fn text(&mut self, text: &str) -> u32 {
            self.block([text.as_bytes(), &[0]].concat())
        }

        pub fn object(&mut self, kind: &str, size: usize, fields: &[(usize, u32)]) -> u32 {
            let number = self.kinds.iter().position(|own| own == kind).unwrap_or_else(|| {
                self.kinds.push(kind.to_string());
                self.kinds.len() - 1
            });
            let mut object = vec![0; size];
            object[..4].copy_from_slice(&(number as u32).to_be_bytes());
            for &(at, value) in fields {
                object[at..at + 4].copy_from_slice(&value.to_be_bytes());
            }
            self.block(object)
        }

        pub fn name(&mut self, name: &str, object: u32) {
            let name = self.text(name);
            self.named.push((name, object));
        }

        /// The fields of a list `members` that a model keeps at `field`.
        fn list(&mut self, field: usize, members: &[u32]) -> [(usize, u32); 3] {
            let at = self.words(members);
            [(field, members.len() as u32), (field + 4, OWNED | members.len() as u32 * 4), (field + 8, at)]
        }

        /// A handle to an object of another file, or the number of a field.
        pub fn outside(&mut self, file: &str, object: &str, handle: bool) -> u32 {
            let mark = if handle { HANDLE } else { 0 };
            let first = self.strings.len() as u32;
            self.strings.extend([file.to_string(), object.to_string()]);
            let number = self.outside.iter().filter(|(name, _)| name & HANDLE == mark).count() as u32;
            self.outside.push((first | mark, first + 1));
            HANDLE | number
        }

        fn memory(&mut self, bytes: Vec<u8>) -> u32 {
            let size = bytes.len() as u32;
            let at = self.block(bytes);
            self.memory.push((size, at));
            self.memory.len() as u32 - 1
        }

        pub fn finish(mut self) -> Vec<u8> {
            let named = self.named.clone();
            let objects = self.words(&named.iter().map(|&(_, object)| object).collect::<Vec<_>>());
            let names = self.words(&named.iter().flat_map(|&(name, _)| [name, 0]).collect::<Vec<_>>());
            self.object("igNameList", 0x18, &[(0x08, named.len() as u32), (0x14, names)]);
            self.objects[0][0x08..0x0c].copy_from_slice(&(named.len() as u32).to_be_bytes());
            self.objects[0][0x14..0x18].copy_from_slice(&objects.to_be_bytes());
            let kinds: Vec<&str> = self.kinds.iter().map(String::as_str).collect();
            let strings: Vec<&str> = self.strings.iter().map(String::as_str).collect();
            build_with_memory(&kinds, &strings, &self.outside, None, &self.memory, &self.objects, &[], None)
        }
    }

    /// The list of hats: each with its tracker's name, its file, its number
    /// and what it adds.
    fn trackers(layout: &Layout, hats: &[(&str, &str, u32, &[(u32, f32)])]) -> Vec<u8> {
        let mut build = Build::new();
        for &(object, file, number, adds) in hats {
            let adds: Vec<u32> = adds.iter().map(|&(stat, amount)| build.object("CCharacterAttribute", 0x10, &[(ATTRIBUTE, stat), (AMOUNT, amount.to_bits())])).collect();
            let list = build.words(&adds);
            let list = build.object("CCharacterAttributeList", 0x18, &[(0x08, adds.len() as u32), (0x14, list)]);
            let hat = build.outside(file, "aHat", true);
            let icon = build.outside(&format!("icon_{file}"), "anIcon", true);
            let mut fields = vec![(layout.hat, hat), (layout.hat + TRACKER_ATTRIBUTES, list), (layout.hat + TRACKER_NUMBER, number)];
            fields.extend(layout.icon.map(|at| (at, icon)));
            let tracker = build.object(TRACKER, 0xa0, &fields);
            build.name(object, tracker);
        }
        // Headgear for a created character, which has no number.
        let other = build.object("CCYOSLootCollectibleTracker", 0xa0, &[(layout.hat + TRACKER_NUMBER, 77)]);
        build.name("Hat_other", other);
        build.finish()
    }

    /// A language file with a name for each tracker, and another text for it.
    fn language(names: &[(&str, &str)]) -> Vec<u8> {
        names_for(HAT_NAME, names)
    }

    /// The same for the names of another kind of tracker.
    pub fn names_for(field: &str, names: &[(&str, &str)]) -> Vec<u8> {
        let mut build = Build::new();
        let about = build.outside(FIELDS, "CHatCollectibleTracker::_description", false);
        let is_name = build.outside(FIELDS, field, false);
        for (object, name) in names {
            let object = build.outside(TRACKERS, object, true);
            for (field, text) in [(is_name, *name), (about, "A hat.")] {
                let text = build.text(text);
                build.object(LOCALIZED, 0x14, &[(LOCALIZED_TEXT, text), (LOCALIZED_OBJECT, object), (LOCALIZED_FIELD, field)]);
            }
        }
        build.finish()
    }

    /// A model of squares, each with its material and the transform it is
    /// placed by. The first transform is twice the size, and the second,
    /// which hangs from it, moves from (10, 0, 0).
    fn squares(squares: &[(&str, u32)]) -> Vec<u8> {
        let mut build = Build::new();
        let one = 1f32.to_bits();
        let row = |at: usize, size: f32| (TRANSFORM_MATRIX + at * 20, size.to_bits());
        let first = build.object("igAnimatedTransform", 0x58, &[row(0, 2.0), row(1, 2.0), row(2, 2.0), row(3, 1.0)]);
        let moment = build.words(&[0, 0, 0, one, 10f32.to_bits(), 0, 0, 0]);
        let moves = build.object("igAnimatedTransformSource", 0x50, &[(MOVES_NUMBERS, moment), (MOVES_FLAGS, TURNS | TRAVELS)]);
        let second = build.object("igAnimatedTransform", 0x58, &[(TRANSFORM_MOVES, moves)]);
        let calls: Vec<u32> = squares
            .iter()
            .map(|(material, _)| {
                // Half as far as the numbers say, up and to the front.
                let corner = |up: i16, front: i16, across: u16, down: u16| {
                    let place: Vec<u8> = [up, front, 0, 2].iter().flat_map(|number| number.to_be_bytes()).collect();
                    // Facing the side, along z.
                    let normal = (511u32 << 20).to_be_bytes();
                    [&place[..], &normal, &[255, 0, 255, 0], &across.to_be_bytes(), &down.to_be_bytes()].concat()
                };
                const ONE: u16 = 0x3c00;
                let corners = build.memory([corner(0, 0, 0, 0), corner(2, 0, ONE, 0), corner(2, 2, ONE, ONE), corner(0, 2, 0, ONE)].concat());
                let element = |kept: u8, what: u8, at: u8| [kept, 0, 0, 0, what, 0, 0, 0, 0, at, 0, 0];
                let elements = build.block([element(PLACE.1, PLACE.0, 0), element(NORMAL.1, NORMAL.0, 8), element(COLOUR.1, COLOUR.0, 12), element(ON_PICTURE.1, ON_PICTURE.0, 16)].concat());
                let format = build.object("igVertexFormat", 0x20, &[(FORMAT_STRIDE, 20), (FORMAT_ELEMENTS, OWNED | 48), (FORMAT_ELEMENTS + 4, elements)]);
                let corners = build.object("igVertexBuffer", 0x20, &[(BUFFER_COUNT, 4), (BUFFER_BYTES, corners), (BUFFER_FORMAT, format)]);
                let corners = build.object("igGraphicsVertexBuffer", 0x10, &[(BUFFER, corners)]);
                let numbers = build.memory([0u16, 1, 2, 0, 2, 3].iter().flat_map(|number| number.to_be_bytes()).collect());
                let numbers = build.object("igIndexBuffer", 0x20, &[(BUFFER_COUNT, 6), (BUFFER_BYTES, numbers)]);
                let numbers = build.object("igGraphicsIndexBuffer", 0x10, &[(BUFFER, numbers)]);
                let material = build.outside("a_materials", material, true);
                build.object("igModelDrawCallData", 0x40, &[(CALL_MATERIAL, material), (CALL_CORNERS, corners), (CALL_TRIANGLES, numbers)])
            })
            .collect();
        let placed_by: Vec<u32> = squares.iter().map(|&(_, transform)| transform).collect();
        let fields = [
            build.list(MODEL_TRANSFORMS, &[first, second]),
            build.list(MODEL_PARENTS, &[0, 1]),
            build.list(MODEL_CALLS, &calls),
            build.list(MODEL_PLACED_BY, &placed_by),
        ]
        .concat();
        build.object(MODEL, 0x60, &fields);
        build.finish()
    }

    /// Materials with a tint and a picture: one plain, one that sways, and
    /// one of light.
    fn materials() -> Vec<u8> {
        let mut build = Build::new();
        let mut material = |name: &str, flags: u32, extra: Option<&str>| {
            let image = build.outside("a_picture", "image", true);
            let texture = build.object(TEXTURE, 0x18, &[(TEXTURE_IMAGE, image)]);
            let extra = match extra {
                Some(ADDITIVE) => {
                    let constant = build.text(ADDITIVE);
                    let constant = build.object("igShaderConstant", 0x10, &[(0x08, constant)]);
                    let value = build.object("igShaderConstantValueBool", 0x10, &[(0x08, constant), (0x0c, 1 << 24)]);
                    build.object(VALUES, 0x18, &[(0x08, 1), (THINGS, value)])
                }
                other => build.object(other.unwrap_or("CAlphaClipBundle"), 0x18, &[]),
            };
            let things = build.object("igGraphicsObjectSet", 0x20, &[(0x08, 2), (THINGS, extra), (THINGS + 4, texture)]);
            let [half, one] = [0.5f32, 1.0].map(f32::to_bits);
            let tint = [half, one, one, one];
            // A command of one word, the picture, numbers, and the tint after
            // what fills the four words up.
            let commands = [&[0x25, 0, SET_PICTURE, 1, COLOURS << 24, SET_NUMBERS, 9, 9, 9, SET_COLOUR, 0, 0, 5, 0, 0, 0], &tint[..]].concat();
            let start = build.words(&commands);
            let stream = build.object("igMemoryCommandStream", 0x2c, &[(0x24, start), (0x28, commands.len() as u32 * 4)]);
            // Another way of drawing it has its shine, and says the tint anew.
            let commands = [&[SET_PICTURE, 1, SHINE << 24, SET_COLOUR, 0, 0, 0, 0, 0, 0, 0, 0], &[one; 4][..]].concat();
            let start = build.words(&commands);
            let other = build.object("igMemoryCommandStream", 0x2c, &[(0x24, start), (0x28, commands.len() as u32 * 4)]);
            let mut fields = vec![(MATERIAL_FLAGS, flags), (MATERIAL_COMMANDS, stream), (MATERIAL_THINGS, things)];
            fields.extend(build.list(MATERIAL_MORE_COMMANDS, &[0, other]));
            let material = build.object(MATERIAL, 0x3c, &fields);
            build.name(name, material);
        };
        material("plain", 7, None);
        material("sways", 7 | WITH_HOLES, Some(SWAYING));
        material("light", 7 | SEEN_THROUGH, Some(ADDITIVE));
        build.finish()
    }

    /// The archive of a hat whose model is these squares.
    fn hat(file: &str, model: &[(&str, u32)]) -> Vec<u8> {
        let mut build = Build::new();
        let path = build.text("models:\\ActorProps\\Hats\\A_Hat.igb");
        build.object(HAT, 0x10, &[(HAT_MODEL, path)]);
        build_chunked(
            0x0b,
            &[(&format!("out/hats/{file}.igz"), &build.finish()), ("out/models/a_hat.igz", &squares(model)), ("out/materialInstances/a_materials.igz", &materials())],
        )
    }

    #[test]
    fn a_hats_name_and_bonuses_come_from_the_games_list() {
        let list = trackers(&IMAGINATORS, &[
            ("Hat_a", "a_hatData", 12, &[(36, 5.0), (43, 2.0), (1, 10.0)]),
            ("Hat_b", "b_hatData", 7, &[(1, 20.0), (56, 3.0)]),
            ("Hat_c", "c_hatData", 260, &[]),
            // Two of one number, one with a number no hat adds, and one
            // without a name.
            ("Hat_d", "d_hatData", 9, &[]),
            ("Hat_e", "e_hatData", 9, &[]),
            ("Hat_f", "f_hatData", 10, &[(3, 4000.0)]),
            ("Hat_g", "g_hatData", 11, &[]),
        ]);
        let english: Vec<(&str, &str)> = ["Hat_a", "Hat_b", "Hat_c", "Hat_d", "Hat_e", "Hat_f", "Hat_other"].into_iter().zip(["A", "B", "C", "D", "E", "F", "O"]).collect();
        let danish: Vec<(&str, &str)> = vec![("Hat_a", "Hue A"), ("Hat_b", "Hue B"), ("Hat_c", "Hue C")];
        let permanent = build_chunked(
            0x0b,
            &[
                ("out/LooseData/CollectibleTrackers.igz", &list),
                ("out/LooseData/CollectibleTrackers_en.lng", &language(&english)),
                ("out/LooseData/CollectibleTrackers_da.lng", &language(&danish)),
            ],
        );
        let permanent = pak::open(&permanent).unwrap();
        let lines = |wanted| {
            let (language, hats) = read(&permanent, &IMAGINATORS, wanted).unwrap();
            (language, hats.iter().map(|(&number, hat)| hat.line(number, &IMAGINATORS)).collect::<Vec<_>>())
        };
        let (own, danish) = lines(Some("da"));
        assert_eq!(own, "da");
        assert_eq!(
            danish,
            [
                r#"{"id":7,"name":"Hue B","more":[{"stat":"health","amount":20},{"stat":"critical_damage","amount":3}]}"#,
                r#"{"id":12,"name":"Hue A","bonuses":[{"stat":"critical","amount":2},{"stat":"elemental","amount":5}],"more":[{"stat":"health","amount":10}]}"#,
                r#"{"id":260,"name":"Hue C","bonuses":[]}"#,
            ]
        );
        for wanted in [None, Some("de"), Some("xx")] {
            assert_eq!(lines(wanted).0, "en");
        }
        assert!(lines(None).1[0].contains(r#""name":"B""#));
    }

    #[test]
    fn superchargers_hats_are_read_with_its_own_numbers() {
        let list = trackers(&SUPERCHARGERS, &[("Hat_a", "a_hatData", 12, &[(41, 2.0), (40, 6.0), (35, 5.0), (3, 7.0)]), ("Hat_b", "b_hatData", 7, &[(54, 3.0)])]);
        let permanent = build_chunked(
            0x0b,
            &[("out/LooseData/CollectibleTrackers.igz", &list), ("out/LooseData/CollectibleTrackers_en.lng", &language(&[("Hat_a", "A"), ("Hat_b", "B")]))],
        );
        let permanent = pak::open(&permanent).unwrap();
        let (_, hats) = read(&permanent, &SUPERCHARGERS, None).unwrap();
        assert_eq!(hats[&12].file, "a_hatData");
        assert_eq!(
            hats[&12].line(12, &SUPERCHARGERS),
            r#"{"id":12,"name":"A","bonuses":[{"stat":"critical","amount":2},{"stat":"armor","amount":7},{"stat":"speed","amount":6},{"stat":"elemental","amount":5}]}"#
        );
        assert_eq!(hats[&7].line(7, &SUPERCHARGERS), r#"{"id":7,"name":"B","more":[{"stat":"critical_damage","amount":3}]}"#);
        // Read as the other game's, its trackers have no hats.
        assert!(read(&permanent, &IMAGINATORS, None).is_none());
    }

    #[test]
    fn a_model_is_put_together_from_its_parts() {
        let own = hat("a_hatData", &[("plain", 0), ("sways", 2), ("light", 1)]);
        let picture = build_picture(8, &[0; 1024]);
        let shared = build_chunked(0x0b, &[("out/textures/a_picture.igz", &picture)]);
        let archives = [&pak::open(&own).unwrap(), &pak::open(&shared).unwrap()];
        let parts = model(&archives, "a_hatData").unwrap();
        // Up along y and to the front along z.
        assert_eq!(parts[0].places, [[0.0; 3], [0.0, 1.0, 0.0], [0.0, 1.0, 1.0], [0.0, 0.0, 1.0]]);
        assert_eq!(parts[0].normals[0], [1.0, 0.0, 0.0]);
        assert_eq!(parts[0].on_picture[2], [1.0, 1.0]);
        assert_eq!(parts[0].triangles, [[0, 1, 2], [0, 2, 3]]);
        assert_eq!(parts[0].colours[0], [0.0, 1.0, 0.0, 1.0]);
        assert_eq!(parts[0].look.tint, [0.5, 1.0, 1.0, 1.0]);
        assert_eq!(parts[0].look.picture.as_ref().map(|picture| picture.width), Some(8));
        assert!(parts[0].look.shine.is_some() && parts[0].look.polish.is_none());
        // Moved to where it starts, and then what it hangs from.
        assert_eq!(parts[1].places[1], [0.0, 22.0, 0.0]);
        assert!(parts[1].colours.is_empty());
        assert_eq!(parts[2].places[1], [0.0, 2.0, 0.0]);
        assert_eq!([0, 1, 2].map(|part: usize| parts[part].look.cover), [Cover::Solid, Cover::Holes, Cover::Light]);
        assert!(model(&archives, "b_hatData").is_none());
    }

    #[test]
    fn a_damaged_model_or_material_is_no_more_than_a_hat_without_a_picture() {
        let mut path = Build::new();
        let name = path.text("models:\\ActorProps\\Hats\\A_Hat.igb");
        path.object(HAT, 0x10, &[(HAT_MODEL, name)]);
        let files = [path.finish(), squares(&[("plain", 0), ("light", 2)]), materials()];
        let shared = build_chunked(0x0b, &[("out/textures/a_picture.igz", &build_picture(8, &[0; 1024]))]);
        let shared = pak::open(&shared).unwrap();
        let read = |[path, model_file, materials]: &[Vec<u8>; 3]| {
            let own = build_chunked(0x0b, &[("out/a_hatData.igz", path), ("out/a_hat.igz", model_file), ("out/a_materials.igz", materials)]);
            model(&[&pak::open(&own).unwrap(), &shared], "a_hatData")
        };
        assert!(read(&files).is_some());
        for damaged in 0..files.len() {
            for at in (0..files[damaged].len()).step_by(4) {
                for wrong in [0, 0xff] {
                    let mut files = files.clone();
                    files[damaged][at..].iter_mut().take(4).for_each(|byte| *byte = wrong);
                    if let Some(parts) = read(&files) {
                        assert!(parts.iter().all(|part| part.triangles.iter().flatten().all(|&corner| usize::from(corner) < part.places.len())));
                    }
                }
            }
        }
    }

    #[test]
    fn every_hat_with_a_model_gets_a_picture_by_its_number() {
        let game = temporary("hats-imaginators");
        let names = [("Hat_a", "A"), ("Hat_b", "B")];
        let permanent = build_chunked(
            0x0b,
            &[
                ("out/LooseData/CollectibleTrackers.igz", &trackers(&IMAGINATORS, &[("Hat_a", "a_hatData", 12, &[]), ("Hat_b", "b_hatData", 7, &[])])),
                ("out/LooseData/CollectibleTrackers_en.lng", &language(&names)),
            ],
        );
        put(&game.join("content/archives"), &[("A_hatData.pak", hat("a_hatData", &[("plain", 0)])), ("permanent.pak", permanent.clone())]);
        let permanent = pak::open(&permanent).unwrap();
        let hats = Hats::find(&game, &permanent, &IMAGINATORS, None).unwrap();
        assert_eq!(hats.count(), 2);
        let mut out = Output::new(&game);
        let done = std::sync::atomic::AtomicUsize::new(0);
        hats.write(&mut out, &|| {
            done.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        })
        .unwrap();
        assert_eq!(done.into_inner(), 2);
        assert!(game.join("hats/12.png").exists() && !game.join("hats/7.png").exists());
        // It has its line in the list all the same.
        assert!(std::fs::read_to_string(game.join("hats.json")).unwrap().contains(r#"{"id":7,"name":"B","bonuses":[]}"#));
        assert_eq!(out.skipped().collect::<Vec<_>>(), [("hats/7", NOT_READ)]);
        std::fs::remove_dir_all(game).unwrap();
    }

    #[test]
    fn a_hat_without_a_model_gets_its_flat_picture_in_superchargers() {
        let game = temporary("hats-superchargers");
        let hats = [("Hat_a", "a_hatData", 12, &[][..]), ("Hat_b", "b_hatData", 7, &[]), ("Hat_c", "c_hatData", 8, &[])];
        let permanent = build_chunked(
            0x0b,
            &[
                ("out/LooseData/CollectibleTrackers.igz", &trackers(&SUPERCHARGERS, &hats)),
                ("out/LooseData/CollectibleTrackers_en.lng", &language(&[("Hat_a", "A"), ("Hat_b", "B"), ("Hat_c", "C")])),
            ],
        );
        // The second and the third have a file but no model, and only the
        // second a flat picture.
        let empty = |file: &str| build_chunked(0x0b, &[(&format!("out/hats/{file}.igz"), &Build::new().finish())]);
        let mut material = Build::new();
        material.outside("b_picture", IMAGE, true);
        let icons = build_chunked(0x0b, &[("out/icon_b_hatData.igz", &material.finish()), ("out/textures/b_picture.igz", &build_picture(4, &[0xff; 1024]))]);
        put(
            &game.join("content/archives"),
            &[
                ("a_hatData.pak", hat("a_hatData", &[("plain", 0)])),
                ("b_hatData.pak", empty("b_hatData")),
                ("c_hatData.pak", empty("c_hatData")),
                ("CollectibleTrackerIcons.pak", icons),
                ("permanent.pak", permanent.clone()),
            ],
        );
        let permanent = pak::open(&permanent).unwrap();
        let mut out = Output::new(&game);
        Hats::find(&game, &permanent, &SUPERCHARGERS, None).unwrap().write(&mut out, &|| {}).unwrap();
        // How wide each picture is: drawn, and as the game has it.
        let wide = |number: u32| std::fs::read(game.join(format!("hats/{number}.png"))).ok().map(|png| u32::from_be_bytes(png[16..20].try_into().unwrap()));
        assert_eq!([12, 7, 8].map(wide), [Some(256), Some(4), None]);
        assert_eq!(out.skipped().collect::<Vec<_>>(), [("hats/8", NOT_READ)]);
        std::fs::remove_dir_all(game).unwrap();
    }

    #[test]
    fn half_floats_are_read() {
        assert_eq!([0x3c00, 0xc000, 0x3555, 0x0000, 0x0200].map(half_float), [1.0, -2.0, 0.333_251_95, 0.0, 2f32.powi(-15)]);
    }
}
