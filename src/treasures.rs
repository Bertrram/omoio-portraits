//! The Legendary Treasures of SWAP Force and SuperChargers, the things a
//! player finds and puts on show in the game's hub: each one's name and flat
//! picture and, in SWAP Force, what it adds, where it is found and what it
//! costs.
//!
//! They are in the games' lists of what can be collected, beside the hats
//! (see `swap_force_hats` and `imaginators_hats`), each a
//! `CLegendaryTreasureCollectibleTracker`. The games give them no number, so
//! theirs here is the hash of the tracker's name, the one the games know a
//! name by (`igz::fnv1a`, over small letters).
//!
//! SWAP Force has 48. What one adds is a list of stats as a hat's, with more
//! of them (see `STATS`). The sentence a player sees until they have it says
//! its level, its shop or what to do for it. Nearly all have a price, those
//! that lie in a level too, but only the 17 the shop's list names are sold.
//!
//! SuperChargers has 60. It says nothing of what they add or where they are,
//! and the number that may be a price is the same for all of them, so
//! they have a name and a picture.
//!
//! Worked out from the games' files on the Wii U, 31 December 2026. What
//! each of SWAP Force's adds is what the game shows, by the list of them on
//! darkSpyro.

use crate::copy::Copy;
use crate::finds::{write_list, Find, TREASURES};
use crate::hat_pictures::write_into;
use crate::igz::{fnv1a, Objects};
use crate::imaginators_hats::{self, file, square, IGZ, TRACKERS};
use crate::output::{Output, Shown};
use crate::pak;
use crate::swap_force_hats::{self, Written};
use crate::upgrades::{by_path, ENGLISH};
use std::collections::HashMap;
use std::path::Path;

const TRACKER: &str = "CLegendaryTreasureCollectibleTracker";
const NAME: &str = "CLegendaryTreasureCollectibleTracker::_name";
const NOT_READ: &str = "The treasure's picture doesn't read.";
const NONE_READ: &str = "None of the treasures' pictures could be read.";

/// The stats of SWAP Force only its treasures add to, by the game's names
/// for them and by those in `treasures.json`. The last four are what its
/// menus call elemental boosts.
const STATS: [(&str, &str); 11] = [
    ("eCA_BaseLuck", "luck"),
    ("eCA_GoldLuck", "gold"),
    ("eCA_XpLuck", "experience"),
    ("eCA_PickupRangeLuck", "pickup_range"),
    ("eCA_FoodGain", "food"),
    ("eCA_RangedResistance", "ranged_armor"),
    ("eCA_MeleeResistance", "melee_armor"),
    ("eCA_StrengthElementalBoost", "elemental_strength"),
    ("eCA_ResistanceElementalBoost", "elemental_armor"),
    ("eCA_LuckElementalBoost", "elemental_luck"),
    ("eCA_FoodGainElementalBoost", "elemental_food"),
];
/// Fields of SWAP Force's trackers, and of its shop's list.
const PRICE: &str = "_price";
const RANK: &str = "_requiredPortalMasterRank";
const FOR_SALE: &str = "_legendaryTreasuresForSale";
const SWAP_FORCE_ICONS: &str = "archives/collectibleicons.pak";
const TEXTURE: &str = "igTextureAttr2";

/// A treasure, and the material of its flat picture.
struct Treasure {
    find: Find,
    icon: Option<String>,
}

pub struct Treasures {
    language: &'static str,
    treasures: Vec<Treasure>,
    /// The archive with their pictures, and how one is read by its
    /// material's name.
    icons: &'static str,
    picture: fn(&pak::Pak, &str) -> Option<Shown>,
}

impl Treasures {
    /// Those of SWAP Force, from its `permanent.pak`, their texts in
    /// `language` or in English. None when the list of them doesn't read.
    pub fn swap_force(permanent: &pak::Pak, language: Option<&str>) -> Option<Self> {
        let trackers = swap_force_hats::text(permanent, TRACKERS)?;
        let (language, names) = in_a_language(language, |wanted| swap_force_hats::texts(permanent, wanted, NAME))?;
        let places = swap_force_hats::places(permanent, language);
        let by_name: HashMap<&str, &Written> = trackers.iter().map(|object| (object.name.as_str(), object)).collect();
        // An object of the same file is `this.` and its name.
        let own = |name: &str| by_name.get(name.strip_prefix("this.")?).copied();
        let sold: Vec<&str> = trackers.iter().filter_map(|shop| own(shop.fields.get(FOR_SALE)?)).flat_map(|list| &list.items).filter_map(|item| item.strip_prefix("this.")).collect();
        let treasures = trackers.iter().filter(|tracker| tracker.kind == TRACKER).filter_map(|tracker| {
            let is_sold = sold.contains(&tracker.name.as_str());
            let number = |field: &str| tracker.fields.get(field).filter(|_| is_sold)?.parse().ok();
            Some(Treasure {
                find: Find {
                    place: places.get(&tracker.name).cloned(),
                    // One with a stat not known here says nothing of what it
                    // adds, and is a treasure all the same.
                    adds: swap_force_hats::adds(&by_name, tracker, &STATS).unwrap_or_default().iter().filter_map(|(stat, amount)| Some((stat_name(stat)?, *amount))).collect(),
                    price: number(PRICE),
                    rank: number(RANK),
                    ..named(&tracker.name, &names)?
                },
                icon: tracker.fields.get(swap_force_hats::TRACKER_ICON).and_then(|icon| Some(icon.split_once('.')?.0.to_string())),
            })
        });
        Self::new(language, treasures.collect(), SWAP_FORCE_ICONS, swap_force_picture)
    }

    /// The same for SuperChargers.
    pub fn superchargers(permanent: &pak::Pak, language: Option<&str>) -> Option<Self> {
        let trackers = file(&[permanent], &format!("{TRACKERS}{IGZ}"))?;
        let trackers = Objects::read(&trackers)?;
        let (language, names) = in_a_language(language, |wanted| imaginators_hats::texts(permanent, wanted, NAME))?;
        let treasures = trackers.named()?.into_iter().filter(|&(_, tracker)| trackers.kind(tracker) == Some(TRACKER)).filter_map(|(object, tracker)| {
            Some(Treasure { find: named(object, &names)?, icon: trackers.outside(tracker, imaginators_hats::TRACKER_ICON).map(|(icon, _)| icon.to_string()) })
        });
        Self::new(language, treasures.collect(), imaginators_hats::ICONS, imaginators_hats::flat)
    }

    fn new(language: &'static str, mut treasures: Vec<Treasure>, icons: &'static str, picture: fn(&pak::Pak, &str) -> Option<Shown>) -> Option<Self> {
        treasures.sort_by_key(|treasure| treasure.find.id);
        treasures.dedup_by_key(|treasure| treasure.find.id);
        (!treasures.is_empty()).then_some(Treasures { language, treasures, icons, picture })
    }

    pub fn count(&self) -> usize {
        self.treasures.len()
    }

    /// Writes the pictures and `treasures.json`, telling `done` as each
    /// picture is finished. Only a folder that can't be written to is an
    /// error.
    pub fn write(self, game: &Path, out: &mut Output, done: &(dyn Fn() + Sync)) -> Result<(), String> {
        let icons = Copy::open(game).ok().and_then(|mut copy| {
            let index = *by_path(&copy, "").get(&self.icons.to_ascii_lowercase())?;
            copy.whole(index).ok()
        });
        let icons = icons.as_deref().and_then(|icons| pak::open(icons).ok());
        let wanted: Vec<(u32, Option<&str>)> = self.treasures.iter().map(|treasure| (treasure.find.id, treasure.icon.as_deref())).collect();
        let picture = |icon: &Option<&str>| (*icon).zip(icons.as_ref()).and_then(|(icon, icons)| (self.picture)(icons, icon)).ok_or_else(|| NOT_READ.to_string());
        write_into(TREASURES, NONE_READ, &wanted, picture, out, done)?;
        let finds: Vec<Find> = self.treasures.into_iter().map(|treasure| treasure.find).collect();
        write_list(out, TREASURES, self.language, &finds)
    }
}

type Texts = (&'static str, HashMap<String, String>);

fn in_a_language(language: Option<&str>, read: impl Fn(&str) -> Option<Texts>) -> Option<Texts> {
    language.and_then(&read).or_else(|| read(ENGLISH))
}

/// The treasure of this tracker with no more than its number and its name,
/// if it has one.
fn named(tracker: &str, names: &HashMap<String, String>) -> Option<Find> {
    let name = names.get(tracker).map(|name| name.trim()).filter(|name| !name.is_empty())?;
    Some(Find { id: fnv1a(&tracker.to_ascii_lowercase()), name: name.to_string(), ..Find::default() })
}

fn stat_name(stat: &str) -> Option<&'static str> {
    let known = swap_force_hats::STATS.iter().chain(&swap_force_hats::MORE_STATS).chain(&STATS);
    known.copied().find(|&(own, _)| own == stat).map(|(_, name)| name)
}

/// A flat picture of SWAP Force's, which is the only one its material has.
fn swap_force_picture(icons: &pak::Pak, material: &str) -> Option<Shown> {
    let material = file(&[icons], &format!("{material}{IGZ}"))?;
    let material = Objects::scripts(&material)?;
    let texture = material.of_kind(TEXTURE).next()?;
    let (picture, _) = material.outside_thing(material.word(texture, swap_force_hats::TEXTURE_FILE)?)?;
    square(icons, picture)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::igz::tests::{build, build_picture};
    use crate::imaginators_hats::tests::{names_for, Build as NewBuild};
    use crate::pak::tests::build_chunked;
    use crate::swap_force_hats::tests::Build;
    use crate::upgrades::tests::{put, temporary};

    /// SWAP Force's list: one that is sold, one with a price that lies in a
    /// level, one with a stat not known here, and one without a name.
    fn swap_force_list() -> String {
        let tracker = |name: &str, stat: &str, more: &str| {
            format!(
                "<object refname=\"{name}\" type=\"{TRACKER}\"><var name=\"_iconJuiceMaterial\" ref=\"{name}_materials.{name}\"/><var name=\"_attributes\" ref=\"this.{name}_adds\"/>{more}</object>\n\
                 <object refname=\"{name}_adds\" type=\"CCharacterAttributeList\"><listitem ref=\"this.{name}_0\"/></object>\n\
                 <object refname=\"{name}_0\" type=\"CCharacterAttribute\">{stat}<var name=\"_value\" value=\"15.00000000\"/></object>\n"
            )
        };
        let price = "<var name=\"_price\" value=\"900\"/>";
        [
            "<igx>".to_string(),
            tracker("Sold", "<var name=\"_attribute\" value=\"eCA_BaseLuck\"/>", &format!("{price}<var name=\"_requiredPortalMasterRank\" value=\"37\"/>")),
            tracker("Found", "", price),
            tracker("Odd", "<var name=\"_attribute\" value=\"eCA_NoSuch\"/>", ""),
            tracker("Nameless", "", ""),
            "<object refname=\"shop\" type=\"CPurchaseableItems\"><var name=\"_legendaryTreasuresForSale\" ref=\"this.for_sale\"/></object>\n".to_string(),
            "<object refname=\"for_sale\" type=\"CLegendaryTreasureCollectibleTrackerHandleList\"><listitem value=\"this.Sold\"/></object></igx>".to_string(),
        ]
        .concat()
    }

    fn swap_force_texts(texts: &[(&str, &str, &str)]) -> String {
        let text = |(object, field, text): &(&str, &str, &str)| format!("<object refname=\"t\" type=\"igLocalizedString\"><var name=\"_string\" value=\"{text}\"/><var name=\"_object\" ref=\"CollectibleTrackers.{object}\"/><var name=\"_field\" ref=\"metafield.{field}\"/></object>");
        texts.iter().map(text).collect()
    }

    fn swap_force_material(picture: &str) -> Vec<u8> {
        let mut build = Build::new();
        let picture = build.outside(picture, "image");
        build.object(TEXTURE, 0x44, &[(swap_force_hats::TEXTURE_FILE, picture)]);
        build.finish()
    }

    fn swap_force_icons() -> Vec<u8> {
        let picture = build(7, Some("U:\\a_picture.tga"), crate::DXT5_TILED, 8, 4, &[0xff; 1024]);
        build_chunked(0x0a, &[("sold_materials.igz", &swap_force_material("A_Picture")), ("odd_materials.igz", &swap_force_material("gone")), ("textures\\a_picture.igz", &picture)])
    }

    #[test]
    fn swap_forces_treasures_have_their_sentence_and_a_price_only_when_sold() {
        let locked = "CPurchaseableCollectibleTracker::_lockedDescription";
        let english = swap_force_texts(&[("Sold", NAME, "S "), ("Sold", locked, "Buy it\r\nin the shop! "), ("Found", NAME, "F"), ("Found", locked, "Find it"), ("Odd", NAME, "O"), ("Nameless", locked, "Find it")]);
        let danish = swap_force_texts(&[("Sold", NAME, "Købt"), ("Found", NAME, "Fundet"), ("Odd", NAME, "Sær")]);
        let permanent = build_chunked(0x0a, &[("data\\collectibletrackers.igx", swap_force_list().as_bytes()), ("data\\collectibletrackers_en.igx", english.as_bytes()), ("data\\collectibletrackers_da.igx", danish.as_bytes())]);
        let permanent = pak::open(&permanent).unwrap();
        let read = |language| {
            let read = Treasures::swap_force(&permanent, language).unwrap();
            (read.language, read.treasures.into_iter().map(|treasure| (treasure.find.name.clone(), treasure.find)).collect::<HashMap<_, _>>())
        };
        let (language, finds) = read(Some("de"));
        assert_eq!((language, finds.len()), ("en", 3));
        // The number is the hash of the name in small letters, and stays.
        assert_eq!(finds["S"], Find { id: fnv1a("sold"), name: "S".into(), level: None, place: Some("Buy it in the shop!".into()), adds: vec![("luck", 15)], price: Some(900), rank: Some(37) });
        assert_eq!(finds["F"], Find { id: fnv1a("found"), name: "F".into(), place: Some("Find it".into()), adds: vec![("health", 15)], ..Find::default() });
        assert_eq!(finds["O"], Find { id: fnv1a("odd"), name: "O".into(), ..Find::default() });
        let (language, finds) = read(Some("da"));
        assert_eq!((language, finds["Købt"].place.as_ref()), ("da", None));
    }

    #[test]
    fn a_treasure_whose_picture_doesnt_read_keeps_its_line() {
        let game = temporary("treasures-swap-force");
        let names = swap_force_texts(&[("Sold", NAME, "S"), ("Found", NAME, "F"), ("Odd", NAME, "O")]);
        let permanent = build_chunked(0x0a, &[("collectibletrackers.igx", swap_force_list().as_bytes()), ("collectibletrackers_en.igx", names.as_bytes())]);
        let permanent = pak::open(&permanent).unwrap();
        put(&game.join("content/archives"), &[("CollectibleIcons.pak", swap_force_icons())]);
        let written = || {
            let mut out = Output::new(&game);
            let done = std::sync::atomic::AtomicUsize::new(0);
            Treasures::swap_force(&permanent, None).unwrap().write(&game, &mut out, &|| {
                done.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            })
            .unwrap();
            assert_eq!(done.into_inner(), 3);
            assert_eq!(std::fs::read_to_string(game.join("treasures.json")).unwrap().matches("\"id\"").count(), 3);
            out.skipped().map(|(name, _)| name.to_string()).collect::<Vec<_>>()
        };
        let mut missing = [fnv1a("found"), fnv1a("odd")];
        missing.sort_unstable();
        assert_eq!(written(), missing.map(|id| format!("treasures/{id}")));
        // Twice as wide as high in the game, and here in a square.
        let sold = std::fs::read(game.join(format!("treasures/{}.png", fnv1a("sold")))).unwrap();
        assert_eq!((&sold[16..20], &sold[20..24]), (&[0, 0, 0, 8][..], &[0, 0, 0, 8][..]));
        // And a copy without the archive has the list alone.
        std::fs::remove_file(game.join("content/archives/CollectibleIcons.pak")).unwrap();
        assert_eq!(written(), ["treasures"]);
        std::fs::remove_dir_all(game).unwrap();
    }

    #[test]
    fn superchargers_treasures_have_a_name_and_a_picture() {
        let game = temporary("treasures-superchargers");
        let mut list = NewBuild::new();
        for name in ["Treasure_A", "Treasure_B"] {
            let icon = list.outside(&format!("{name}_material"), name, true);
            let tracker = list.object(TRACKER, 0xa0, &[(imaginators_hats::TRACKER_ICON, icon), (0x50, 400)]);
            list.name(name, tracker);
        }
        let hat = list.object("CHatCollectibleTracker", 0xa0, &[]);
        list.name("Hat_a", hat);
        let names = names_for(NAME, &[("Treasure_A", "A"), ("Treasure_B", " "), ("Hat_a", "H")]);
        let permanent = build_chunked(0x0b, &[("out/CollectibleTrackers.igz", &list.finish()), ("out/CollectibleTrackers_en.lng", &names)]);
        let permanent = pak::open(&permanent).unwrap();
        let mut material = NewBuild::new();
        material.outside("a_picture", "image", true);
        let icons = build_chunked(0x0b, &[("out/Treasure_A_material.igz", &material.finish()), ("out/a_picture.igz", &build_picture(4, &[0xff; 1024]))]);
        put(&game.join("content/archives"), &[("CollectibleTrackerIcons.pak", icons)]);
        let mut out = Output::new(&game);
        Treasures::superchargers(&permanent, Some("da")).unwrap().write(&game, &mut out, &|| {}).unwrap();
        let id = fnv1a("treasure_a");
        assert_eq!(std::fs::read_to_string(game.join("treasures.json")).unwrap(), format!("{{\"version\":1,\"language\":\"en\",\"treasures\":[\n{{\"id\":{id},\"name\":\"A\"}}\n]}}\n"));
        assert!(game.join(format!("treasures/{id}.png")).exists() && out.skipped().next().is_none());
        std::fs::remove_dir_all(game).unwrap();
    }

    #[test]
    fn a_damaged_list_or_picture_is_no_crash() {
        let list = swap_force_list();
        let names = swap_force_texts(&[("Sold", NAME, "S"), ("Found", NAME, "F")]);
        for length in 0..list.len() {
            let permanent = build_chunked(0x0a, &[("collectibletrackers.igx", &list.as_bytes()[..length]), ("collectibletrackers_en.igx", &names.as_bytes()[..length.min(names.len())])]);
            if let Some(read) = Treasures::swap_force(&pak::open(&permanent).unwrap(), None) {
                assert!(read.count() <= 2);
            }
        }
        let icons = swap_force_icons();
        for at in 0..icons.len() {
            let mut damaged = icons.clone();
            damaged[at] ^= 0xff;
            for icons in [&damaged[..], &icons[..at]] {
                if let Ok(icons) = pak::open(icons) {
                    swap_force_picture(&icons, "sold_materials");
                }
            }
        }
        // One said to be so high that a square around it would fill the memory.
        let high = build(7, None, crate::DXT5_TILED, 4, 65532, &vec![0; 512 * 1024]);
        let icons = build_chunked(0x0a, &[("sold_materials.igz", &swap_force_material("a_picture")), ("a_picture.igz", &high)]);
        assert!(swap_force_picture(&pak::open(&icons).unwrap(), "sold_materials").is_none());
        let whole = swap_force_material("a_picture");
        for at in (0..whole.len()).step_by(4) {
            for value in [u32::MAX, 0x07ff_fff0, 0] {
                let mut damaged = whole.clone();
                damaged[at..at + 4].copy_from_slice(&value.to_be_bytes());
                for material in [&damaged[..], &whole[..at]] {
                    let icons = build_chunked(0x0a, &[("sold_materials.igz", material)]);
                    assert!(swap_force_picture(&pak::open(&icons).unwrap(), "sold_materials").is_none());
                }
            }
        }
    }
}
