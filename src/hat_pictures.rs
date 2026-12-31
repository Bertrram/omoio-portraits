//! A picture of each hat, drawn from the hat's own model, as the games have
//! a flat picture of only some: Giants' shop shows 52 of its 89 hats and
//! Trap Team's 72 of 242. Written as `hats/<number>.png`, with the number a
//! figure keeps the hat by, beside `hats.json`.
//!
//! Each hat has an archive of its own, `outfit/hat_<place>.bld`, with its
//! place in the set of names three digits long, whose script holds the hat's
//! model and pictures and an actor named `Hat_<place>`. A file without that
//! actor isn't taken for the hat.
//!
//! In Giants the model is a tree: the hat's body, a `tfbPhysicsBody`, points
//! to its first node at 0x20. A group and a transform list the nodes under
//! them at 0x20, and a transform has four rows of four floats at 0x30. A
//! `tfbRuntimeTechniqueInstance` is a part of the model: its shape at 0x28
//! and what it looks like, a list, at 0x30. In Trap Team the parts are in a
//! list of `Drawable`s, each with its material at 0x08, its shape at 0x0C
//! and at 0x14 which of the `Entity`s in another list moves it, 0xFFFF for
//! none. An entity has its transform at 0x08 and the one it hangs from at
//! 0x10. A material lists its looks at 0x24, the one the game normally shows
//! first.
//!
//! Spyro's Adventure on the Wii has the same tree, but with all its hats in
//! the script of `permanent/global.bld`, each with an actor named by its
//! number, `Hat_(12)`, that points to its model.
//!
//! A look is a list of settings. One binds a picture to a unit, the number
//! at 0x08, 16 bits: unit 0 is the picture with the colours. Others give a
//! colour to multiply it by, say it has holes, or that what is behind shows
//! through. Worked out from the games' files, 30 December 2026.

use crate::copy::Copy;
use crate::edge::{self, Mesh};
use crate::igz::Objects;
use crate::imaginators_hats::sheen;
use crate::output::{Output, Shown};
use crate::pak;
use crate::render::{draw, Cover, Look, Part, Surroundings, Texture};
use crate::strips;
use crate::upgrades::{by_path, entry, SCRIPT};
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const FOLDER: &str = "hats";
const FILES: &str = "outfit/hat_";
const FILE_END: &str = ".bld";
const ACTOR: &str = "tfbActorInfo";
/// Trap Team's Storm Hat is a cloud of particles and no model, so it gets
/// the picture the shop shows it with, on its round ground: the one in
/// `misc/storeitem_hat_<place>.arc` this wide at least.
const SHOP: &str = "misc/storeitem_hat_";
const SHOP_END: &str = ".arc";
const SHOP_WIDE: usize = 256;
/// Less cover than this in the shop's picture is a faint haze past the round
/// ground, which would show as a band on a dark page.
const SHOP_HAZE: u8 = 16;
/// More than any hat has: the most in the games are some twenty parts and
/// six thousand triangles.
pub const MOST_PARTS: usize = 200;
const MOST_TRIANGLES: usize = 100_000;
pub const DEEPEST: usize = 16;

const BODY: &str = "tfbPhysicsBody";
const BODY_NODE: usize = 0x20;
/// The last two are those of a hat with bones, the Eye Hat, which is drawn
/// as it was made.
const GROUPS: [&str; 3] = ["igGroup", "igActor2", "igBlendMatrixSelect"];
const TRANSFORM: &str = "igTransform";
const NODES: usize = 0x20;
const ROWS: usize = 0x30;
const TECHNIQUE: &str = "tfbRuntimeTechniqueInstance";
const TECHNIQUE_SHAPE: usize = 0x28;
const TECHNIQUE_LOOK: usize = 0x30;

const PARTS: &str = "DrawableList";
const PART: &str = "Drawable";
const PART_MATERIAL: usize = 0x08;
const PART_SHAPE: usize = 0x0c;
const PART_ENTITY: usize = 0x14;
const NO_ENTITY: u16 = 0xffff;
const ENTITIES: &str = "EntityList";
/// Where Trap Team's actor has its model, that model's body what it is made
/// of, and that its lists of parts and of what moves them.
const TRAP_TEAM_MODEL: usize = 0xec;
const BODY_CONTENTS: usize = 0x30;
const CONTENTS_PARTS: usize = 0x14;
const CONTENTS_ENTITIES: usize = 0x18;
/// The body of a model that is only there to hang others on.
const UNSEEN: &str = "inviso.ma";
/// Where a model has its list of places to hang others on, and those where
/// they are and how they are turned.
const MODEL_HANGERS: usize = 0x28;
const HANGER_PLACE: usize = 0x24;
const HANGER_TIP: usize = 0x30;
const ENTITY_TRANSFORM: usize = 0x08;
const ENTITY_ABOVE: usize = 0x10;
const MATERIAL_LOOKS: usize = 0x24;
/// The list a material's look is, whose items are at 0x10.
const LOOK: &str = "igCachedAttrList";
const LOOK_ITEMS: usize = 0x10;

/// Spyro's Adventure keeps all its hats in one script. The actor points to
/// its hat's model at 0xDC and that to its body at 0x14.
const ALL_HATS: &str = "permanent/global.bld";
const MODEL: &str = "tfbPhysicsModel";
const ACTOR_MODEL: usize = 0xdc;
const MODEL_BODY: usize = 0x14;

const SHAPE: &str = "igEdgeGeometryAttr";
const SHAPE_LIST: usize = 0x10;

/// The settings a look can have.
const BINDS: [&str; 2] = ["tfbTextureBindAttr", "tfbAlphaTextureUnitIDAttr"];
const BIND_UNIT: usize = 0x08;
const BIND_TEXTURE: usize = 0x10;
const TEXTURE_IMAGE: usize = 0x30;
const COLOURS: u16 = 0;
const POLISH: u16 = 2;
const SURROUNDINGS: u16 = 3;
const GLOW: u16 = 5;
const GIANTS_POLISH: u16 = 6;
const BLEND_FACTORS: &str = "tfbMulti2Layer4BlendFactorsAttr";
const FIXED_ALPHAS: &str = "tfbMulti2FixedAlphaValuesAttr";
/// Spyro's Adventure binds one picture, or a list of them, each with its
/// texture at 0x08 and its unit at 0x0C.
const ONE_PICTURE: &str = "tfbMulti2TextureAttr";
const PICTURES: &str = "tfbMulti2TextureStateAttr";
const LISTED_TEXTURE: usize = 0x08;
const LISTED_UNIT: usize = 0x0c;
const FLAGS: &str = "tfbMulti2BasicFlagsAttr";
/// The flag of its metals, whose surroundings colour them.
const COLOURING: u32 = 0x4000_0000;
/// How strongly its other parts show theirs, as it looks right.
const WII_STRENGTH: f32 = 0.25;
const TINT: &str = "igColorAttr";
const GIANTS_TINTS: [&str; 2] = ["tfbMaterialTintAttr", "tfbMulti2MaterialTintAttr"];
const HOLES: [&str; 2] = ["CAlphaClipAttr", "igAlphaStateAttr"];
const THROUGH: &str = "igBlendStateAttr";
/// How what shows through is put on what is behind: with 1 for the second
/// word it is added to it.
const BLEND: &str = "igBlendFunctionAttr";
const SHEEN: &str = "CIridescentParametersAttr";
const ADDED: u32 = 1;
const NUMBERS: &str = "igShaderParametersAttr";
const NUMBERS_LIST: usize = 0x14;
const HAZE: &str = "tfbfxwarp__";
const SETTING: usize = 0x10;

pub const NOT_READ: &str = "The hat's model doesn't read.";
const NONE_READ: &str = "None of the hats' models read.";
pub const NOTHING_SHOWN: &str = "The hat's model has nothing to show.";
/// Less than this of every colour is black.
const BLACK: f32 = 0.03;
/// How many hats are drawn at once, on a computer with as many cores.
const AT_ONCE: usize = 4;

/// The hats' files in a copy of a game, ready to be drawn.
pub struct Hats {
    copy: Copy,
    /// Each hat's place in the set of names and where it is.
    files: Vec<(u32, Kept)>,
    /// The script with all the hats of Spyro's Adventure.
    shared: Vec<u8>,
}

/// Where a hat is: in an archive of its own, with the shop's for it, or in
/// the script all of them share.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Kept {
    Own(usize, Option<usize>),
    Shared,
}

impl Hats {
    /// None for a copy without them, as Omoio makes one of a disc image for
    /// an older version of this program.
    pub fn find(path: &Path, root: &str) -> Option<Self> {
        let mut copy = Copy::open(path).ok()?;
        let paths = by_path(&copy, root);
        let mut files: Vec<_> = paths
            .iter()
            .filter_map(|(path, &index)| {
                let place = path.strip_prefix(FILES)?.strip_suffix(FILE_END)?;
                Some((place.parse().ok()?, Kept::Own(index, paths.get(&format!("{SHOP}{place}{SHOP_END}")).copied())))
            })
            .collect();
        let mut shared = Vec::new();
        if files.is_empty() {
            shared = entry(&pak::open(&copy.whole(*paths.get(ALL_HATS)?).ok()?).ok()?, SCRIPT)?;
            let script = Objects::scripts(&shared)?;
            files = script.of_kind(ACTOR).filter_map(|actor| Some((shared_place(script.name(actor)?)?, Kept::Shared))).collect();
        }
        files.sort_unstable();
        (!files.is_empty()).then_some(Hats { copy, files, shared })
    }

    /// Leaves only the hats `wanted` says yes to, by their places.
    pub fn keep(&mut self, wanted: impl Fn(u32) -> bool) {
        self.files.retain(|&(place, ..)| wanted(place));
    }

    pub fn count(&self) -> usize {
        self.files.len()
    }

    /// Draws every hat, `number` giving a hat's number from its place, and
    /// tells `done` as each is finished. One that doesn't read is passed
    /// over. Only a folder that can't be written to is an error.
    pub fn write(self, number: impl Fn(u32) -> u32, out: &mut Output, done: &(dyn Fn() + Sync)) -> Result<(), String> {
        let hats: Vec<_> = self.files.into_iter().map(|(place, kept)| (number(place), (place, kept))).collect();
        let copy = Mutex::new(self.copy);
        let whole = |index: usize| copy.lock().map_err(|_| NOT_READ.to_string())?.whole(index);
        let draw = |&(place, ref kept): &(u32, Kept)| match *kept {
            Kept::Own(archive, shop) => {
                let shown = whole(archive).and_then(|archive| drawn(&entry(&pak::open(&archive)?, SCRIPT).ok_or(NOT_READ)?, place));
                shown.or_else(|why| shop.and_then(|shop| shown_in_shop(&whole(shop).ok()?)).ok_or(why))
            }
            Kept::Shared => drawn(&self.shared, place),
        };
        write_each(&hats, draw, out, done)
    }
}

/// Writes the picture `draw` makes of each hat, given with its number, and
/// tells `done` as each is finished. One it can't make is passed over. Only
/// a folder that can't be written to is an error.
pub fn write_each<T: Sync>(hats: &[(u32, T)], draw: impl Fn(&T) -> Result<Shown, String> + Sync, out: &mut Output, done: &(dyn Fn() + Sync)) -> Result<(), String> {
    write_into(FOLDER, NONE_READ, hats, draw, out, done)
}

/// The same into another folder, `kind`, for what isn't a hat, `none_read`
/// saying that not one could be drawn.
pub fn write_into<T: Sync>(kind: &str, none_read: &str, things: &[(u32, T)], draw: impl Fn(&T) -> Result<Shown, String> + Sync, out: &mut Output, done: &(dyn Fn() + Sync)) -> Result<(), String> {
    let folder = out.folder().join(kind);
    std::fs::create_dir_all(&folder).map_err(|_| format!("Couldn't make the folder for the {kind}' pictures."))?;
    // Each thread takes the next one no other has: only reading the copy
    // has to wait its turn, as there is one of it.
    let next = AtomicUsize::new(0);
    let draw_some = || -> Result<Vec<(u32, String)>, String> {
        let mut skipped = Vec::new();
        while let Some((number, thing)) = things.get(next.fetch_add(1, Ordering::Relaxed)) {
            match draw(thing) {
                Ok((rgba, width, height)) => super::write(&folder.join(format!("{number}.png")), width, height, &rgba)?,
                Err(why) => skipped.push((*number, why)),
            }
            done();
        }
        Ok(skipped)
    };
    let threads = std::thread::available_parallelism().map_or(1, usize::from).min(AT_ONCE);
    let ended: Vec<_> = std::thread::scope(|scope| {
        let started: Vec<_> = (0..threads).map(|_| scope.spawn(draw_some)).collect();
        started.into_iter().map(|thread| thread.join()).collect()
    });
    let mut skipped = Vec::new();
    for some in ended {
        skipped.extend(some.map_err(|_| NOT_READ.to_string())??);
    }
    if skipped.len() > 1 && skipped.len() == things.len() {
        // Not damage but a game that keeps its models another way, as
        // Trap Team may on the Wii U: one line says it.
        out.skip(kind, none_read);
        return Ok(());
    }
    skipped.sort();
    for (number, why) in skipped {
        out.skip(&format!("{kind}/{number}"), &why);
    }
    Ok(())
}

/// The place of the hat a shared script's actor is, named `Hat_(12)` by the
/// hat's number, which is one more.
fn shared_place(actor: &str) -> Option<u32> {
    actor.strip_prefix("Hat_(")?.strip_suffix(')')?.parse::<u32>().ok()?.checked_sub(1)
}

fn drawn(script: &[u8], place: u32) -> Result<Shown, String> {
    let parts = model(script, place).ok_or(NOT_READ)?;
    draw(&parts).ok_or_else(|| NOTHING_SHOWN.to_string())
}

/// The picture the shop shows a hat or a trinket with, from the shop's archive for it.
pub fn shown_in_shop(archive: &[u8]) -> Option<Shown> {
    let archive = pak::open(archive).ok()?;
    archive.files.iter().find_map(|file| {
        let (rgba, width, height) = super::shown_file(&archive, file).ok()?;
        let small = || (centred(&super::shrink(&rgba, (width, height), (SHOP_WIDE, SHOP_WIDE)), SHOP_WIDE), SHOP_WIDE, SHOP_WIDE);
        (width == height && width >= SHOP_WIDE).then(small)
    })
}

/// A square picture without its haze, what is left moved to the middle.
pub fn centred(rgba: &[u8], side: usize) -> Vec<u8> {
    let seen = |at: usize| rgba[at * 4 + 3] >= SHOP_HAZE;
    // How far to move it one way, from the first and the last place seen.
    let shift = |place: fn(usize, usize) -> usize| {
        let places = || (0..side * side).filter(|&at| seen(at)).map(|at| place(at, side));
        places().min().zip(places().max()).map_or(0, |(first, last)| (side as isize - 1 - (first + last) as isize) / 2)
    };
    let (right, down) = (shift(|at, side| at % side), shift(|at, side| at / side));
    let mut out = vec![0; side * side * 4];
    for at in (0..side * side).filter(|&at| seen(at)) {
        let (x, y) = ((at % side).checked_add_signed(right), (at / side).checked_add_signed(down));
        if let (Some(x), Some(y)) = (x, y) {
            out[(y * side + x) * 4..][..4].copy_from_slice(&rgba[at * 4..][..4]);
        }
    }
    out
}

/// The parts of the hat's model, each where it belongs.
fn model(script: &[u8], place: u32) -> Option<Vec<Part>> {
    let objects = Objects::scripts(script)?;
    let own = format!("Hat_{place:03}");
    let named = |name: &str| name.eq_ignore_ascii_case(&own) || shared_place(name) == Some(place);
    let actor = objects.of_kind(ACTOR).find(|&actor| objects.name(actor).is_some_and(named))?;
    let mut model = Model::new(&objects);
    if let Some(parts) = objects.of_kind(PARTS).next() {
        model.drawables(parts, objects.of_kind(ENTITIES).next(), &AS_IT_IS)?;
    } else if objects.name(actor).and_then(shared_place).is_some() {
        model.one_script = true;
        let body = objects.object(objects.object(actor, ACTOR_MODEL)?, MODEL_BODY)?;
        model.node(objects.object(body, BODY_NODE)?, AS_IT_IS, 0)?;
    } else {
        model.giants = true;
        for body in objects.of_kind(BODY) {
            if let Some(node) = objects.object(body, BODY_NODE) {
                model.node(node, AS_IT_IS, 0)?;
            }
        }
    }
    sensible(model.parts)
}

/// The parts of the model of Trap Team's actor `own`, or with `together`
/// those of every actor in its script: a trinket that moves is several,
/// each with a model, hung on its own, which often isn't seen itself.
pub fn trap_team_model(script: &[u8], own: &str, together: bool) -> Option<Vec<Part>> {
    let objects = Objects::scripts(script)?;
    let is_own = |&actor: &usize| objects.name(actor) == Some(own);
    let model_of = |actor: usize| objects.object(actor, TRAP_TEAM_MODEL).filter(|&kept| objects.kind(kept) == Some(MODEL));
    let own_model = model_of(objects.of_kind(ACTOR).find(is_own)?)?;
    let hung = hanger(&objects, own_model).unwrap_or(AS_IT_IS);
    let mut model = Model { sheens: true, ..Model::new(&objects) };
    let mut drawn = Vec::new();
    for actor in objects.of_kind(ACTOR).filter(|actor| together || is_own(actor)) {
        let Some(kept) = model_of(actor) else {
            continue;
        };
        let body = objects.object(kept, MODEL_BODY)?;
        if drawn.contains(&body) || objects.name(body).is_some_and(|name| name.ends_with(UNSEEN)) {
            continue;
        }
        drawn.push(body);
        let contents = objects.object(body, BODY_CONTENTS)?;
        let place = if is_own(&actor) { AS_IT_IS } else { hung };
        model.drawables(objects.object(contents, CONTENTS_PARTS)?, objects.object(contents, CONTENTS_ENTITIES), &place)?;
    }
    sensible(model.parts)
}

/// Where a model has others hung on it, the first of its places for that:
/// how far it is moved, and how it is tipped back, in degrees.
fn hanger(objects: &Objects, model: usize) -> Option<Rows> {
    let first = *objects.list(objects.object(model, MODEL_HANGERS)?)?.first()?;
    let number = |field: usize| objects.float(first, field).filter(|number| number.is_finite());
    let (sine, cosine) = number(HANGER_TIP)?.to_radians().sin_cos();
    let moved = [number(HANGER_PLACE)?, number(HANGER_PLACE + 4)?, number(HANGER_PLACE + 8)?];
    Some([[1.0, 0.0, 0.0], [0.0, cosine, -sine], [0.0, sine, cosine], moved])
}

/// The parts, unless they are none or more than any hat has, as a damaged
/// file can say.
pub fn sensible(parts: Vec<Part>) -> Option<Vec<Part>> {
    let triangles: usize = parts.iter().map(|part| part.triangles.len()).sum();
    (!parts.is_empty() && parts.len() <= MOST_PARTS && triangles <= MOST_TRIANGLES).then_some(parts)
}

/// Whether over a quarter of the corners that cover anything are black.
fn mostly_black(colours: &[[f32; 4]]) -> bool {
    let covering = || colours.iter().filter(|colour| colour[3] > 0.0);
    let black = covering().filter(|colour| colour[..3].iter().all(|&channel| channel < BLACK)).count();
    black * 4 > covering().count()
}

/// How bright a picture is over all, from 0 to 1.
fn brightness(picture: &Texture) -> f32 {
    let sum: u64 = picture.rgba.chunks_exact(4).flat_map(|pixel| &pixel[..3]).map(|&channel| u64::from(channel)).sum();
    sum as f32 / (picture.width * picture.height * 3 * 255) as f32
}

/// Four rows: what x, y and z are turned into, and how far it is moved.
type Rows = [[f32; 3]; 4];
const AS_IT_IS: Rows = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0; 3]];

fn turned(rows: &Rows, [x, y, z]: [f32; 3]) -> [f32; 3] {
    [0, 1, 2].map(|axis| x * rows[0][axis] + y * rows[1][axis] + z * rows[2][axis])
}

fn moved(rows: &Rows, place: [f32; 3]) -> [f32; 3] {
    let place = turned(rows, place);
    [0, 1, 2].map(|axis| place[axis] + rows[3][axis])
}

/// `inner` done first and then `outer`.
fn both(inner: &Rows, outer: &Rows) -> Rows {
    [turned(outer, inner[0]), turned(outer, inner[1]), turned(outer, inner[2]), moved(outer, inner[3])]
}

struct Model<'a> {
    objects: &'a Objects<'a>,
    /// Each picture already read, by where it is.
    pictures: HashMap<usize, Option<Rc<Texture>>>,
    parts: Vec<Part>,
    giants: bool,
    /// Whether it is Spyro's Adventure's, where all hats share a script.
    one_script: bool,
    /// Whether colours that change as a part turns are drawn. The hats have
    /// been without them, and look as they should.
    sheens: bool,
}

impl<'a> Model<'a> {
    fn new(objects: &'a Objects<'a>) -> Self {
        Model { objects, pictures: HashMap::new(), parts: Vec::new(), giants: false, one_script: false, sheens: false }
    }

    /// Giants' tree, from one of its nodes down.
    fn node(&mut self, node: usize, above: Rows, depth: usize) -> Option<()> {
        let objects = self.objects;
        if depth > DEEPEST || self.parts.len() > MOST_PARTS {
            return None;
        }
        match objects.kind(node)? {
            TECHNIQUE => {
                let settings = objects.list(objects.object(node, TECHNIQUE_LOOK)?)?;
                self.part(objects.object(node, TECHNIQUE_SHAPE)?, &settings, &above)?;
            }
            kind if GROUPS.contains(&kind) || kind == TRANSFORM => {
                let rows = if kind == TRANSFORM { both(&self.rows(node)?, &above) } else { above };
                if let Some(nodes) = objects.object(node, NODES) {
                    for under in objects.list(nodes)? {
                        self.node(under, rows, depth + 1)?;
                    }
                }
            }
            _ => {}
        }
        Some(())
    }

    /// Trap Team's list of parts, and the one of what moves them, all of it
    /// put in `place`.
    fn drawables(&mut self, drawables: usize, entities: Option<usize>, place: &Rows) -> Option<()> {
        let objects = self.objects;
        let drawables = objects.list(drawables)?;
        let entities = entities.map_or(Some(Vec::new()), |list| objects.list(list))?;
        for &drawable in drawables.iter().take(MOST_PARTS + 1) {
            if objects.kind(drawable) != Some(PART) {
                return None;
            }
            let mut rows = AS_IT_IS;
            let mut above = objects.half(drawable, PART_ENTITY)?;
            for _ in 0..DEEPEST {
                if above == NO_ENTITY {
                    break;
                }
                let entity = *entities.get(usize::from(above))?;
                rows = both(&rows, &self.rows(objects.object(entity, ENTITY_TRANSFORM)?)?);
                above = objects.half(entity, ENTITY_ABOVE)?;
            }
            let looks = objects.list(objects.object(objects.object(drawable, PART_MATERIAL)?, MATERIAL_LOOKS)?)?;
            let look = looks.into_iter().find(|&look| objects.kind(look) == Some(LOOK))?;
            let settings = objects.items(look, LOOK_ITEMS)?;
            self.part(objects.object(drawable, PART_SHAPE)?, &settings, &both(&rows, place))?;
        }
        Some(())
    }

    fn rows(&self, transform: usize) -> Option<Rows> {
        let mut rows = AS_IT_IS;
        for (row, numbers) in rows.iter_mut().enumerate() {
            for (axis, number) in numbers.iter_mut().enumerate() {
                *number = self.objects.float(transform, ROWS + row * 16 + axis * 4).filter(|number| number.is_finite())?;
            }
        }
        Some(rows)
    }

    /// A part with this shape and look, moved by `rows`.
    fn part(&mut self, shape: usize, settings: &[usize], rows: &Rows) -> Option<()> {
        let objects = self.objects;
        let meshes = match objects.kind(shape) {
            Some(SHAPE) => {
                let segments = objects.list(objects.object(shape, SHAPE_LIST)?)?;
                let mesh = |&segment: &usize| edge::mesh(objects, segment).filter(|_| objects.kind(segment) == Some(edge::SEGMENT));
                segments.iter().map(mesh).collect::<Option<Vec<_>>>()?
            }
            Some(strips::PIECE) => vec![strips::mesh(objects, shape)?],
            _ => return Some(()),
        };
        let Some(look) = self.look(settings) else {
            return Some(());
        };
        for Mesh { places, normals, mut colours, on_picture, triangles } in meshes {
            if self.giants || mostly_black(&colours) {
                // Giants' corners are darkened for its levels' light, some
                // twice as much as others, and a few of Trap Team's hold
                // something else than a colour: the game doesn't show its
                // Balloon Hat black. Only their cover is used.
                colours.iter_mut().for_each(|colour| colour[..3].fill(1.0));
            }
            self.parts.push(Part {
                places: places.into_iter().map(|place| moved(rows, place)).collect(),
                normals: normals.into_iter().map(|normal| turned(rows, normal)).collect(),
                colours,
                on_picture,
                triangles,
                look: look.clone(),
            });
        }
        Some(())
    }

    /// `None` for what isn't drawn: Trap Team's heat haze, which bends what is
    /// behind it.
    fn look(&mut self, settings: &[usize]) -> Option<Look> {
        let objects = self.objects;
        let mut look = Look { picture: None, tint: [1.0; 4], cover: Cover::Solid, glow: 0.0, gleam: 0.12, polish: None, shine: None, sheen: None, surroundings: None };
        let mut colouring = false;
        let mut strength = 1.0;
        let mut light = false;
        for &setting in settings {
            let Some(kind) = objects.kind(setting) else { continue };
            if BINDS.contains(&kind) {
                let unit = objects.half(setting, BIND_UNIT).unwrap_or(u16::MAX);
                let mut bound = || self.texture(setting, BIND_TEXTURE);
                match (unit, kind == BINDS[1]) {
                    (COLOURS, _) => look.picture = bound(),
                    (SURROUNDINGS, true) => look.surroundings = bound().map(|picture| Surroundings { picture, strength: 1.0, colouring: false }),
                    (GIANTS_POLISH, true) | (POLISH, false) => look.polish = bound(),
                    (GLOW, false) => look.glow = bound().map_or(0.0, |picture| brightness(&picture)),
                    _ => {}
                }
            } else if kind == ONE_PICTURE {
                look.picture = self.texture(setting, SETTING);
            } else if kind == PICTURES {
                strength = WII_STRENGTH;
                for listed in objects.object(setting, SETTING).and_then(|list| objects.list(list)).unwrap_or_default() {
                    let picture = self.texture(listed, LISTED_TEXTURE);
                    match objects.word(listed, LISTED_UNIT).and_then(|unit| u16::try_from(unit).ok()) {
                        Some(COLOURS) => look.picture = picture,
                        Some(SURROUNDINGS) => look.surroundings = picture.map(|picture| Surroundings { picture, strength, colouring }),
                        _ => {}
                    }
                }
            } else if kind == FLAGS && objects.word(setting, SETTING).is_some_and(|flags| flags & COLOURING != 0) {
                (colouring, strength) = (true, 1.0);
            } else if kind == BLEND_FACTORS {
                colouring = objects.float(setting, SETTING + 8) == Some(1.0);
            } else if kind == FIXED_ALPHAS {
                strength = objects.float(setting, SETTING + 12).filter(|strength| (0.0..=4.0).contains(strength)).unwrap_or(1.0);
            } else if kind == TINT {
                if let [Some(red), Some(green), Some(blue), Some(alpha)] = [0, 4, 8, 12].map(|more| objects.float(setting, SETTING + more)) {
                    look.tint = [red, green, blue, alpha];
                }
            } else if GIANTS_TINTS.contains(&kind) {
                let [alpha, blue, green, red] = objects.word(setting, SETTING).unwrap_or(u32::MAX).to_be_bytes().map(|byte| f32::from(byte) / 255.0);
                look.tint = [red, green, blue, alpha];
            } else if HOLES.contains(&kind) && look.cover == Cover::Solid {
                look.cover = Cover::Holes;
            } else if kind == THROUGH && self.one_script {
                // The Wii's pictures have pixels that are there or not.
                look.cover = Cover::Holes;
            } else if kind == THROUGH {
                look.cover = Cover::Through;
            } else if kind == SHEEN && self.sheens {
                look.sheen = sheen(objects, setting);
            } else if kind == BLEND {
                light = objects.word(setting, SETTING + 4) == Some(ADDED);
            } else if kind == NUMBERS && self.is_haze(setting) {
                return None;
            }
        }
        if let Some(around) = &mut look.surroundings {
            (around.colouring, around.strength) = (colouring, strength);
        }
        if light && look.cover == Cover::Through {
            look.cover = Cover::Light;
        }
        Some(look)
    }

    /// Whether a list of a shader's numbers has the haze's.
    fn is_haze(&self, numbers: usize) -> bool {
        let objects = self.objects;
        let numbers = objects.object(numbers, NUMBERS_LIST).and_then(|list| objects.list(list)).unwrap_or_default();
        numbers.into_iter().any(|number| objects.name(number).is_some_and(|name| name.starts_with(HAZE)))
    }

    /// The picture of the texture a field points to.
    fn texture(&mut self, object: usize, field: usize) -> Option<Rc<Texture>> {
        let texture = self.objects.object(object, field)?;
        self.picture(self.objects.object(texture, TEXTURE_IMAGE)?)
    }

    fn picture(&mut self, image: usize) -> Option<Rc<Texture>> {
        let objects = self.objects;
        self.pictures
            .entry(image)
            .or_insert_with(|| {
                let picture = objects.image(image)?;
                Some(Rc::new(Texture { rgba: super::rows(&picture).ok()?, width: picture.width, height: picture.height }))
            })
            .clone()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::pak::tests::{build_trap_team, build_wii};
    use crate::upgrades::tests::{put, temporary, Build};

    /// A picture of one colour, in RGB565: 4 x 4 as the PS3 has it, or 8 x 8
    /// as the Wii does.
    fn texture(build: &mut Build, colour: u16) -> u32 {
        if build.version() == 5 {
            let block = [&colour.to_be_bytes()[..], &[0; 6]].concat();
            build.texture(crate::CMPR, 8, &block.repeat(4))
        } else {
            build.texture(crate::DXT1_TILE_PS3, 4, &[&colour.to_le_bytes()[..], &[0; 6]].concat())
        }
    }

    /// An upright square as the PS3 has one.
    fn segment(build: &mut Build) -> u32 {
        let places: Vec<u8> = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].iter().flat_map(|[x, y]: &[f32; 2]| [*x, *y, 0.0]).flat_map(f32::to_be_bytes).collect();
        let settings = build.block(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 6, 0, 0, 0, 0]);
        // Four new corners, the second triangle on the first's third side.
        let triangles = build.block(&[0, 0, 0, 0, 0, 1, 0, 0, 0, 0b1100_0000]);
        let places = build.block(&places);
        let rest = build.block(&[0; 16]);
        let layout = build.block(&[1, 4, 0, 0, 0, 0, 0, 0, 0, 3, 2, 0, 4, 8, 0, 0]);
        let fields: Vec<(usize, u32)> = [(0x08, settings), (0x10, triangles), (0x1c, places), (0x38, rest), (0x78, layout)]
            .into_iter()
            .flat_map(|(field, [size, pointer])| [(field, size), (field + 4, pointer)])
            .collect();
        build.add(edge::SEGMENT, "", &fields)
    }

    /// The same as the Wii has it.
    fn piece(build: &mut Build) -> u32 {
        let mut corners: Vec<u8> = [[0i16, 0], [16, 0], [16, 16], [0, 16]].iter().flat_map(|[x, y]| [x.to_be_bytes(), y.to_be_bytes(), [0; 2], [0, 0], [64, 0]].concat()).collect();
        corners.resize(64 + 32, 0);
        corners.extend([0, 0, 0, 4, 0, 0, 0, 6, 0, 0, 0, 8]);
        let corners = build.numbered(&corners);
        let order = build.numbered(&[0x9f, 0, 4, 0, 0, 0, 1, 1, 1, 3, 3, 3, 2, 2, 2, 0]);
        let format = build.add("igVertexFormat", "", &[(8, 14)]);
        let corners = build.add("igVertexBuffer", "", &[(8, 4), (0x14, corners), (0x18, format)]);
        let order = build.add("igIndexBuffer", "", &[(8, 4), (0x0c, 0x8000_0004), (0x14, order)]);
        build.add(strips::PIECE, "", &[(0x10, corners), (0x14, order)])
    }

    /// A tree with the piece in it, moved, as the first two games have.
    fn body(build: &mut Build, shape: u32, setting: u32) -> u32 {
        let settings = build.list("igNodeList", &[setting]);
        let part = build.add(TECHNIQUE, "a part", &[(TECHNIQUE_SHAPE, shape), (TECHNIQUE_LOOK, settings)]);
        let parts = build.list("igNodeList", &[part]);
        let one = 1f32.to_bits();
        let moved = build.add(TRANSFORM, "", &[(NODES, parts), (ROWS, one), (ROWS + 0x14, one), (ROWS + 0x28, one), (ROWS + 0x30, one)]);
        let nodes = build.list("igNodeList", &[moved]);
        let group = build.add("igGroup", "a hat", &[(NODES, nodes)]);
        build.add(BODY, "a hat", &[(BODY_NODE, group)])
    }

    /// The model of a square of one colour: a body in Giants, and the list
    /// of its parts in Trap Team.
    fn square(build: &mut Build, colour: u16) -> u32 {
        let texture = texture(build, colour);
        let segment = segment(build);
        let segments = build.list("igNodeList", &[segment]);
        let shape = build.add(SHAPE, "", &[(SHAPE_LIST, segments)]);
        let bind = build.add(BINDS[usize::from(build.version() == 6)], "", &[(BIND_TEXTURE, texture)]);
        if build.version() == 6 {
            return body(build, shape, bind);
        }
        let [_, items] = build.block(&bind.to_be_bytes());
        let look = build.add(LOOK, "", &[(8, 1), (LOOK_ITEMS, items)]);
        let looks = build.list("igNodeList", &[look]);
        let material = build.add("tfbRuntimeMaterial", "", &[(MATERIAL_LOOKS, looks)]);
        let part = build.add(PART, "", &[(PART_MATERIAL, material), (PART_SHAPE, shape), (PART_ENTITY, 0xffff_0000)]);
        build.list(PARTS, &[part])
    }

    /// Adds an actor of Trap Team's whose model has this body and colour,
    /// with a place 2 up and 3 nearer, tipped back a quarter, to hang others.
    pub fn add_actor(build: &mut Build, actor: &str, body: &str, colour: u16) {
        let parts = square(build, colour);
        let contents = build.add("tfbBodyEntityInfo", "", &[(CONTENTS_PARTS, parts)]);
        let body = build.add(BODY, body, &[(BODY_CONTENTS, contents)]);
        let hanger = build.add("BoneAttachInfo", "", &[(HANGER_PLACE + 4, 2f32.to_bits()), (HANGER_PLACE + 8, 3f32.to_bits()), (HANGER_TIP, 90f32.to_bits())]);
        let hangers = build.list("igNodeList", &[hanger]);
        let model = build.add(MODEL, "a model", &[(MODEL_BODY, body), (MODEL_HANGERS, hangers)]);
        build.add(ACTOR, actor, &[(TRAP_TEAM_MODEL, model)]);
    }

    /// The script of a hat of one colour, for the actor `Hat_<place>`.
    fn hat(version: u32, place: u32, colour: u16) -> Vec<u8> {
        let mut build = Build::new(version);
        build.add(ACTOR, &format!("Hat_{place:03}"), &[]);
        square(&mut build, colour);
        build.finish()
    }

    /// The script of all the hats of Spyro's Adventure, with these colours.
    fn hats(colours: &[(u32, u16)]) -> Vec<u8> {
        let mut build = Build::new(5);
        for &(number, colour) in colours {
            let texture = texture(&mut build, colour);
            let bind = build.add(ONE_PICTURE, "", &[(SETTING, texture)]);
            let shape = piece(&mut build);
            let body = body(&mut build, shape, bind);
            let model = build.add("tfbPhysicsModel", "a hat", &[(MODEL_BODY, body)]);
            build.add(ACTOR, &format!("Hat_({number:02})"), &[(ACTOR_MODEL, model)]);
        }
        build.add(ACTOR, "Something else", &[]);
        build.finish()
    }

    pub const RED: u16 = 0xf800;
    pub const GREEN: u16 = 0x07e0;
    pub const BLUE: u16 = 0x001f;

    /// Which of the three colours is the strongest in the middle of a hat's
    /// picture, and that its corner is clear.
    fn seen(folder: &Path, number: u32) -> Option<u16> {
        colour_of(&folder.join(format!("{FOLDER}/{number}.png")))
    }

    pub fn colour_of(picture: &Path) -> Option<u16> {
        let file = std::fs::File::open(picture).ok()?;
        let mut reader = png::Decoder::new(std::io::BufReader::new(file)).read_info().unwrap();
        let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
        let picture = reader.next_frame(&mut rgba).unwrap();
        assert_eq!((picture.width, picture.height), (256, 256));
        assert_eq!(rgba[..4], [0; 4]);
        let middle = &rgba[(128 * 256 + 128) * 4..][..4];
        assert_eq!(middle[3], 255);
        let most = (0..3).max_by_key(|&channel| middle[channel])?;
        assert!(middle[most] > 80);
        Some([RED, GREEN, BLUE][most])
    }

    fn skips(out: &Output) -> Vec<(&str, &str)> {
        out.skipped().collect()
    }

    #[test]
    fn each_hat_is_drawn_under_its_own_number() {
        for version in [6, 8] {
            let game = temporary(&format!("hat-pictures-{version}"));
            let archive = |script: &[u8]| build_trap_team(&[("level.bld", script)]);
            put(
                &game.join("PS3_GAME/USRDIR/outfit"),
                &[
                    ("hat_000.bld", archive(&hat(version, 0, RED))),
                    ("hat_001.bld", archive(&hat(version, 1, GREEN))),
                    // Another hat's model, damage, and one not wanted.
                    ("hat_002.bld", archive(&hat(version, 1, GREEN))),
                    ("hat_003.bld", archive(&hat(version, 3, RED)[..0x900])),
                    ("hat_004.bld", b"not an archive".to_vec()),
                    ("hat_005.bld", archive(&hat(version, 5, RED))),
                    ("hat_120.bld", archive(&hat(version, 120, BLUE))),
                    ("bauble_001.bld", archive(&hat(version, 1, RED))),
                ],
            );
            let mut hats = Hats::find(&game, "PS3_GAME/USRDIR/").unwrap();
            hats.keep(|place| place != 5);
            assert_eq!(hats.count(), 6);
            let (mut out, done) = (Output::new(&game), AtomicUsize::new(0));
            hats.write(|place| if place < 96 { place + 1 } else { place }, &mut out, &|| _ = done.fetch_add(1, Ordering::Relaxed)).unwrap();
            let pictures: Vec<Option<u16>> = [1, 2, 3, 4, 5, 6, 120].map(|number| seen(&game, number)).to_vec();
            assert_eq!(pictures, [Some(RED), Some(GREEN), None, None, None, None, Some(BLUE)], "version {version}");
            assert_eq!(done.into_inner(), 6);
            assert_eq!(skips(&out).iter().map(|(name, _)| *name).collect::<Vec<_>>(), ["hats/3", "hats/4", "hats/5"]);
            assert_eq!(skips(&out)[0].1, NOT_READ);
            // Not among the pictures the program says it wrote.
            assert_eq!(out.count(), 0);
            std::fs::remove_dir_all(game).unwrap();
        }
    }

    #[test]
    fn spyros_adventure_has_its_hats_in_one_script() {
        let game = temporary("hat-pictures-wii");
        let script = hats(&[(1, BLUE), (45, GREEN)]);
        put(&game.join("DATA/files"), &[(ALL_HATS, build_wii(&[("level.bld", &script)], ("ENGLISH.pak", b"words")))]);
        let hats = Hats::find(&game, "files/").unwrap();
        assert_eq!(hats.count(), 2);
        let mut out = Output::new(&game);
        hats.write(|place| place + 1, &mut out, &|| ()).unwrap();
        assert_eq!([1, 2, 45].map(|number| seen(&game, number)), [Some(BLUE), None, Some(GREEN)]);
        assert_eq!(skips(&out), []);
        std::fs::remove_dir_all(game).unwrap();
    }

    #[test]
    fn a_game_whose_models_are_another_kind_is_told_once() {
        let game = temporary("hat-pictures-none");
        assert!(Hats::find(&game, "").is_none());
        let empty = |place: u32| {
            let mut build = Build::new(8);
            build.add(ACTOR, &format!("Hat_{place:03}"), &[]);
            build_trap_team(&[("level.bld", &build.finish())])
        };
        put(&game.join("content/outfit"), &[("hat_000.bld", empty(0)), ("hat_001.bld", empty(1))]);
        let mut out = Output::new(&game);
        Hats::find(&game, "").unwrap().write(|place| place + 1, &mut out, &|| ()).unwrap();
        assert_eq!(skips(&out), [(FOLDER, NONE_READ)]);
        std::fs::remove_dir_all(game).unwrap();
    }

    #[test]
    fn what_hangs_on_a_trinket_is_moved_and_tipped_back() {
        let mut build = Build::new(8);
        add_actor(&mut build, "a hand", "b.ma", GREEN);
        add_actor(&mut build, "Bauble_001", "a.ma", RED);
        let parts = trap_team_model(&build.finish(), "Bauble_001", true).unwrap();
        let near = |place: [f32; 3], wanted: [f32; 3]| (0..3).all(|axis| (place[axis] - wanted[axis]).abs() < 1e-5);
        // The top of the square is now away from the viewer.
        assert!(near(parts[0].places[0], [0.0, 2.0, 3.0]) && near(parts[0].places[3], [0.0, 2.0, 2.0]), "{:?}", parts[0].places);
        assert!(near(parts[1].places[3], [0.0, 1.0, 0.0]));
    }

    #[test]
    fn only_what_isnt_a_hat_has_colours_that_change_as_it_turns() {
        let mut build = Build::new(8);
        // Its one colour is given whichever way it is turned.
        build.add(SHEEN, "", &[(0x10, 1f32.to_bits()), (0x34, 1f32.to_bits()), (0x44, 1f32.to_bits())]);
        let script = build.finish();
        let objects = Objects::scripts(&script).unwrap();
        let sheen = objects.of_kind(SHEEN).next().unwrap();
        let look = |sheens| Model { sheens, ..Model::new(&objects) }.look(&[sheen]).unwrap();
        assert!(look(false).sheen.is_none());
        assert_eq!(look(true).sheen.unwrap().colours[0], (0.0, [0.0, 1.0, 0.0]));
    }

    #[test]
    fn the_shops_picture_loses_its_haze_and_is_centred() {
        let side = 8;
        let mut rgba = [9, 9, 9, SHOP_HAZE - 1].repeat(side * side);
        // Three wide and two high, by the right and the upper edge.
        let solid = |rgba: &mut Vec<u8>, x: usize, y: usize, colour: [u8; 4]| rgba[(y * side + x) * 4..][..4].copy_from_slice(&colour);
        let mut wanted = vec![0; side * side * 4];
        for (x, y) in [(5, 0), (6, 0), (7, 0), (5, 1), (6, 1), (7, 1)] {
            let colour = [x as u8, y as u8, 0, 255];
            solid(&mut rgba, x, y, colour);
            solid(&mut wanted, x - 2, y + 3, colour);
        }
        assert_eq!(centred(&rgba, side), wanted);
        // One with nothing else is clear.
        assert_eq!(centred(&[9, 9, 9, 1].repeat(4), 2), [0; 16]);
    }

    #[test]
    fn corners_that_are_mostly_black_are_told() {
        assert!(!mostly_black(&[]));
        assert!(!mostly_black(&[[0.0, 0.0, 0.0, 1.0], [1.0; 4], [1.0; 4], [1.0; 4]]));
        assert!(mostly_black(&[[0.0, 0.0, 0.0, 1.0], [1.0; 4], [1.0; 4]]));
        // One that covers nothing has no colour.
        assert!(!mostly_black(&[[0.0; 4], [1.0; 4], [1.0; 4]]));
    }
}
