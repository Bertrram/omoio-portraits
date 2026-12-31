//! The hats of SWAP Force: what each does and a picture of it, which is
//! drawn from the hat's own model as the other games' are.
//!
//! It keeps its hats as SuperChargers does (see `imaginators_hats`), but its
//! lists are text. In `data/collectibletrackers.igx` of
//! `archives/permanent.pak` every hat is a `CHatCollectibleTracker`, with the
//! hat it is (a file, and an object in it), a list of what it adds, and the
//! number a figure keeps it by, which is given by its name in the program's
//! list, `kTfbSpyroTag_Hat_...` (see `NUMBERS`). A stat without a name is the
//! first of the game's, health. The hats' names are in
//! `collectibletrackers_<language>.igx`, each text with the name of the
//! tracker and of the field it is for.
//!
//! A hat's archive, `archives/<file>.pak`, says in `<file>.igx` which model
//! it is. The model, a file of version 7, is a tree as in Giants: groups and
//! transforms, and under them an `igFxMaterialNode` with its material, in a
//! file of its own, and the shapes that have it. Their corners are laid out
//! as SuperChargers', but with plain floats for their places. A transform
//! that moves has its first moment in its own matrix too, in all 65 of them.
//! A file is named by the hash of its name, and so is what is wanted in it.
//!
//! A material's first list of settings is how the game normally shows it.
//! It binds the pictures by the slots SuperChargers has. Ice has no picture,
//! only a tint, and water is the glass of The Outsider's helmet.
//!
//! All 147 hats have the names and what they add that SuperChargers' have
//! by the same numbers, but for how it writes Lil Devil's name and for what
//! the Knight Helm adds. All 147 pictures are the hats in the flat pictures
//! the game's menus have of them (checked by eye). Worked out from the
//! game's files on the Wii U, 31 December 2026; the numbers of the names are
//! from the program's own table of them.

use crate::copy::Copy;
use crate::hat_pictures::{sensible, write_each, DEEPEST, MOST_PARTS, NOTHING_SHOWN, NOT_READ};
use crate::hats::{write_list, Bonus};
use crate::igz::Objects;
use crate::imaginators_hats::{both, file, full_line, matrix, part, sheen, texture, upright, Matrix, COLOURS, GLEAM, HAT_NAME, IDENTITY, IGZ, POLISH, SHINE, TRACKERS};
use crate::output::Output;
use crate::pak;
use crate::render::{draw, Cover, Look, Part, Texture};
use crate::upgrades::{by_path, ENGLISH, LANGUAGES};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::rc::Rc;
use std::sync::Mutex;

const TEXT: &str = ".igx";
const TRACKER: &str = "CHatCollectibleTracker";
/// Any tracker's material for its flat picture, `<file>.<name>`.
pub const TRACKER_ICON: &str = "_iconJuiceMaterial";
/// The field of the sentence on how to get it, shown while a player hasn't.
const LOCKED: &str = "CPurchaseableCollectibleTracker::_lockedDescription";
/// Fields of the text files.
const TRACKER_NUMBER: &str = "_hatId";
const TRACKER_HAT: &str = "_hat";
const TRACKER_ATTRIBUTES: &str = "_attributes";
const ATTRIBUTE: &str = "_attribute";
const AMOUNT: &str = "_value";
const LOCALIZED_TEXT: &str = "_string";
const LOCALIZED_OBJECT: &str = "_object";
const LOCALIZED_FIELD: &str = "_field";
const HAT: &str = "CHat";
const HAT_MODEL: &str = "_modelName";
/// The four stats the older games have too, by the game's names for them and
/// by those in `hats.json`, in the order the games show them.
pub const STATS: [(&str, &str); 4] =
    [("eCA_CriticalHitChance", "critical"), ("eCA_BaseResistance", "armor"), ("eCA_Speed", "speed"), ("eCA_BaseElementalBoost", "elemental")];
/// And the others: health, and how much harder a critical hit is.
pub const MORE_STATS: [(&str, &str); 2] = [(FIRST_STAT, "health"), ("eCA_CriticalHitMultiplier", "critical_damage")];
const FIRST_STAT: &str = "eCA_MaximumHealth";
/// More than any hat adds.
const MOST: f32 = 250.0;

/// How the names of the program's hats start.
const NUMBER_START: &str = "kTfbSpyroTag_Hat_";
/// The hats in the program's list, without that, by their numbers. The first
/// ones of 2012 and 2013 are given as the start of their year.
const NUMBERS: [(u32, &str); 149] = [
    (1, "Army"), (2, "French"), (3, "Goggles"), (4, "Mining"), (5, "Officer"), (6, "Pirate"), (7, "Propeller"), (8, "Raccoon"), (9, "Straw"),
    (10, "Sunday"), (11, "Tophat"), (12, "Viking"), (13, "WorldWarI"), (14, "Anvil"), (15, "Beret"), (16, "BirthdayCap"), (17, "Bonehead"),
    (18, "Bowler"), (19, "Bunny"), (20, "Carmen"), (21, "Chef"), (22, "Cowboy"), (23, "CrazyHair"), (24, "Crown"), (25, "DevilHorns"),
    (26, "Eyeball"), (27, "Fez"), (28, "Halo"), (29, "Jester"), (30, "Mercury"), (31, "Moose"), (32, "Plunger"), (33, "Pot"), (34, "Rocket"),
    (35, "Santa"), (36, "Tiki"), (37, "Trojan"), (38, "Unicorn"), (39, "Wizard"), (40, "Pumpkin"), (41, "PirateBandana"), (42, "Cossack"),
    (43, "FlowerPot"), (44, "Balloon"), (45, "BirthdayCake"), (46, "MIN_2012"), (46, "VintageBaseballCap"), (48, "BowlingPin"), (49, "Officer2"),
    (50, "FirefighterHelmet"), (51, "Graduation"), (52, "Lampshade"), (53, "Mariachi"), (55, "PaperFastFood"), (56, "Pilgrim"), (57, "PoliceSiren"),
    (58, "PurpleFedora"), (59, "Archer"), (61, "Safari"), (62, "Sailor"), (64, "Dancer"), (65, "TrafficCone"), (66, "Turban"), (67, "BattleHelmet"),
    (68, "BottleCap"), (70, "Carrot"), (72, "Elf"), (73, "Fishing"), (74, "Future"), (75, "Nefertiti"), (77, "Pants"), (78, "Princess"),
    (79, "ToySoldier"), (80, "Trucker"), (81, "Umbrella"), (82, "Showtime"), (83, "Caesar"), (84, "FlowerFairy"), (85, "Funnel"), (86, "Scrumshanks"),
    (87, "Biter"), (88, "Atom"), (89, "Sombrero"), (90, "Rasta"), (91, "Kufi"), (92, "KnightHelm"), (93, "DanglingCarrot"), (94, "BronzeTopHat"),
    (95, "SilverTopHat"), (96, "GoldTopHat"), (97, "MIN_2013"), (97, "Rain"), (98, "SnorkelingMask"), (99, "Greeble"), (100, "Volcano"),
    (101, "Boater"), (102, "Stone"), (103, "Stovepipe"), (104, "Boonie"), (105, "Sawblade"), (106, "SunBonnet"), (107, "Gaucho"), (108, "Roundlet"),
    (109, "Capuchon"), (110, "Tricorn"), (111, "FeatheredHeaddress"), (112, "BearskinCap"), (113, "Fishbone"), (114, "SkiCap"), (115, "CrownOfFrost"),
    (116, "FourWinds"), (117, "Beacon"), (118, "FlowerGarland"), (119, "TreeBranch"), (120, "AviatorsCap"), (121, "Asteroid"), (122, "Crystal"),
    (123, "CreepyHelm"), (124, "FancyRibbon"), (125, "DeelyBoppers"), (126, "BeanieCap"), (127, "Leprechaun"), (128, "Shark"), (129, "LifePreserver"),
    (130, "GlitteringTiara"), (131, "GreatHelm"), (132, "SpaceHelmet"), (133, "UFO"), (134, "WhirlwindDiadem"), (135, "ObsidianHelm"),
    (136, "Lilypad"), (137, "CrownOfFlames"), (138, "RunicHeadband"), (139, "Clockwork"), (140, "Cactus"), (141, "SkullHelm"), (142, "Gloop"),
    (143, "Puma"), (144, "Elephant"), (145, "TigerSkin"), (146, "TeethTop"), (147, "Turkey"), (148, "Afro"), (149, "BaconBandana"),
    (150, "AwesomeHat"), (151, "CardShark"), (152, "EasterTriggerHappy"), (153, "HolidayBumbleBlast"), (154, "SoccerCountdown"),
];

const SCENE: &str = "igSceneInfo";
const SCENE_TOP: usize = 0x14;
const GROUP: &str = "igGroup";
const TRANSFORM: &str = "igTransform";
const TRANSFORM_MATRIX: usize = 0x30;
const MATERIAL_NODE: &str = "igFxMaterialNode";
const NODE_MATERIAL: usize = 0x24;
const NODES: usize = 0x20;
/// More than the tree of any hat has.
const MOST_NODES: usize = 10_000;
/// The second is one that can change its shape, drawn as it was made.
const SHAPES: [&str; 2] = ["igGeometry", "igMorphGeometry"];
const SHAPE_ATTRIBUTES: usize = 0x24;
const ATTRIBUTES: [&str; 2] = ["igGeometryAttr", "igMorphGeometryAttr"];
const ATTRIBUTE_CORNERS: usize = 0x10;
const ATTRIBUTE_TRIANGLES: usize = 0x14;

const MATERIAL_LOOKS: usize = 0x30;
const LISTED: usize = 0x14;
const LOOK_SETTINGS: usize = 0x10;
const WATER: &str = "CWaterMaterial";
/// The settings read here, and where a setting starts.
const BIND: &str = "igTextureBindAttr2";
const BIND_SLOT: usize = 0x08;
const BIND_TEXTURE: usize = 0x10;
pub const TEXTURE_FILE: usize = 0x3c;
const TINT: &str = "igColorAttr";
const HOLES: &str = "CAlphaClipAttr";
const THROUGH: &str = "igBlendStateAttr";
const BLEND: &str = "igBlendFunctionAttr";
const ADDED: u32 = 1;
const SHEEN: &str = "CIridescentParametersAttr";
const SWAYING: &str = "CVertexWibbleParametersAttr";
const SETTING: usize = 0x10;

/// A hat as the game's list has it.
struct Hat {
    name: String,
    /// Its archive's name, and its own in there.
    file: String,
    object: String,
    /// Each stat's name and amount.
    adds: Vec<(String, u32)>,
    /// The game's own sentence on where it is found.
    place: Option<String>,
}

pub struct Hats<'a> {
    copy: Copy,
    paths: HashMap<String, usize>,
    /// `permanent.pak`, which has some of the pictures.
    permanent: &'a pak::Pak<'a>,
    language: &'static str,
    hats: BTreeMap<u32, Hat>,
}

impl<'a> Hats<'a> {
    /// None for a copy whose list of hats doesn't read.
    pub fn find(game: &Path, permanent: &'a pak::Pak<'a>, language: Option<&str>) -> Option<Self> {
        let copy = Copy::open(game).ok()?;
        let paths = by_path(&copy, "");
        let (language, hats) = read(permanent, language)?;
        Some(Hats { copy, paths, permanent, language, hats })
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
        let hats: Vec<(u32, &Hat)> = self.hats.iter().map(|(&number, hat)| (number, hat)).collect();
        write_each(
            &hats,
            |hat| {
                let own = whole(&format!("archives/{}.pak", hat.file))?;
                let own = pak::open(&own)?;
                let archives: Vec<&pak::Pak> = [&own, self.permanent].into_iter().chain(cafe.as_ref().ok()).collect();
                draw(&model(&archives, hat).ok_or(NOT_READ)?).ok_or_else(|| NOTHING_SHOWN.to_string())
            },
            out,
            done,
        )?;
        write_list(out, self.language, self.hats.iter().map(|(&number, hat)| hat.line(number)))
    }
}

impl Hat {
    fn line(&self, number: u32) -> String {
        let adds = |stats: &[(&str, &'static str)]| -> Vec<Bonus> {
            stats.iter().filter_map(|&(stat, name)| Some((name, self.adds.iter().find(|adds| adds.0 == stat)?.1))).collect()
        };
        full_line(number, &self.name, &adds(&STATS), &adds(&MORE_STATS), self.place.as_deref())
    }
}

/// One of the objects of a text file: its name, its kind, its fields, each
/// with its value or what it refers to, and the objects it lists.
#[derive(Default)]
pub struct Written {
    pub name: String,
    pub kind: String,
    pub fields: HashMap<String, String>,
    pub items: Vec<String>,
}

/// The objects of a text file, which is XML with no text between its tags.
fn written(text: &str) -> Vec<Written> {
    let mut objects: Vec<Written> = Vec::new();
    let mut rest = text;
    while let Some((_, tag)) = rest.split_once('<') {
        let named = tag.find(|c: char| c.is_whitespace() || c == '>' || c == '/').unwrap_or(tag.len());
        let (tag, mut inside) = tag.split_at(named);
        let mut attributes = HashMap::new();
        // Each `name="value"` up to the tag's end; a value can hold `>`.
        while let Some(at) = inside.find(['=', '>']).filter(|&at| inside[at..].starts_with('=')) {
            let (name, after) = (&inside[..at], &inside[at + 1..]);
            let Some((value, after)) = after.strip_prefix('"').and_then(|value| value.split_once('"')) else { break };
            attributes.insert(name.trim(), unescaped(value));
            inside = after;
        }
        rest = inside;
        let mut take = |name: &str| attributes.remove(name);
        match (tag, objects.last_mut()) {
            ("object", _) => objects.push(Written { name: take("refname").unwrap_or_default(), kind: take("type").unwrap_or_default(), ..Default::default() }),
            ("var", Some(object)) => {
                if let (Some(name), Some(value)) = (take("name"), take("value").or_else(|| take("ref"))) {
                    object.fields.insert(name, value);
                }
            }
            ("listitem", Some(object)) => object.items.extend(take("ref").or_else(|| take("value"))),
            _ => {}
        }
    }
    objects
}

fn unescaped(value: &str) -> String {
    value.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

pub fn text(archive: &pak::Pak, name: &str) -> Option<Vec<Written>> {
    Some(written(&String::from_utf8(file(&[archive], &format!("{name}{TEXT}"))?).ok()?))
}

/// The hats by their numbers, with their names in `language` or in English,
/// and which. One whose name or stats don't read is left out, and so are
/// two with one number, as either could be the figure's.
fn read(permanent: &pak::Pak, language: Option<&str>) -> Option<(&'static str, BTreeMap<u32, Hat>)> {
    let trackers = text(permanent, TRACKERS)?;
    let (language, names) = language.and_then(|wanted| texts(permanent, wanted, HAT_NAME)).or_else(|| texts(permanent, ENGLISH, HAT_NAME))?;
    let places = places(permanent, language);
    let by_name: HashMap<&str, &Written> = trackers.iter().map(|object| (object.name.as_str(), object)).collect();
    let mut hats = BTreeMap::new();
    let mut twice = Vec::new();
    for tracker in trackers.iter().filter(|tracker| tracker.kind == TRACKER) {
        let hat = || {
            let name = names.get(&tracker.name).map(|name| name.trim()).filter(|name| !name.is_empty())?;
            let (file, object) = tracker.fields.get(TRACKER_HAT)?.split_once('.')?;
            Some(Hat { name: name.to_string(), file: file.to_string(), object: object.to_string(), adds: adds(&by_name, tracker, &[])?, place: places.get(&tracker.name).cloned() })
        };
        let Some(number) = tracker.fields.get(TRACKER_NUMBER).and_then(|name| number(name)) else {
            continue;
        };
        if let Some(hat) = hat() {
            if hats.insert(number, hat).is_some() {
                twice.push(number);
            }
        }
    }
    hats.retain(|number, _| !twice.contains(number));
    (!hats.is_empty()).then_some((language, hats))
}

fn number(name: &str) -> Option<u32> {
    let name = name.strip_prefix(NUMBER_START)?;
    NUMBERS.iter().find(|&&(_, own)| own == name).map(|&(number, _)| number)
}

/// What a tracker's hat adds, or another thing that can add to `others` too.
/// None when one of its stats isn't known here.
pub fn adds(objects: &HashMap<&str, &Written>, tracker: &Written, others: &[(&str, &str)]) -> Option<Vec<(String, u32)>> {
    let Some(list) = tracker.fields.get(TRACKER_ATTRIBUTES) else {
        return Some(Vec::new());
    };
    // An object of the same file is `this.` and its name.
    let own = |name: &str| objects.get(name.strip_prefix("this.")?).copied();
    let one = |item: &String| {
        let one = own(item)?;
        let stat = one.fields.get(ATTRIBUTE).map_or(FIRST_STAT, String::as_str);
        let amount: f32 = one.fields.get(AMOUNT)?.parse().ok()?;
        let known = STATS.iter().chain(&MORE_STATS).chain(others).any(|&(known, _)| known == stat);
        (known && amount.fract() == 0.0 && (1.0..=MOST).contains(&amount)).then(|| (stat.to_string(), amount as u32))
    };
    own(list)?.items.iter().map(one).collect()
}

/// The texts for one field in a language, such as the hats' names, by the
/// names of their trackers.
pub fn texts(permanent: &pak::Pak, wanted: &str, field: &str) -> Option<(&'static str, HashMap<String, String>)> {
    let &(language, _) = LANGUAGES.iter().find(|(code, _)| *code == wanted)?;
    let short = if language == "es-mx" { "mx" } else { language };
    let texts = text(permanent, &format!("{TRACKERS}_{short}"))?;
    let named = |mut one: Written| {
        let is_wanted = one.fields.get(LOCALIZED_FIELD)?.strip_prefix("metafield.")? == field;
        let tracker = one.fields.get(LOCALIZED_OBJECT)?.split_once('.')?.1.to_string();
        is_wanted.then_some((tracker, one.fields.remove(LOCALIZED_TEXT)?))
    };
    Some((language, texts.into_iter().filter_map(named).collect()))
}

/// The game's own sentence on where each thing is found, on one line, by the
/// names of their trackers. None for a language that doesn't read.
pub fn places(permanent: &pak::Pak, language: &str) -> HashMap<String, String> {
    let locked = texts(permanent, language, LOCKED).map_or_else(HashMap::new, |(_, locked)| locked);
    let one_line = |text: String| text.split_whitespace().collect::<Vec<_>>().join(" ");
    locked.into_iter().map(|(tracker, text)| (tracker, one_line(text))).filter(|(_, text)| !text.is_empty()).collect()
}

/// The hat's model, turned so that up is along y, from its own archive, the
/// first, and those with the pictures it shares.
fn model(archives: &[&pak::Pak], hat: &Hat) -> Option<Vec<Part>> {
    let hats = text(archives[0], &hat.file)?;
    let path = hats.iter().find(|own| own.kind == HAT && own.name.eq_ignore_ascii_case(&hat.object))?.fields.get(HAT_MODEL)?;
    let name = path.rsplit(['\\', '/']).next()?.rsplit_once('.')?.0;
    let bytes = file(&archives[..1], &format!("{name}{IGZ}"))?;
    let objects = Objects::scripts(&bytes)?;
    let scene = objects.of_kind(SCENE).next()?;
    let mut model = Model { objects: &objects, archives, textures: HashMap::new(), nodes: 0, parts: Vec::new() };
    model.node(objects.object(scene, SCENE_TOP)?, &IDENTITY, 0)?;
    for part in &mut model.parts {
        part.places.iter_mut().chain(&mut part.normals).for_each(|place| *place = upright(*place));
    }
    sensible(model.parts)
}

struct Model<'a> {
    objects: &'a Objects<'a>,
    archives: &'a [&'a pak::Pak<'a>],
    /// Each picture already read, by its name.
    textures: HashMap<String, Option<Rc<Texture>>>,
    /// How many nodes and shapes were gone through: a damaged tree can lead
    /// to the same ones over and over.
    nodes: usize,
    parts: Vec<Part>,
}

impl Model<'_> {
    /// The parts of the tree from one of its nodes down.
    fn node(&mut self, node: usize, above: &Matrix, depth: usize) -> Option<()> {
        let objects = self.objects;
        self.nodes += 1;
        if depth > DEEPEST || self.nodes > MOST_NODES {
            return None;
        }
        let under = || objects.object(node, NODES).map_or(Some(Vec::new()), |nodes| objects.list(nodes));
        match objects.kind(node)? {
            GROUP => under()?.into_iter().try_for_each(|node| self.node(node, above, depth + 1)),
            TRANSFORM => {
                let rows = both(&matrix(objects, node, TRANSFORM_MATRIX)?, above);
                under()?.into_iter().try_for_each(|node| self.node(node, &rows, depth + 1))
            }
            MATERIAL_NODE => {
                let (look, sways) = self.look(objects.word(node, NODE_MATERIAL)?)?;
                under()?.into_iter().try_for_each(|shape| self.shape(shape, above, &look, sways))
            }
            _ => None,
        }
    }

    fn shape(&mut self, shape: usize, above: &Matrix, look: &Look, sways: bool) -> Option<()> {
        let objects = self.objects;
        self.nodes += 1;
        objects.kind(shape).filter(|kind| SHAPES.contains(kind) && self.nodes <= MOST_NODES)?;
        for one in objects.list(objects.object(shape, SHAPE_ATTRIBUTES)?)? {
            objects.kind(one).filter(|kind| ATTRIBUTES.contains(kind))?;
            let mut part = part(objects, objects.object(one, ATTRIBUTE_CORNERS)?, objects.object(one, ATTRIBUTE_TRIANGLES)?, Some(above), look.clone())?;
            // They say how much each corner moves.
            if sways {
                part.colours.clear();
            }
            self.parts.push(part);
            if self.parts.len() > MOST_PARTS {
                return None;
            }
        }
        Some(())
    }

    /// How the material with this number among the model's outside things
    /// looks, and whether it sways.
    fn look(&mut self, number: u32) -> Option<(Look, bool)> {
        let (file_name, own) = self.objects.outside_thing(number)?;
        let bytes = file(self.archives, &format!("{file_name}{IGZ}"))?;
        let objects = Objects::scripts(&bytes)?;
        let material = objects.hashed(own)?;
        let looks = objects.items(objects.object(material, MATERIAL_LOOKS)?, LISTED)?;
        let settings = objects.items(*looks.first()?, LOOK_SETTINGS)?;
        let mut look = Look { picture: None, tint: [1.0; 4], cover: Cover::Solid, glow: 0.0, gleam: GLEAM, polish: None, shine: None, sheen: None, surroundings: None };
        if objects.kind(material) == Some(WATER) {
            look.cover = Cover::Through;
        }
        let mut sways = false;
        let mut light = false;
        for setting in settings {
            // The first of a word's bytes, for a setting that is on or off.
            let on = || objects.word(setting, SETTING).is_some_and(|word| word >> 24 != 0);
            match objects.kind(setting)? {
                BIND => {
                    let texture = objects.object(setting, BIND_TEXTURE)?;
                    let picture = objects.outside_thing(objects.word(texture, TEXTURE_FILE)?).and_then(|(name, _)| self.texture(name));
                    match u32::from(objects.half(setting, BIND_SLOT)?) {
                        COLOURS => look.picture = Some(picture?),
                        POLISH => look.polish = picture,
                        SHINE => look.shine = picture,
                        _ => {}
                    }
                }
                TINT => {
                    let tint = [0, 4, 8, 12].map(|channel| objects.float(setting, SETTING + channel));
                    look.tint = [tint[0]?, tint[1]?, tint[2]?, tint[3]?];
                }
                HOLES if on() && look.cover == Cover::Solid => look.cover = Cover::Holes,
                THROUGH if on() => look.cover = Cover::Through,
                BLEND => light = objects.word(setting, SETTING + 4)? == ADDED,
                SHEEN => look.sheen = sheen(&objects, setting),
                SWAYING => sways = true,
                _ => {}
            }
        }
        if light && look.cover == Cover::Through {
            look.cover = Cover::Light;
        }
        Some((look, sways))
    }

    fn texture(&mut self, name: &str) -> Option<Rc<Texture>> {
        self.textures.entry(name.to_string()).or_insert_with(|| texture(self.archives, name).map(Rc::new)).clone()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::igz::{self, fnv1a};
    use crate::pak::tests::build_chunked;

    /// A model or a material as the game writes one, all of its objects in
    /// one section, the first the list of those with a name.
    pub struct Build {
        kinds: Vec<String>,
        needed: Vec<String>,
        things: Vec<u32>,
        memory: Vec<u32>,
        bytes: Vec<u8>,
        starts: Vec<usize>,
        named: Vec<(u32, u32)>,
    }

    impl Build {
        pub fn new() -> Self {
            // A pointer of 0 leads nowhere, so nothing is there.
            let mut build = Build { kinds: Vec::new(), needed: Vec::new(), things: Vec::new(), memory: Vec::new(), bytes: vec![0; 4], starts: Vec::new(), named: Vec::new() };
            build.object("igObjectList", 0x18, &[]);
            build
        }

        fn block(&mut self, bytes: &[u8]) -> u32 {
            let at = self.bytes.len();
            self.bytes.extend_from_slice(bytes);
            self.bytes.resize(self.bytes.len().next_multiple_of(4), 0);
            at as u32
        }

        fn words(&mut self, words: &[u32]) -> u32 {
            self.block(&words.iter().flat_map(|word| word.to_be_bytes()).collect::<Vec<_>>())
        }

        pub fn object(&mut self, kind: &str, size: usize, fields: &[(usize, u32)]) -> u32 {
            let number = self.kinds.iter().position(|own| own == kind).unwrap_or_else(|| {
                self.kinds.push(kind.to_string());
                self.kinds.len() - 1
            });
            let mut words = vec![0; size / 4];
            words[0] = number as u32;
            for &(field, value) in fields {
                words[field / 4] = value;
            }
            self.starts.push(self.bytes.len());
            self.words(&words)
        }

        /// A list that keeps the pointer to its objects at `field`.
        fn list(&mut self, field: usize, objects: &[u32]) -> u32 {
            let items = self.words(objects);
            self.object("a list", 0x18, &[(0x08, objects.len() as u32), (field, items)])
        }

        fn memory(&mut self, bytes: &[u8]) -> u32 {
            let at = self.block(bytes);
            self.memory.extend([bytes.len() as u32, at]);
            self.memory.len() as u32 / 2 - 1
        }

        pub fn outside(&mut self, file: &str, object: &str) -> u32 {
            self.needed.extend([file.to_string(), format!("folder:/{file}.igz")]);
            self.things.extend([object, file].map(|name| fnv1a(&name.to_ascii_lowercase())));
            self.things.len() as u32 / 2 - 1
        }

        pub fn finish(mut self) -> Vec<u8> {
            let named = self.named.clone();
            let objects = self.words(&named.iter().map(|&(_, object)| object).collect::<Vec<_>>());
            let names = self.words(&named.iter().flat_map(|&(name, _)| [0, name]).collect::<Vec<_>>());
            self.object("igNameList", 0x18, &[(0x08, named.len() as u32), (0x14, names)]);
            self.bytes[0x0c..0x10].copy_from_slice(&(named.len() as u32).to_be_bytes());
            self.bytes[0x18..0x1c].copy_from_slice(&objects.to_be_bytes());
            let texts = |texts: &[String]| texts.iter().flat_map(|text| [text.as_bytes(), &[0]].concat()).collect::<Vec<u8>>();
            let words = |words: &[u32]| words.iter().flat_map(|word| word.to_be_bytes()).collect::<Vec<u8>>();
            let mut nibbles = Vec::new();
            let mut before = 0;
            for &start in &self.starts {
                let mut fours = (start - before) / 4 - 1;
                before = start;
                while fours > 7 {
                    nibbles.push(fours as u8 & 7 | 8);
                    fours >>= 3;
                }
                nibbles.push(fours as u8);
            }
            let starts: Vec<u8> = nibbles.chunks(2).map(|pair| pair[0] | pair.get(1).unwrap_or(&0) << 4).collect();
            let tables = [
                (b"TDEP", self.needed.len() / 2, texts(&self.needed)),
                (b"TMET", self.kinds.len(), texts(&self.kinds)),
                (b"EXID", self.things.len() / 2, words(&self.things)),
                (b"TMHN", self.memory.len() / 2, words(&self.memory)),
                (b"RVTB", self.starts.len(), starts),
            ];
            let mut out = vec![0; 0x800];
            let mut head = |at: usize, value: usize| out[at..at + 4].copy_from_slice(&(value as u32).to_be_bytes());
            let mut fixups = Vec::new();
            for (tag, count, mut body) in tables {
                body.resize(body.len().next_multiple_of(4), 0);
                fixups.extend(tag.iter().rev());
                fixups.extend(words(&[count as u32, 16 + body.len() as u32, 16]));
                fixups.extend(body);
            }
            [(0, 0x4947_5a01), (4, 7), (0x10, 5), (0x18, 0x800), (0x1c, fixups.len()), (0x28, 0x800 + fixups.len()), (0x2c, self.bytes.len())].into_iter().for_each(|(at, value)| head(at, value));
            [out, fixups, self.bytes].concat()
        }
    }

    fn one() -> u32 {
        1f32.to_bits()
    }

    /// Two squares with a material each, the second in a transform that
    /// makes it twice the size and moves it up by 10.
    fn squares() -> Vec<u8> {
        let mut build = Build::new();
        let shape = |build: &mut Build, kind: usize| {
            let corner = |up: f32, front: f32| [&up.to_be_bytes()[..], &front.to_be_bytes(), &[0; 4], &(511u32 << 20).to_be_bytes(), &[255, 0, 255, 0], &[0x3c, 0, 0, 0]].concat();
            let corners = build.memory(&[corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)].concat());
            let element = |kept: u8, what: u8, at: u8| [kept, 0, 0, 0, what, 0, 0, 0, 0, at, 0, 0];
            let elements = build.block(&[element(0x02, 0, 0), element(0x28, 1, 12), element(0x04, 4, 16), element(0x2a, 5, 20)].concat());
            let format = build.object("igVertexFormat", 0x18, &[(0x08, 24), (0x0c, 48), (0x10, elements)]);
            let corners = build.object("igVertexBuffer", 0x20, &[(0x08, 4), (0x14, corners), (0x18, format)]);
            let triangles = build.memory(&[0u16, 1, 2, 0, 2, 3].iter().flat_map(|number| number.to_be_bytes()).collect::<Vec<_>>());
            let triangles = build.object("igIndexBuffer", 0x20, &[(0x08, 6), (0x14, triangles)]);
            let own = build.object(ATTRIBUTES[kind], 0x20, &[(ATTRIBUTE_CORNERS, corners), (ATTRIBUTE_TRIANGLES, triangles)]);
            let attributes = build.list(LISTED, &[own]);
            build.object(SHAPES[kind], 0x2c, &[(SHAPE_ATTRIBUTES, attributes)])
        };
        let shapes = [shape(&mut build, 0), shape(&mut build, 1)];
        let nodes = [("Plain", shapes[0]), ("Sways", shapes[1])].map(|(material, shape)| {
            let material = build.outside("a_materials", material);
            let shapes = build.list(LISTED, &[shape]);
            build.object(MATERIAL_NODE, 0x28, &[(NODES, shapes), (NODE_MATERIAL, material)])
        });
        let under = build.list(LISTED, &[nodes[1]]);
        let row = |at: usize, size: u32| (TRANSFORM_MATRIX + at * 20, size);
        let two = 2f32.to_bits();
        let moved = build.object(TRANSFORM, 0x70, &[(NODES, under), row(0, two), row(1, two), row(2, two), (TRANSFORM_MATRIX + 48, 10f32.to_bits()), row(3, one())]);
        let under = build.list(LISTED, &[nodes[0], moved]);
        let top = build.object(GROUP, 0x24, &[(NODES, under)]);
        build.object(SCENE, 0x20, &[(SCENE_TOP, top)]);
        build.finish()
    }

    /// A plain material with a tint, holes that are switched off and a
    /// picture, and one that sways and is light. Each has another list of
    /// settings, for another way of drawing it, that isn't followed.
    fn materials() -> Vec<u8> {
        let mut build = Build::new();
        let picture = build.outside("A_Picture", "image");
        let texture = build.object("igTextureAttr2", 0x44, &[(TEXTURE_FILE, picture)]);
        let bind = |build: &mut Build, slot: u32| build.object(BIND, 0x18, &[(BIND_SLOT, slot << 16 | 0xffff), (BIND_TEXTURE, texture)]);
        let other = build.object(TINT, 0x20, &[]);
        let half = 0.5f32.to_bits();
        let plain = [
            bind(&mut build, COLOURS),
            bind(&mut build, SHINE),
            build.object(TINT, 0x20, &[(SETTING, half), (SETTING + 4, one()), (SETTING + 8, one()), (SETTING + 12, one())]),
            build.object(HOLES, 0x18, &[(SETTING, 0)]),
        ];
        let sways = [
            build.object(HOLES, 0x18, &[(SETTING, 1 << 24)]),
            build.object(BLEND, 0x18, &[(SETTING + 4, ADDED)]),
            build.object(THROUGH, 0x18, &[(SETTING, 1 << 24)]),
            build.object(SWAYING, 0x18, &[]),
        ];
        for (name, settings) in [("plain", &plain), ("sways", &sways)] {
            let first = build.list(LOOK_SETTINGS, settings);
            let second = build.list(LOOK_SETTINGS, &[other]);
            // One of the ways isn't used by this material.
            let looks = build.list(LISTED, &[0, first, second]);
            let material = build.object("CCharacterMaterial", 0x40, &[(MATERIAL_LOOKS, looks)]);
            build.named.push((fnv1a(name), material));
        }
        build.finish()
    }

    fn hat() -> Vec<u8> {
        let own = "<igx>\n\t<object refname=\"ahat\" type=\"CHat\" root=\"true\">\n\t\t<var name=\"_modelName\" value=\"models:\\Hats\\A_Hat.igb\"/>\n\t</object>\n</igx>";
        let picture = igz::tests::build(7, Some("U:\\a_picture.tga"), crate::DXT5_TILED, 8, 8, &[0; 1024]);
        build_chunked(
            0x0a,
            &[("hats\\a_hatdata.igx", own.as_bytes()), ("models\\hats\\a_hat.igz", &squares()), ("materialinstances\\a_materials.igz", &materials()), ("textures\\a_picture.igz", &picture)],
        )
    }

    fn wanted(object: &str) -> Hat {
        Hat { name: String::new(), file: "a_hatData".to_string(), object: object.to_string(), adds: Vec::new(), place: None }
    }

    #[test]
    fn a_hat_is_put_together_from_its_tree() {
        let archive = hat();
        let archive = pak::open(&archive).unwrap();
        // The list writes its name with other capitals than its own file.
        let parts = model(&[&archive], &wanted("aHat")).unwrap();
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].places, [[0.0; 3], [0.0, 1.0, 0.0], [0.0, 1.0, 1.0], [0.0, 0.0, 1.0]]);
        assert_eq!(parts[0].normals[0], [1.0, 0.0, 0.0]);
        assert_eq!(parts[0].on_picture[0], [1.0, 0.0]);
        assert_eq!(parts[0].triangles, [[0, 1, 2], [0, 2, 3]]);
        assert_eq!(parts[0].colours[0], [0.0, 1.0, 0.0, 1.0]);
        let look = &parts[0].look;
        assert_eq!((look.tint, look.cover), ([0.5, 1.0, 1.0, 1.0], Cover::Solid));
        assert_eq!(look.picture.as_ref().map(|picture| picture.width), Some(8));
        assert!(look.shine.is_some() && look.polish.is_none());
        assert_eq!(parts[1].places[1], [0.0, 12.0, 0.0]);
        assert!(parts[1].colours.is_empty());
        assert_eq!(parts[1].look.cover, Cover::Light);
        assert!(model(&[&archive], &wanted("another")).is_none());
    }

    #[test]
    fn a_tree_that_leads_to_the_same_nodes_over_and_over_is_given_up() {
        let mut build = Build::new();
        let mut node = build.object(GROUP, 0x24, &[]);
        for _ in 0..DEEPEST - 1 {
            let under = build.list(LISTED, &[node; 20]);
            node = build.object(GROUP, 0x24, &[(NODES, under)]);
        }
        build.object(SCENE, 0x20, &[(SCENE_TOP, node)]);
        let own = "<object refname=\"ahat\" type=\"CHat\"><var name=\"_modelName\" value=\"A_Hat.igb\"/></object>";
        let archive = build_chunked(0x0a, &[("a_hatdata.igx", own.as_bytes()), ("a_hat.igz", &build.finish())]);
        assert!(model(&[&pak::open(&archive).unwrap()], &wanted("ahat")).is_none());
    }

    #[test]
    fn a_damaged_model_or_material_is_no_more_than_a_hat_without_a_picture() {
        let own = "<object refname=\"ahat\" type=\"CHat\"><var name=\"_modelName\" value=\"A_Hat.igb\"/></object>";
        let picture = igz::tests::build(7, Some("U:\\a_picture.tga"), crate::DXT5_TILED, 8, 8, &[0; 1024]);
        let whole = [squares(), materials()];
        let read = |files: &[Vec<u8>; 2]| {
            let archive = build_chunked(0x0a, &[("a_hatdata.igx", own.as_bytes()), ("a_hat.igz", &files[0]), ("a_materials.igz", &files[1]), ("a_picture.igz", &picture)]);
            model(&[&pak::open(&archive).unwrap()], &wanted("ahat"))
        };
        assert!(read(&whole).is_some());
        for (index, file) in whole.iter().enumerate() {
            for at in (0..file.len()).step_by(4) {
                for value in [u32::MAX, 0x07ff_fff0, 0] {
                    let mut files = whole.clone();
                    files[index][at..at + 4].copy_from_slice(&value.to_be_bytes());
                    if let Some(parts) = read(&files) {
                        assert!(parts.len() < 100);
                    }
                }
            }
            for length in (0..file.len()).step_by(64) {
                let mut files = whole.clone();
                files[index].truncate(length);
                read(&files);
            }
        }
    }

    #[test]
    fn a_hats_number_name_and_bonuses_come_from_the_games_text() {
        let tracker = |object: &str, number: &str, adds: &[(&str, &str)]| {
            let mut text = format!("\t<object refname=\"{object}\" type=\"CHatCollectibleTracker\" root=\"true\">\n\t\t<var name=\"_hat\" ref=\"{object}_hatData.{object}\"/>\n\t\t<var name=\"_attributes\" ref=\"this.{object}_attributes\"/>\n\t\t<var name=\"_hatId\" value=\"kTfbSpyroTag_Hat_{number}\"/>\n\t</object>\n\t<object refname=\"{object}_attributes\" type=\"CCharacterAttributeList\">\n");
            (0..adds.len()).for_each(|at| text += &format!("\t\t<listitem ref=\"this.{object}_{at}\"/>\n"));
            text += "\t</object>\n";
            for (at, (stat, amount)) in adds.iter().enumerate() {
                let stat = if stat.is_empty() { String::new() } else { format!("<var name=\"_attribute\" value=\"{stat}\"/>") };
                text += &format!("\t<object refname=\"{object}_{at}\" type=\"CCharacterAttribute\">{stat}<var name=\"_value\" value=\"{amount}\"/></object>\n");
            }
            text
        };
        let list = [
            "<igx>\n\t<object refname=\"Charm\" type=\"CCharmCollectibleTracker\" root=\"true\"/>\n".to_string(),
            tracker("a", "MIN_2013", &[("eCA_Speed", "5.00000000"), ("eCA_CriticalHitChance", "2.00000000"), ("", "10.00000000")]),
            tracker("b", "Beret", &[("", "20.00000000"), ("eCA_CriticalHitMultiplier", "3.00000000")]),
            // Two of one number, a stat not known here, a number no hat adds,
            // one that isn't in the program's list and one without a name.
            tracker("c", "Fez", &[]),
            tracker("d", "Fez", &[]),
            tracker("e", "Halo", &[("eCA_BaseLuck", "2.00000000")]),
            tracker("f", "Jester", &[("eCA_Speed", "4000.00000000")]),
            tracker("g", "NoSuch", &[]),
            tracker("h", "Pot", &[]),
            "</igx>".to_string(),
        ]
        .concat();
        let language = |names: &[(&str, &str)]| {
            let text = |(object, name): &(&str, &str)| {
                let one = |field: &str, text: &str| format!("<object refname=\"t\" type=\"igLocalizedString\">\r\n<var name=\"_string\" value=\"{text}\"/><var name=\"_object\" ref=\"CollectibleTrackers.{object}\"/><var name=\"_field\" ref=\"metafield.{field}\"/></object>");
                one(HAT_NAME, name) + &one("CPurchaseableCollectibleTracker::_lockedDescription", "Buy\r\nit > here ")
            };
            format!("<igx>{}</igx>", names.iter().map(text).collect::<String>())
        };
        let english: Vec<(&str, &str)> = ["a", "b", "c", "d", "e", "f", "g"].into_iter().zip(["A", "B", "C", "D", "E", "F", "G"]).collect();
        let danish = language(&[("a", "Bo&apos;s &amp;lt; hue"), ("b", "Hue B")]);
        let permanent = build_chunked(
            0x0a,
            &[
                ("data\\collectibletrackers.igx", list.as_bytes()),
                ("data\\collectibletrackers_en.igx", language(&english).as_bytes()),
                ("data\\collectibletrackers_mx.igx", danish.as_bytes()),
            ],
        );
        let permanent = pak::open(&permanent).unwrap();
        let lines = |wanted| {
            let (language, hats) = read(&permanent, wanted).unwrap();
            (language, hats.iter().map(|(&number, hat)| hat.line(number)).collect::<Vec<_>>())
        };
        let (own, danish) = lines(Some("es-mx"));
        assert_eq!(own, "es-mx");
        assert_eq!(
            danish,
            [
                r#"{"id":15,"name":"Hue B","more":[{"stat":"health","amount":20},{"stat":"critical_damage","amount":3}],"where":"Buy it > here"}"#,
                r#"{"id":97,"name":"Bo's &lt; hue","bonuses":[{"stat":"critical","amount":2},{"stat":"speed","amount":5}],"more":[{"stat":"health","amount":10}],"where":"Buy it > here"}"#,
            ]
        );
        for wanted in [None, Some("da"), Some("xx")] {
            assert_eq!((lines(wanted).0, lines(wanted).1.len()), ("en", 2));
        }
    }

    #[test]
    fn no_text_file_is_too_damaged_to_be_passed_over() {
        for text in ["", "<", "<object", "<var name=\"a\" value=\"b\"/>", "<object refname=\"a", "<object refname=>", "<object =\"\"", "</object><listitem ref=\"a\"/>"] {
            assert!(written(text).len() <= 1, "{text}");
        }
    }
}
