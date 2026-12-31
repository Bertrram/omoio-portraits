//! One picture in the game's own format (.igz, version 7), read only as far
//! as a portrait needs: the name of the picture it was made from, its pixel
//! format, its size, and its pixels. The file lists its sections from 0x18
//! (offset, size, alignment); the first holds tables that name things, the
//! third is the picture's object, and the last holds the pixels after
//! padding as long as its alignment. Everything is big-endian.
//!
//! Skylanders Trap Team writes version 8: the same section list, but three
//! sections, the object being the second, with the size at 0xC0 in it, and
//! no table of strings. Its pictures are named by the archive instead.
//!
//! Skylanders Giants on the PS3 writes version 6, which keeps a whole screen
//! in one file: its objects in one section, the pixels of all its pictures
//! in another, and its strings in the last. The sections are listed from
//! 0x10, the first holding numbered tables. A pointer gives the section in
//! its top byte, counting from the objects', and the offset in the rest.
//! Table 0 names the kinds of object, 2 lists outside things by a pair of
//! hashes, the name's first, 5 says where each object starts, and 10 lists
//! blocks of memory, a size and a pointer each. A picture, `igImage2`, keeps
//! its name at 0x08, its size at 0x30, its pixel format at 0x3C, as a number
//! in table 2, and its pixels at 0x48, as a number in table 10. Worked out
//! from the game's files.
//!
//! Skylanders Spyro's Adventure on the Wii writes version 5, laid out as
//! version 6 but with a picture's fields elsewhere: its size at 0x0C, its
//! pixel format at 0x18 and its pixels at 0x24, the format and the pixels
//! numbers in tables 2 and 10 as in version 6. A file of one picture is laid
//! out the same way, the picture without a name. Its pictures are CMPR
//! (`gx`), which keeps no alpha to speak of, so a picture that needs one has
//! a second picture for it, of the same size and format, marked 0 at 0x1C
//! where its own picture is not: in a screen named after it with
//! `_ALPHACHANNEL` added, and in a file of one picture right after it. An
//! object's start may lie in another section than the objects', as a pointer
//! gives it. Worked out from the game's files, 8 October 2026: all 553
//! pictures named so are marked 0, and every file of one picture in its
//! versus mode holds just the two.
//!
//! Skylanders SuperChargers writes version 9, whose files are read here as
//! the objects they hold (`Objects`), as its toy data needs that too. The
//! header gives the number of fixup tables at 0x10, and from 0x14 each
//! section's pool name, offset, size and alignment, the fixups first; a
//! picture's sections after them are Default, ImageObject, String and
//! Image. The fixup tables are as in version 7. TMET names the kinds of
//! object and TSTR holds strings, each padded to an even length; EXNM gives
//! each outside name as the number of its string with the top bit set; and
//! RVTB says where each object starts, as numbers packed three bits to a
//! nibble, a nibble's top bit saying another follows, each object four
//! times its number on from the one before. A pointer gives the section in
//! its top five bits, counting from the first after the fixups, and the
//! offset in the rest; a handle to an outside name has its top bit set and
//! the name's number in the rest. A picture, `igImage2`, keeps its width
//! and height at 0x34 and its pixels are the whole last section. Worked out
//! from the game's files, 7 October 2026, with the pool names, the TMET and
//! TSTR tables and an RVTB that sums to the ImageObject section's start in
//! every picture of the game.
//!
//! `Objects::scripts` reads the scripts of the older games the same way, a
//! character's `level.bld` or one of its language files: versions 5 and 6
//! with their numbered tables and pointers as above, and Trap Team's version
//! 8 with version 9's tables, but each object's start a further four on.
//! The fields used are at the same places in all of them (see `upgrades`).
//! SWAP Force's models and materials are version 7 with version 8's starts.
//! Its strings aren't padded, TDEP names the other files one needs, and an
//! outside thing is a pair of hashes in EXID, its own name's and its file's.

const MAGIC: u32 = 0x4947_5a01;
const SPYROS_ADVENTURE_WII: u32 = 5;
const GIANTS: u32 = 6;
const SWAP_FORCE: u32 = 7;
const TRAP_TEAM: u32 = 8;
const SUPERCHARGERS: u32 = 9;
const SECTIONS: usize = 0x18;
const GIANTS_SECTIONS: usize = 0x10;
const FIXUP_COUNT: usize = 0x10;
const KINDS: u32 = 0;
const OUTSIDE_THINGS: u32 = 2;
const OBJECTS: u32 = 5;
const MEMORY: u32 = 10;
const PICTURE: &str = "igImage2";
/// Where version 9's picture keeps its width and height.
const IMAGE_SIZE: usize = 0x34;
/// And in how many sizes it has it.
const IMAGE_LEVELS: usize = 0x3a;
/// Version 9's fixup tables by name, stored back to front as the others.
const TYPES: u32 = u32::from_le_bytes(*b"TMET");
const OUTSIDE_NAMES: u32 = u32::from_le_bytes(*b"EXNM");
const OBJECT_STARTS: u32 = u32::from_le_bytes(*b"RVTB");
const BLOCKS: u32 = u32::from_le_bytes(*b"TMHN");
/// The other files version 7 needs: each one's name and then its path.
const NEEDED: u32 = u32::from_le_bytes(*b"TDEP");
/// A block's size is below the bits that say how it is lined up.
const BLOCK_SIZE: u32 = 0x07ff_ffff;
/// The bits of a field that are the number of a block or an outside thing.
const NUMBER: u32 = 0x00ff_ffff;
const POINTER_SECTION: u32 = 27;
/// The same for versions 5 and 6.
const NUMBERED_POINTER_SECTION: u32 = 24;
const HANDLE: u32 = 0x8000_0000;
const PICTURE_NAME: usize = 0x08;
const PICTURE_SIZE: usize = 0x30;
const PICTURE_FORMAT: usize = 0x3c;
const PICTURE_PIXELS: usize = 0x48;
const WII_PICTURE_SIZE: usize = 0x0c;
const WII_PICTURE_FORMAT: usize = 0x18;
const WII_PICTURE_PIXELS: usize = 0x24;
/// Where version 5 marks a picture that is another's alpha, with a 0.
const WII_PICTURE_ROLE: usize = 0x1c;
const ALPHA_CHANNEL: &str = "_ALPHACHANNEL";
/// The table names are four letters stored back to front: "TSTR" is the
/// table of strings, "EXID" the list of outside things, the pixel format
/// first.
const STRINGS: u32 = u32::from_le_bytes(*b"TSTR");
const OUTSIDE: u32 = u32::from_le_bytes(*b"EXID");
/// Which section is the picture's object, and where its width and height sit
/// in it, one after the other as 16-bit numbers, for each version.
const SWAP_FORCE_OBJECT: (usize, usize) = (2, 0x40);
const TRAP_TEAM_OBJECT: (usize, usize) = (1, 0xc0);
/// And in how many sizes version 7 has it, from the object's section too.
const SWAP_FORCE_LEVELS: usize = 0x46;

pub struct Picture {
    /// The file it was made from, such as `Spyro2012_WiiPortrait`, or
    /// `airdragon` in Giants. Empty for Trap Team, which doesn't keep it.
    pub source: String,
    pub format: u32,
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
    /// The pixels of the picture kept for its alpha, in the same format, as
    /// Spyro's Adventure on the Wii keeps one; `None` everywhere else.
    pub alpha: Option<Vec<u8>>,
    /// Whether smaller copies of it follow its pixels, as a model's picture
    /// on the Wii U has.
    pub smaller: bool,
}

struct Section {
    offset: usize,
    size: usize,
    align: usize,
}

fn be16(bytes: &[u8], at: usize) -> Option<usize> {
    bytes.get(at..at + 2).map(|b| usize::from(u16::from_be_bytes([b[0], b[1]])))
}

fn be32(bytes: &[u8], at: usize) -> Option<u32> {
    bytes.get(at..at + 4).map(|b| u32::from_be_bytes(b.try_into().unwrap()))
}

/// A picture's pixels, none when the file ends before they do: the picture is
/// still told by its name, and whoever shows it finds it too short.
fn kept_pixels(bytes: &[u8], place: std::ops::Range<usize>) -> Vec<u8> {
    bytes.get(place).unwrap_or_default().to_vec()
}

/// The file's version, known here or not. `None` when it isn't in the
/// game's own format.
pub fn version(bytes: &[u8]) -> Option<u32> {
    if be32(bytes, 0)? != MAGIC {
        return None;
    }
    be32(bytes, 4)
}

/// Whether files of this version are read here, as single pictures or as
/// screens, Giants' and Spyro's Adventure's on the Wii.
pub fn known(version: u32) -> bool {
    matches!(version, SPYROS_ADVENTURE_WII | GIANTS | SWAP_FORCE | TRAP_TEAM | SUPERCHARGERS)
}

pub fn read(bytes: &[u8]) -> Option<Picture> {
    let (object_section, size_in_object) = match version(bytes)? {
        SWAP_FORCE => SWAP_FORCE_OBJECT,
        TRAP_TEAM => TRAP_TEAM_OBJECT,
        SUPERCHARGERS => return Objects::read(bytes)?.picture(),
        _ => return None,
    };
    let mut sections = Vec::new();
    let mut at = SECTIONS;
    while be32(bytes, at)? != 0 {
        sections.push(Section {
            offset: be32(bytes, at)? as usize,
            size: be32(bytes, at + 4)? as usize,
            align: be32(bytes, at + 8)? as usize,
        });
        at += 16;
    }
    // The pixels come after the object, in a section of their own.
    if sections.len() < object_section + 2 {
        return None;
    }
    let (tables, object, pixels) = (&sections[0], &sections[object_section], &sections[sections.len() - 1]);

    let mut source = None;
    let mut format = None;
    let mut at = tables.offset;
    while at < tables.offset + tables.size {
        let (kind, length, start) = (be32(bytes, at)?, be32(bytes, at + 8)? as usize, be32(bytes, at + 12)? as usize);
        if kind == STRINGS {
            let text = bytes.get(at + start..)?;
            let end = text.iter().position(|&b| b == 0)?;
            source = Some(String::from_utf8_lossy(&text[..end]).into_owned());
        } else if kind == OUTSIDE {
            format = be32(bytes, at + start);
        }
        if length == 0 {
            break;
        }
        at += length;
    }
    // The strings table gives the whole path the picture was made from.
    let path = source.unwrap_or_default();

    Some(Picture {
        source: stem(&path).to_string(),
        format: format?,
        width: be16(bytes, object.offset + size_in_object)?,
        height: be16(bytes, object.offset + size_in_object + 2)?,
        pixels: kept_pixels(bytes, pixels.offset + pixels.align..pixels.offset + pixels.size),
        alpha: None,
        smaller: size_in_object == SWAP_FORCE_OBJECT.1 && be16(bytes, object.offset + SWAP_FORCE_LEVELS)? > 1,
    })
}

/// A file of version 9, or a script of an older one, as the objects it
/// holds.
pub struct Objects<'a> {
    bytes: &'a [u8],
    /// The bit a pointer's section starts at; the offset is in those below.
    section_bit: u32,
    /// Each section after the fixups: where it starts and how long it is.
    sections: Vec<(usize, usize)>,
    kinds: Vec<String>,
    strings: Vec<String>,
    /// For each outside name, the numbers of its string and of its
    /// namespace's.
    outside: Vec<(usize, usize)>,
    /// Which of those a handle can give, in order: a language file has
    /// others among them, the fields its texts are for.
    handles: Vec<usize>,
    /// The names of the other files it needs, in version 7.
    needed: Vec<String>,
    /// The first outside thing, a picture's pixel format.
    format: Option<u32>,
    /// The outside things and the blocks of memory a scene's pictures give
    /// by their numbers: pairs of a hash and its namespace's, and of a
    /// block's size and the pointer to it.
    things: &'a [u8],
    memory: &'a [u8],
    /// Where each object starts in the file.
    starts: Vec<usize>,
}

impl<'a> Objects<'a> {
    pub fn read(bytes: &'a [u8]) -> Option<Self> {
        if version(bytes)? != SUPERCHARGERS {
            return None;
        }
        Self::read_as_version_9(bytes)
    }

    /// A file read as version 9 lays one out, whatever version it says it
    /// is. Only `survey` does this, to see whether a version not read here
    /// still fits that layout, and says so wherever it does.
    pub fn read_as_version_9(bytes: &'a [u8]) -> Option<Self> {
        version(bytes)?;
        Self::named_tables(bytes, 0)
    }

    /// One of the scripts of Spyro's Adventure on the Wii, Giants or Trap
    /// Team, or a model or a material of SWAP Force.
    pub fn scripts(bytes: &'a [u8]) -> Option<Self> {
        match version(bytes)? {
            SPYROS_ADVENTURE_WII | GIANTS => Self::numbered_tables(bytes),
            SWAP_FORCE | TRAP_TEAM => Self::named_tables(bytes, 4),
            _ => None,
        }
    }

    /// A file of version 5 or 6 (see `screen` for its tables).
    fn numbered_tables(bytes: &'a [u8]) -> Option<Self> {
        let mut sections = Vec::new();
        let mut at = GIANTS_SECTIONS;
        while be32(bytes, at)? != 0 {
            sections.push((be32(bytes, at)? as usize, be32(bytes, at + 4)? as usize));
            at += 16;
        }
        let (&(tables, _), data) = sections.split_first()?;
        let mut objects = Objects {
            bytes,
            section_bit: NUMBERED_POINTER_SECTION,
            sections: data.to_vec(),
            kinds: Vec::new(),
            strings: Vec::new(),
            outside: Vec::new(),
            handles: Vec::new(),
            needed: Vec::new(),
            format: None,
            things: &[],
            memory: &[],
            starts: Vec::new(),
        };
        let mut at = tables + be32(bytes, tables + 0x14)? as usize;
        let mut starts = Vec::new();
        for _ in 0..be32(bytes, tables + 0x10)? {
            let (count, length, start) = (be32(bytes, at + 12)? as usize, be32(bytes, at + 16)? as usize, be32(bytes, at + 20)? as usize);
            let body = bytes.get(at + start..at + length)?;
            match be32(bytes, at)? {
                KINDS => {
                    let names = body.split(|&b| b == 0).take(count);
                    objects.kinds = names.map(|name| String::from_utf8_lossy(name).into_owned()).collect();
                }
                OBJECTS => starts = object_starts(body, count)?,
                OUTSIDE_THINGS => objects.things = body,
                MEMORY => objects.memory = body,
                _ => {}
            }
            at = next_table(at, length)?;
        }
        for start in starts {
            let start = objects.at(u32::try_from(start).ok()?)?;
            objects.starts.push(start);
        }
        Some(objects)
    }

    /// A file of version 7, 8 or 9, whose tables have names. Each object starts
    /// its number of fours, and `more` bytes, on from the one before.
    fn named_tables(bytes: &'a [u8], more: u32) -> Option<Self> {
        let mut sections = Vec::new();
        let mut at = SECTIONS;
        while be32(bytes, at)? != 0 {
            sections.push((be32(bytes, at)? as usize, be32(bytes, at + 4)? as usize));
            at += 16;
        }
        let (&(fixups, _), data) = sections.split_first()?;
        let mut objects = Objects {
            bytes,
            section_bit: POINTER_SECTION,
            sections: data.to_vec(),
            kinds: Vec::new(),
            strings: Vec::new(),
            outside: Vec::new(),
            handles: Vec::new(),
            needed: Vec::new(),
            format: None,
            things: &[],
            memory: &[],
            starts: Vec::new(),
        };
        // Version 7 doesn't pad its strings.
        let step = if version(bytes)? == SWAP_FORCE { 1 } else { 2 };
        let mut at = fixups;
        let mut starts = Vec::new();
        for _ in 0..be32(bytes, FIXUP_COUNT)? {
            let (tag, count) = (be32(bytes, at)?, be32(bytes, at + 4)? as usize);
            let (length, start) = (be32(bytes, at + 8)? as usize, be32(bytes, at + 12)? as usize);
            let body = bytes.get(at + start..at + length)?;
            match tag {
                TYPES => objects.kinds = padded_strings(body, count, step)?,
                STRINGS => objects.strings = padded_strings(body, count, step)?,
                NEEDED if step == 1 => objects.needed = padded_strings(body, count * 2, step)?.into_iter().step_by(2).collect(),
                OUTSIDE_NAMES => {
                    objects.outside = (0..count)
                        .map(|index| Some(((be32(body, index * 8)? & !HANDLE) as usize, be32(body, index * 8 + 4)? as usize)))
                        .collect::<Option<_>>()?;
                    objects.handles = (0..count).filter(|index| be32(body, index * 8).is_some_and(|name| name & HANDLE != 0)).collect();
                }
                OUTSIDE => (objects.format, objects.things) = (be32(body, 0), body),
                BLOCKS => objects.memory = body,
                OBJECT_STARTS => starts = packed_numbers(body, count)?,
                _ => {}
            }
            at = next_table(at, length)?;
        }
        let mut pointer = 0u32;
        for fours in starts {
            pointer = pointer.checked_add(u32::try_from(fours).ok()?.checked_mul(4)?)?.checked_add(more)?;
            let start = objects.at(pointer)?;
            objects.starts.push(start);
        }
        Some(objects)
    }

    /// The file's picture, when it holds one, named by the archive as Trap
    /// Team's are.
    pub fn picture(&self) -> Option<Picture> {
        let image = self.of_kind(PICTURE).next()?;
        let &(pixels, size) = self.sections.last()?;
        Some(Picture {
            source: String::new(),
            format: self.format?,
            width: usize::from(self.half(image, IMAGE_SIZE)?),
            height: usize::from(self.half(image, IMAGE_SIZE + 2)?),
            pixels: kept_pixels(self.bytes, pixels..pixels + size),
            alpha: None,
            smaller: self.half(image, IMAGE_LEVELS)? > 1,
        })
    }

    /// One of the pictures a scene of Spyro's Adventure, Giants or Trap Team
    /// holds, an `igImage2`, which has its fields where the first two's
    /// screens have them.
    pub fn image(&self, image: usize) -> Option<Picture> {
        let (size_at, format_at, pixels_at) = picture_fields(version(self.bytes)?);
        let place = self.numbered(image, pixels_at)?;
        Some(Picture {
            source: self.name(image).unwrap_or_default().to_string(),
            format: be32(self.things, (self.word(image, format_at)? & NUMBER) as usize * 8)?,
            width: usize::from(self.half(image, size_at)?),
            height: usize::from(self.half(image, size_at + 2)?),
            pixels: kept_pixels(self.bytes, place),
            alpha: None,
            smaller: false,
        })
    }

    /// The block of memory a field gives the number of.
    pub fn numbered_block(&self, object: usize, field: usize) -> Option<&'a [u8]> {
        self.bytes.get(self.numbered(object, field)?)
    }

    fn numbered(&self, object: usize, field: usize) -> Option<std::ops::Range<usize>> {
        let block = (self.word(object, field)? & NUMBER) as usize * 8;
        let start = self.at(be32(self.memory, block + 4)?)?;
        Some(start..start + (be32(self.memory, block)? & BLOCK_SIZE) as usize)
    }

    /// The kinds of object the file holds, each once, in the order its
    /// objects come.
    pub fn kinds_held(&self) -> Vec<&str> {
        let mut held = Vec::new();
        for kind in self.starts.iter().filter_map(|&object| self.kind(object)) {
            if !held.contains(&kind) {
                held.push(kind);
            }
        }
        held
    }

    /// Where a pointer leads in the file.
    fn at(&self, pointer: u32) -> Option<usize> {
        let &(start, size) = self.sections.get((pointer >> self.section_bit) as usize)?;
        let offset = (pointer & ((1 << self.section_bit) - 1)) as usize;
        (offset < size).then_some(start + offset)
    }

    /// The objects of one kind, in the order the file lists them.
    pub fn of_kind<'b>(&'b self, kind: &'b str) -> impl Iterator<Item = usize> + 'b {
        self.starts.iter().copied().filter(move |&object| self.kind(object) == Some(kind))
    }

    /// The objects whose kind's name ends so, such as every `...ToyData`.
    pub fn of_kinds_ending<'b>(&'b self, ending: &'b str) -> impl Iterator<Item = usize> + 'b {
        self.starts.iter().copied().filter(move |&object| self.kind(object).is_some_and(|kind| kind.ends_with(ending)))
    }

    /// The name of an object's kind, such as `igImage2`.
    pub fn kind(&self, object: usize) -> Option<&str> {
        self.kinds.get(be32(self.bytes, object)? as usize).map(String::as_str)
    }

    pub fn word(&self, object: usize, field: usize) -> Option<u32> {
        be32(self.bytes, object + field)
    }

    pub fn half(&self, object: usize, field: usize) -> Option<u16> {
        be16(self.bytes, object + field).map(|half| half as u16)
    }

    pub fn float(&self, object: usize, field: usize) -> Option<f32> {
        self.word(object, field).map(f32::from_bits)
    }

    /// The bytes a field gives the size of, and the next one a pointer to.
    pub fn block(&self, object: usize, field: usize) -> Option<&'a [u8]> {
        let size = (self.word(object, field)? & BLOCK_SIZE) as usize;
        let start = self.object(object, field + 4)?;
        self.bytes.get(start..start + size)
    }

    /// The object a field points to; `None` for a field of 0, which points
    /// nowhere.
    pub fn object(&self, object: usize, field: usize) -> Option<usize> {
        match self.word(object, field)? {
            0 => None,
            pointer => self.at(pointer),
        }
    }

    /// The text a field points to, such as a toy's code name.
    pub fn text(&self, object: usize, field: usize) -> Option<&str> {
        text(self.bytes, self.object(object, field)?)
    }

    /// The objects a list holds: their count at 0x08 and a pointer to them
    /// at 0x14, as `igObjectList` keeps them. An empty list points nowhere.
    pub fn list(&self, list: usize) -> Option<Vec<usize>> {
        let count = self.word(list, 0x08)? as usize;
        if count == 0 {
            return Some(Vec::new());
        }
        let items = self.object(list, 0x14)?;
        (0..count).map(|index| self.at(be32(self.bytes, items + index * 4)?)).collect()
    }

    /// The objects of a list that keeps the pointer to them at `field`, and
    /// so leaves room for more. Those that point nowhere are left out.
    pub fn items(&self, list: usize, field: usize) -> Option<Vec<usize>> {
        let count = self.word(list, 0x08)? as usize;
        let items = self.object(list, field)?;
        let pointers = self.bytes.get(items..items + count * 4)?;
        Some(pointers.chunks_exact(4).filter_map(|item| be32(item, 0).filter(|&item| item != 0).and_then(|item| self.at(item))).collect())
    }

    /// The objects a field's list holds, for one that keeps its count at
    /// `field` and the pointer to them at `field + 8`, as a model's does.
    pub fn members(&self, object: usize, field: usize) -> Option<Vec<usize>> {
        self.pointed(object, field)?.into_iter().collect()
    }

    /// The same for a list with gaps in it.
    pub fn pointed(&self, object: usize, field: usize) -> Option<Vec<Option<usize>>> {
        Some(self.numbers(object, field)?.into_iter().map(|pointer| if pointer == 0 { None } else { self.at(pointer) }).collect())
    }

    /// The numbers such a list holds.
    pub fn numbers(&self, object: usize, field: usize) -> Option<Vec<u32>> {
        let count = self.word(object, field)? as usize;
        if count == 0 {
            return Some(Vec::new());
        }
        let start = self.object(object, field + 8)?;
        let numbers = self.bytes.get(start..start.checked_add(count.checked_mul(4)?)?)?;
        Some(numbers.chunks_exact(4).filter_map(|number| be32(number, 0)).collect())
    }

    /// The objects others can ask the file for by name, and their names: its
    /// first list and the list of names beside it, each name a pointer and
    /// a hash.
    pub fn named(&self) -> Option<Vec<(&str, usize)>> {
        let names = self.of_kind("igNameList").next()?;
        let first = self.object(names, 0x14)?;
        let objects = self.list(*self.starts.first()?)?;
        objects.into_iter().enumerate().map(|(index, object)| Some((self.text(first + index * 8, 0)?, object))).collect()
    }

    /// The outside thing of this number: the name of the file it is in, one
    /// of those this one needs, and the hash of its own name there.
    pub fn outside_thing(&self, number: u32) -> Option<(&str, u32)> {
        let at = number as usize * 8;
        let file = be32(self.things, at + 4)?;
        Some((self.needed.iter().find(|name| fnv1a(&name.to_ascii_lowercase()) == file)?, be32(self.things, at)?))
    }

    /// The object others ask the file for by the name with this hash (see
    /// `named`).
    pub fn hashed(&self, hash: u32) -> Option<usize> {
        let names = self.object(self.of_kind("igNameList").next()?, 0x14)?;
        let objects = self.list(*self.starts.first()?)?;
        objects.into_iter().enumerate().find(|(index, _)| self.word(names, index * 8 + 4) == Some(hash)).map(|(_, object)| object)
    }

    /// The object's own name, which its scripts know it by.
    pub fn name(&self, object: usize) -> Option<&str> {
        self.text(object, PICTURE_NAME)
    }

    /// The file's last section, where a language file keeps its texts.
    pub fn last_section(&self) -> Option<&'a [u8]> {
        let &(start, size) = self.sections.last()?;
        self.bytes.get(start..start.checked_add(size)?.min(self.bytes.len()))
    }

    /// The outside name a field's handle gives, such as a material's.
    pub fn outside_name(&self, object: usize, field: usize) -> Option<&str> {
        self.outside(object, field).map(|(name, _)| name)
    }

    /// The same with its namespace. A handle to an object in another file
    /// gives the file and then the object's name there.
    pub fn outside(&self, object: usize, field: usize) -> Option<(&str, &str)> {
        let handle = self.word(object, field)?;
        if handle & HANDLE == 0 {
            return None;
        }
        let &(name, space) = self.outside.get(*self.handles.get((handle & !HANDLE) as usize)?)?;
        Some((self.strings.get(name)?, self.strings.get(space)?))
    }

    /// Every outside name the file gives, with the namespace it is in.
    pub fn outside_names(&self) -> impl Iterator<Item = (&str, &str)> + '_ {
        self.outside
            .iter()
            .filter_map(|&(name, space)| Some((self.strings.get(name)?.as_str(), self.strings.get(space)?.as_str())))
    }

    /// The outside names in one namespace, such as a material's pictures,
    /// in `image`.
    pub fn outside_in<'b>(&'b self, namespace: &'b str) -> impl Iterator<Item = &'b str> + 'b {
        self.outside_names().filter(move |&(_, space)| space == namespace).map(|(name, _)| name)
    }
}

/// `count` strings, each ended by a zero and padded to a multiple of `step`.
fn padded_strings(body: &[u8], count: usize, step: usize) -> Option<Vec<String>> {
    let mut at = 0;
    (0..count)
        .map(|_| {
            let text = text(body, at)?.to_string();
            at = (at + text.len() + 1).next_multiple_of(step);
            Some(text)
        })
        .collect()
}

/// The hash the games know a name by: FNV-1a, over the name in small
/// letters.
pub fn fnv1a(text: &str) -> u32 {
    text.bytes().fold(0x811c_9dc5, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193))
}

/// A path's file name without its folders and extension.
fn stem(path: &str) -> &str {
    let name = path.rsplit(['\\', '/']).next().unwrap_or_default();
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// The text a pointer leads to, up to its end.
fn text(bytes: &[u8], at: usize) -> Option<&str> {
    let text = bytes.get(at..)?;
    std::str::from_utf8(&text[..text.iter().position(|&b| b == 0)?]).ok()
}

/// Where each object starts in its section, from Giants' table 5. Each start
/// is the one before plus four, plus four times a packed number. Counting
/// from 0, the first object starts at 4 or later, as a pointer of 0 means
/// none.
fn object_starts(packed: &[u8], count: usize) -> Option<Vec<usize>> {
    let mut at = 0;
    Some(packed_numbers(packed, count)?.into_iter().map(|fours| {
        at += fours * 4 + 4;
        at
    }).collect())
}

/// `count` numbers written three bits to a nibble, low nibble first, with a
/// nibble's top bit saying another follows.
fn packed_numbers(packed: &[u8], count: usize) -> Option<Vec<usize>> {
    let mut nibbles = packed.iter().flat_map(|&byte| [byte & 15, byte >> 4]);
    (0..count)
        .map(|_| {
            let (mut number, mut shift) = (0usize, 0);
            loop {
                let nibble = nibbles.next()?;
                number |= usize::from(nibble & 7).checked_shl(shift)?;
                shift += 3;
                if nibble & 8 == 0 {
                    return Some(number);
                }
            }
        })
        .collect()
}

/// Where the table after this one starts. One without a length is damage, and
/// a damaged count of tables would read it billions of times.
fn next_table(at: usize, length: usize) -> Option<usize> {
    (length > 0).then_some(at + length)
}

/// Where a picture keeps its size, its pixel format and its pixels.
fn picture_fields(version: u32) -> (usize, usize, usize) {
    match version {
        SPYROS_ADVENTURE_WII => (WII_PICTURE_SIZE, WII_PICTURE_FORMAT, WII_PICTURE_PIXELS),
        _ => (PICTURE_SIZE, PICTURE_FORMAT, PICTURE_PIXELS),
    }
}

/// Every picture in one of Giants' screens, which the game keeps whole in
/// one file, or in one of Spyro's Adventure's on the Wii or a file of one of
/// its pictures, each with its alpha. `None` when the file isn't one;
/// pictures that don't read are left out.
pub fn screen(bytes: &[u8]) -> Option<Vec<Picture>> {
    let version = version(bytes)?;
    let (size_at, format_at, pixels_at) = match version {
        GIANTS | SPYROS_ADVENTURE_WII => picture_fields(version),
        _ => return None,
    };
    let mut sections = Vec::new();
    let mut at = GIANTS_SECTIONS;
    while be32(bytes, at)? != 0 {
        sections.push(be32(bytes, at)? as usize);
        at += 16;
    }
    let (&tables, pools) = sections.split_first()?;
    let pointer = |value: u32| Some(pools.get(value as usize >> 24)? + (value as usize & 0xff_ffff));
    // Each table: its number, two words, how many entries it has, its
    // length, and where in it they start.
    let table = |number: u32| {
        let mut at = tables + be32(bytes, tables + 0x14)? as usize;
        for _ in 0..be32(bytes, tables + 0x10)? {
            if be32(bytes, at)? == number {
                return Some((at + be32(bytes, at + 20)? as usize, be32(bytes, at + 12)? as usize));
            }
            at = next_table(at, be32(bytes, at + 16)? as usize)?;
        }
        None
    };

    let (names, kinds) = table(KINDS)?;
    let mut at = names;
    let mut picture_kind = None;
    for kind in 0..kinds as u32 {
        let name = bytes.get(at..)?.split(|&b| b == 0).next()?;
        if name == PICTURE.as_bytes() {
            picture_kind = Some(kind);
            break;
        }
        at += name.len() + 1;
    }
    let Some(picture_kind) = picture_kind else {
        return Some(Vec::new());
    };
    let (packed, count) = table(OBJECTS)?;
    let starts = object_starts(bytes.get(packed..)?, count)?;
    let (outside, _) = table(OUTSIDE_THINGS)?;
    let (memory, _) = table(MEMORY)?;
    let picture = |object: usize| {
        let name = match be32(bytes, object + PICTURE_NAME)? {
            // A file of one of the Wii's pictures leaves it without a name.
            0 if version == SPYROS_ADVENTURE_WII => "",
            name => text(bytes, pointer(name)?)?,
        };
        let format = be32(bytes, outside + (be32(bytes, object + format_at)? as usize & 0xff_ffff) * 8)?;
        let block = memory + be32(bytes, object + pixels_at)? as usize * 8;
        let start = pointer(be32(bytes, block + 4)?)?;
        let length = be32(bytes, block)? as usize & 0xff_ffff;
        let picture = Picture {
            source: stem(name).to_string(),
            format,
            width: be16(bytes, object + size_at)?,
            height: be16(bytes, object + size_at + 2)?,
            pixels: kept_pixels(bytes, start..start + length),
            alpha: None,
            smaller: false,
        };
        // Only the Wii's pictures are marked; Giants' just have a word there.
        Some((name, be32(bytes, object + WII_PICTURE_ROLE)?, picture))
    };
    let pictures: Vec<_> = starts
        .into_iter()
        .filter_map(|start| pointer(u32::try_from(start).ok()?))
        .filter(|&object| be32(bytes, object) == Some(picture_kind))
        .filter_map(picture)
        .collect();
    if version == GIANTS {
        return Some(pictures.into_iter().map(|(_, _, picture)| picture).collect());
    }
    Some(with_alphas(pictures))
}

/// Spyro's Adventure's pictures on the Wii, from each one's whole name, its
/// mark at 0x1C and the picture, each given the picture kept for its alpha,
/// which then leaves the list. A picture marked as an alpha whose own
/// picture isn't there stays in the list as it is.
fn with_alphas(pictures: Vec<(&str, u32, Picture)>) -> Vec<Picture> {
    const ALPHA: u32 = 0;
    let mut alpha_of = vec![None; pictures.len()];
    let mut taken = vec![false; pictures.len()];
    for (index, (name, mark, alpha)) in pictures.iter().enumerate() {
        if *mark != ALPHA {
            continue;
        }
        let own = match name.strip_suffix(ALPHA_CHANNEL) {
            Some(own) => pictures.iter().position(|(other, mark, _)| *other == own && *mark != ALPHA),
            None if name.is_empty() => index.checked_sub(1).filter(|&before| pictures[before].0.is_empty() && pictures[before].1 != ALPHA),
            None => None,
        };
        let alike = |own: usize| {
            let own = &pictures[own].2;
            (own.format, own.width, own.height) == (alpha.format, alpha.width, alpha.height)
        };
        if let Some(own) = own.filter(|&own| alpha_of[own].is_none() && alike(own)) {
            alpha_of[own] = Some(index);
            taken[index] = true;
        }
    }
    let mut pictures: Vec<Option<Picture>> = pictures.into_iter().map(|(_, _, picture)| Some(picture)).collect();
    let mut out = Vec::new();
    for index in 0..pictures.len() {
        if taken[index] {
            continue;
        }
        let Some(mut picture) = pictures[index].take() else {
            continue;
        };
        picture.alpha = alpha_of[index].and_then(|alpha| pictures[alpha].take()).map(|alpha| alpha.pixels);
        out.push(picture);
    }
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A file of version 9 laid out as SuperChargers' are: the fixups at
    /// 0x800, `objects` one after another in the section after them, so a
    /// pointer to one is its offset there, `text` in the next, and `pixels`,
    /// when given, in a last section of their own. `outside` gives each
    /// outside name's string and namespace by number.
    pub(crate) fn build_objects(
        kinds: &[&str],
        strings: &[&str],
        outside: &[(u32, u32)],
        format: Option<u32>,
        objects: &[Vec<u8>],
        text: &[u8],
        pixels: Option<&[u8]>,
    ) -> Vec<u8> {
        let outside: Vec<(u32, u32)> = outside.iter().map(|&(name, space)| (name | HANDLE, space)).collect();
        build_with_memory(kinds, strings, &outside, format, &[], objects, text, pixels)
    }

    /// The same with the blocks of memory the objects give by number, a size
    /// and a pointer each, and with outside names that only are ones a
    /// handle can give when they say so themselves.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn build_with_memory(
        kinds: &[&str],
        strings: &[&str],
        outside: &[(u32, u32)],
        format: Option<u32>,
        memory: &[(u32, u32)],
        objects: &[Vec<u8>],
        text: &[u8],
        pixels: Option<&[u8]>,
    ) -> Vec<u8> {
        let padded = |texts: &[&str]| -> Vec<u8> {
            let mut body = Vec::new();
            for text in texts {
                body.extend_from_slice(text.as_bytes());
                body.push(0);
                body.resize(body.len().next_multiple_of(2), 0);
            }
            body
        };
        let mut starts = Vec::new();
        let mut at = 0;
        for object in objects {
            starts.push(at / 4);
            at = (at + object.len()).next_multiple_of(4);
        }
        let steps: Vec<usize> = starts.iter().scan(0, |previous, &start| Some(start - std::mem::replace(previous, start))).collect();
        let mut nibbles = Vec::new();
        for mut number in steps {
            loop {
                let more = number > 7;
                nibbles.push((number & 7) as u8 | if more { 8 } else { 0 });
                number >>= 3;
                if !more {
                    break;
                }
            }
        }
        let packed: Vec<u8> = nibbles.chunks(2).map(|pair| pair[0] | pair.get(1).copied().unwrap_or(0) << 4).collect();
        let mut tables = vec![
            (TYPES, kinds.len(), padded(kinds)),
            (STRINGS, strings.len(), padded(strings)),
            (OUTSIDE_NAMES, outside.len(), outside.iter().flat_map(|&(name, space)| [name.to_be_bytes(), space.to_be_bytes()]).flatten().collect()),
            (OBJECT_STARTS, objects.len(), packed),
        ];
        if let Some(format) = format {
            tables.push((OUTSIDE, 1, [format.to_be_bytes(), [0; 4]].concat()));
        }
        if !memory.is_empty() {
            tables.push((BLOCKS, memory.len(), memory.iter().flat_map(|&(size, pointer)| [size.to_be_bytes(), pointer.to_be_bytes()]).flatten().collect()));
        }
        let mut out = vec![0; 0x800];
        out[0..4].copy_from_slice(&MAGIC.to_be_bytes());
        out[4..8].copy_from_slice(&SUPERCHARGERS.to_be_bytes());
        out[FIXUP_COUNT..FIXUP_COUNT + 4].copy_from_slice(&(tables.len() as u32).to_be_bytes());
        for (tag, count, mut body) in tables {
            body.resize(body.len().next_multiple_of(4), 0);
            out.extend_from_slice(&tag.to_be_bytes());
            out.extend_from_slice(&(count as u32).to_be_bytes());
            out.extend_from_slice(&(16 + body.len() as u32).to_be_bytes());
            out.extend_from_slice(&16u32.to_be_bytes());
            out.extend_from_slice(&body);
        }
        let mut sections = vec![(0x800, out.len() - 0x800)];
        let default = out.len();
        for object in objects {
            out.extend_from_slice(object);
            out.resize(out.len().next_multiple_of(4), 0);
        }
        sections.push((default, (out.len() - default).max(4)));
        out.resize(default + sections[1].1, 0);
        if !text.is_empty() {
            sections.push((out.len(), text.len()));
            out.extend_from_slice(text);
        }
        if let Some(pixels) = pixels {
            sections.push((out.len(), pixels.len()));
            out.extend_from_slice(pixels);
        }
        for (index, (offset, size)) in sections.into_iter().enumerate() {
            let at = SECTIONS + index * 16;
            out[at..at + 4].copy_from_slice(&(offset as u32).to_be_bytes());
            out[at + 4..at + 8].copy_from_slice(&(size as u32).to_be_bytes());
        }
        out
    }

    /// An object of the kind numbered `kind`, 0x40 long, with `fields`
    /// written at their offsets.
    pub(crate) fn object(kind: u32, fields: &[(usize, u32)]) -> Vec<u8> {
        let mut object = vec![0; 0x40];
        object[..4].copy_from_slice(&kind.to_be_bytes());
        for &(at, value) in fields {
            object[at..at + 4].copy_from_slice(&value.to_be_bytes());
        }
        object
    }

    /// A picture of SuperChargers, `side` pixels square, with `pixels`.
    pub(crate) fn build_picture(side: u16, pixels: &[u8]) -> Vec<u8> {
        let size = u32::from(side) << 16 | u32::from(side);
        let image = object(1, &[(IMAGE_SIZE, size)]);
        build_objects(&["igObjectList", PICTURE], &[], &[], Some(0x98cb_2a65), &[object(0, &[]), image], &[], Some(pixels))
    }

    #[test]
    fn a_superchargers_picture_gives_its_format_size_and_pixels() {
        let pixels: Vec<u8> = (0..=255).cycle().take(1024).collect();
        let picture = read(&build_picture(88, &pixels)).unwrap();
        assert_eq!((picture.format, picture.width, picture.height), (0x98cb_2a65, 88, 88));
        assert_eq!(picture.pixels, pixels);
        assert_eq!(picture.source, "");
    }

    #[test]
    fn a_superchargers_file_gives_its_objects() {
        // A list at 0 of two objects, at 0x40 and at 0x80, the second
        // naming an outside thing; the third object stands far on, its
        // start written in several nibbles.
        let list = object(0, &[(0x08, 2), (0x14, 0x18), (0x18, 0x40), (0x1c, 0x80)]);
        let first = object(1, &[(0x08, 3413)]);
        let second = object(2, &[(0x08, 7), (0x20, HANDLE | 1)]);
        let mut far = vec![0; 0x400];
        far[..0x40].copy_from_slice(&object(1, &[(0x08, 3220)]));
        let file = build_objects(
            &["igObjectList", "CFullCharacterToyData", "CVariantIdentifier"],
            &["Collection_DriverJetVac_Normal", "Collection_DriverJetVac_Legendary", "image"],
            &[(0, 0), (1, 2)],
            None,
            &[list, first, second, vec![0; 0x380], far],
            &[],
            None,
        );
        let objects = Objects::read(&file).unwrap();
        let toys: Vec<usize> = objects.of_kind("CFullCharacterToyData").collect();
        assert_eq!(toys.iter().map(|&toy| objects.word(toy, 0x08)).collect::<Vec<_>>(), [Some(3413), Some(3220)]);
        assert_eq!(objects.of_kinds_ending("ToyData").count(), 2);
        let list = objects.of_kind("igObjectList").next().unwrap();
        let items = objects.list(list).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(objects.kind(items[1]), Some("CVariantIdentifier"));
        assert_eq!(objects.outside_name(items[1], 0x20), Some("Collection_DriverJetVac_Legendary"));
        assert_eq!(objects.outside_name(items[1], 0x08), None);
        assert_eq!(objects.outside_in("image").collect::<Vec<_>>(), ["Collection_DriverJetVac_Legendary"]);
        assert_eq!(
            objects.outside_names().collect::<Vec<_>>(),
            [("Collection_DriverJetVac_Normal", "Collection_DriverJetVac_Normal"), ("Collection_DriverJetVac_Legendary", "image")]
        );
        assert_eq!(objects.object(items[0], 0x1c), None);
        // The filler between the second object and the far one is read as an
        // object of kind 0 too, so it adds no kind of its own.
        assert_eq!(objects.kinds_held(), ["igObjectList", "CFullCharacterToyData", "CVariantIdentifier"]);
        assert!(objects.picture().is_none());
    }

    #[test]
    fn a_handle_counts_only_the_names_a_handle_can_give() {
        let text = object(1, &[(0x08, HANDLE | 1), (0x0c, HANDLE | 2)]);
        let outside = [(HANDLE, 1), (2, 3), (HANDLE | 4, 5)];
        let file = build_with_memory(&["igObjectList", "igText"], &["a", "one", "a field", "two", "b", "three"], &outside, None, &[], &[object(0, &[]), text], &[], None);
        let objects = Objects::read(&file).unwrap();
        let text = objects.of_kind("igText").next().unwrap();
        assert_eq!(objects.outside(text, 0x08), Some(("b", "three")));
        assert_eq!(objects.outside(text, 0x0c), None);
    }

    #[test]
    fn a_newer_version_is_read_as_version_9_only_when_asked() {
        let mut file = build_picture(88, &[7; 1024]);
        file[4..8].copy_from_slice(&10u32.to_be_bytes());
        assert!(read(&file).is_none());
        assert!(Objects::read(&file).is_none());
        let objects = Objects::read_as_version_9(&file).unwrap();
        assert_eq!(objects.kinds_held(), ["igObjectList", PICTURE]);
        let picture = objects.picture().unwrap();
        assert_eq!((picture.format, picture.width, picture.height), (0x98cb_2a65, 88, 88));
        assert!(Objects::read_as_version_9(b"IGZ\x01\x00\x00\x00\x0a and nothing laid out").is_none());
        assert!(Objects::read_as_version_9(b"IGA\x1a not a file of this format").is_none());
    }

    /// A picture file laid out the way the game's are, with `pixels` for
    /// its pixel data. Trap Team's have no strings and no list section, so
    /// `path` is left out for them.
    pub(crate) fn build(version: u32, path: Option<&str>, format: u32, width: u16, height: u16, pixels: &[u8]) -> Vec<u8> {
        let mut out = vec![0; 0x800];
        out[0..4].copy_from_slice(&MAGIC.to_be_bytes());
        out[4..8].copy_from_slice(&version.to_be_bytes());

        let tables = out.len();
        let mut entries = vec![(OUTSIDE, [format.to_be_bytes(), [0; 4]].concat())];
        if let Some(path) = path {
            let mut strings = path.as_bytes().to_vec();
            strings.push(0);
            while strings.len() % 4 != 0 {
                strings.push(0);
            }
            entries.insert(0, (STRINGS, strings));
        }
        for (kind, body) in entries {
            let length = 16 + body.len();
            out.extend_from_slice(&kind.to_be_bytes());
            out.extend_from_slice(&1u32.to_be_bytes());
            out.extend_from_slice(&(length as u32).to_be_bytes());
            out.extend_from_slice(&16u32.to_be_bytes());
            out.extend_from_slice(&body);
        }
        let tables_size = out.len() - tables;
        let mut sections = vec![(tables, tables_size, 0)];
        if version == SWAP_FORCE {
            sections.push((out.len(), 0x40, 4));
            out.extend_from_slice(&[0; 0x40]);
        }
        let size_at = if version == SWAP_FORCE { SWAP_FORCE_OBJECT.1 } else { TRAP_TEAM_OBJECT.1 };
        let object = out.len();
        out.extend_from_slice(&[0; 0x100]);
        out[object + size_at..object + size_at + 2].copy_from_slice(&width.to_be_bytes());
        out[object + size_at + 2..object + size_at + 4].copy_from_slice(&height.to_be_bytes());
        sections.push((object, 0x100, 16));
        let align = 0x200;
        sections.push((out.len(), align + pixels.len(), align));
        out.extend_from_slice(&vec![0; align]);
        out.extend_from_slice(pixels);

        for (index, (offset, size, alignment)) in sections.into_iter().enumerate() {
            let at = SECTIONS + index * 16;
            out[at..at + 4].copy_from_slice(&(offset as u32).to_be_bytes());
            out[at + 4..at + 8].copy_from_slice(&(size as u32).to_be_bytes());
            out[at + 8..at + 12].copy_from_slice(&(alignment as u32).to_be_bytes());
        }
        out
    }

    #[test]
    fn a_picture_gives_its_name_format_size_and_pixels() {
        let pixels: Vec<u8> = (0..64).collect();
        let path = "U:\\data\\textures\\ui\\Spyro2012_WiiPortrait.tga";
        let bytes = build(SWAP_FORCE, Some(path), 0x98cb_2a65, 256, 128, &pixels);
        let picture = read(&bytes).unwrap();
        assert_eq!(picture.source, "Spyro2012_WiiPortrait");
        assert_eq!(picture.format, 0x98cb_2a65);
        assert_eq!((picture.width, picture.height), (256, 128));
        assert_eq!(picture.pixels, pixels);
    }

    #[test]
    fn a_trap_team_picture_gives_its_format_size_and_pixels() {
        let pixels: Vec<u8> = (0..96).collect();
        let bytes = build(TRAP_TEAM, None, 0x98cb_2a65, 171, 171, &pixels);
        let picture = read(&bytes).unwrap();
        assert_eq!(picture.source, "");
        assert_eq!(picture.format, 0x98cb_2a65);
        assert_eq!((picture.width, picture.height), (171, 171));
        assert_eq!(picture.pixels, pixels);
    }

    #[test]
    fn a_file_tells_its_version_even_when_not_known() {
        assert_eq!(version(&build(TRAP_TEAM, None, 0, 4, 4, &[0; 16])), Some(TRAP_TEAM));
        assert_eq!(version(b"IGZ\x01\x00\x00\x00\x0a"), Some(10));
        assert!(known(GIANTS) && known(TRAP_TEAM) && known(SUPERCHARGERS) && !known(10));
        assert!(read(b"IGZ\x01\x00\x00\x00\x0a and a version not known").is_none());
        assert_eq!(version(b"IGA\x1a"), None);
    }

    #[test]
    fn other_files_are_not_pictures() {
        assert!(read(b"IGA\x1a nothing like a picture").is_none());
        assert!(read(&[0; 16]).is_none());
        assert!(screen(b"IGA\x1a nothing like a screen").is_none());
    }

    #[test]
    fn objects_start_where_giants_says() {
        // The first bytes of the list in the game's Collection screen, whose
        // first objects are a list at 4 and others at 0x3F4, 0x410 and 0x434.
        assert_eq!(object_starts(&[0xb0, 0x3f, 0x86, 0x61], 4), Some(vec![4, 0x3f4, 0x410, 0x434]));
        assert_eq!(object_starts(&[0x08], 2), None);
    }

    /// One of Giants' screens laid out as the game's are, with an object of
    /// another kind and then a picture named by `path`, its pixels `pixels`.
    pub(crate) fn build_screen(path: &str, format: u32, width: u16, height: u16, pixels: &[u8]) -> Vec<u8> {
        let word = |out: &mut Vec<u8>, value: u32| out.extend_from_slice(&value.to_be_bytes());
        let mut out = vec![0; 0x800];
        out[0..4].copy_from_slice(&MAGIC.to_be_bytes());
        out[4..8].copy_from_slice(&GIANTS.to_be_bytes());

        let tables = out.len();
        let entries: [(u32, u32, Vec<u8>); 4] = [
            (KINDS, 2, b"igObjectList\0igImage2\0\0\0".to_vec()),
            (OUTSIDE_THINGS, 1, [format.to_be_bytes(), 0x843c_d0c2u32.to_be_bytes()].concat()),
            // Objects at 4 and 0x1C: steps of no fours, then five.
            (OBJECTS, 2, vec![0x50, 0, 0, 0]),
            // The pixels: 0x80 into the pixels' section, as the game's start.
            (MEMORY, 1, [(0x2800_0000 | pixels.len() as u32).to_be_bytes(), 0x0100_0080u32.to_be_bytes()].concat()),
        ];
        out.extend_from_slice(&[0; 0x1c]);
        out[tables + 0x10..tables + 0x14].copy_from_slice(&(entries.len() as u32).to_be_bytes());
        out[tables + 0x14..tables + 0x18].copy_from_slice(&0x1cu32.to_be_bytes());
        for (number, count, body) in entries {
            word(&mut out, number);
            word(&mut out, 0);
            word(&mut out, 0);
            word(&mut out, count);
            word(&mut out, 24 + body.len() as u32);
            word(&mut out, 24);
            out.extend_from_slice(&body);
        }

        // The object at 4 is left as zeros, which makes it an igObjectList.
        let objects = out.len();
        out.extend_from_slice(&[0; 0x1c + 0x60]);
        let picture = objects + 0x1c;
        out[picture..picture + 4].copy_from_slice(&1u32.to_be_bytes());
        // Its name starts the strings' section, number 2 counting from the
        // objects'.
        out[picture + PICTURE_NAME..picture + PICTURE_NAME + 4].copy_from_slice(&0x0200_0000u32.to_be_bytes());
        out[picture + PICTURE_SIZE..picture + PICTURE_SIZE + 2].copy_from_slice(&width.to_be_bytes());
        out[picture + PICTURE_SIZE + 2..picture + PICTURE_SIZE + 4].copy_from_slice(&height.to_be_bytes());
        out[picture + PICTURE_FORMAT..picture + PICTURE_FORMAT + 4].copy_from_slice(&0x8000_0000u32.to_be_bytes());

        let pixels_at = out.len();
        out.extend_from_slice(&[0; 0x80]);
        out.extend_from_slice(pixels);
        let strings = out.len();
        out.extend_from_slice(path.as_bytes());
        out.push(0);

        for (index, offset) in [tables, objects, pixels_at, strings].into_iter().enumerate() {
            let at = GIANTS_SECTIONS + index * 16;
            out[at..at + 4].copy_from_slice(&(offset as u32).to_be_bytes());
        }
        out
    }

    /// A file of version 5 laid out as Spyro's Adventure's on the Wii are: a
    /// list at 4 and then `pictures`, 0x40 apart from 0x40, each given by
    /// its whole name (empty for none), its mark at 0x1C, its size and its
    /// pixels, all in table 2's one format, CMPR's. Its sections are the
    /// tables, the objects, the strings and the pixels, as the game's.
    pub(crate) fn build_wii(pictures: &[(&str, u32, u16, u16, &[u8])]) -> Vec<u8> {
        let word = |out: &mut Vec<u8>, value: u32| out.extend_from_slice(&value.to_be_bytes());
        let mut out = vec![0; 0x800];
        out[0..4].copy_from_slice(&MAGIC.to_be_bytes());
        out[4..8].copy_from_slice(&SPYROS_ADVENTURE_WII.to_be_bytes());

        // The starts: 4, then 0x40, then 0x40 on each time.
        let steps = std::iter::once(0).chain(std::iter::once(14)).chain(std::iter::repeat(15)).take(1 + pictures.len());
        let mut nibbles = Vec::new();
        for mut number in steps {
            loop {
                let more = number > 7;
                nibbles.push((number & 7) as u8 | if more { 8 } else { 0 });
                number >>= 3;
                if !more {
                    break;
                }
            }
        }
        let packed: Vec<u8> = nibbles.chunks(2).map(|pair| pair[0] | pair.get(1).copied().unwrap_or(0) << 4).collect();
        let (mut strings, mut pixels, mut memory) = (Vec::new(), Vec::new(), Vec::new());
        let mut names = Vec::new();
        for &(name, _, _, _, data) in pictures {
            names.push(if name.is_empty() { 0 } else { 0x0100_0000 | strings.len() as u32 });
            if !name.is_empty() {
                strings.extend_from_slice(name.as_bytes());
                strings.push(0);
            }
            memory.extend_from_slice(&(0x1800_0000 | data.len() as u32).to_be_bytes());
            memory.extend_from_slice(&(0x0200_0000 | pixels.len() as u32).to_be_bytes());
            pixels.extend_from_slice(data);
        }
        let tables = out.len();
        let entries: [(u32, usize, Vec<u8>); 4] = [
            (KINDS, 2, b"igObjectList\0igImage2\0\0\0".to_vec()),
            (OUTSIDE_THINGS, 1, [0x79dd_819eu32.to_be_bytes(), 0x843c_d0c2u32.to_be_bytes()].concat()),
            (OBJECTS, 1 + pictures.len(), packed),
            (MEMORY, pictures.len(), memory),
        ];
        out.extend_from_slice(&[0; 0x1c]);
        out[tables + 0x10..tables + 0x14].copy_from_slice(&(entries.len() as u32).to_be_bytes());
        out[tables + 0x14..tables + 0x18].copy_from_slice(&0x1cu32.to_be_bytes());
        for (number, count, mut body) in entries {
            body.resize(body.len().next_multiple_of(4), 0);
            word(&mut out, number);
            word(&mut out, 0);
            word(&mut out, 0);
            word(&mut out, count as u32);
            word(&mut out, 24 + body.len() as u32);
            word(&mut out, 24);
            out.extend_from_slice(&body);
        }

        // The list at 4 is left as zeros, which makes it an igObjectList.
        let objects = out.len();
        out.resize(objects + 0x40 * (1 + pictures.len()), 0);
        for (index, &(_, mark, width, height, _)) in pictures.iter().enumerate() {
            let picture = objects + 0x40 * (1 + index);
            let mut field = |at: usize, value: u32| out[picture + at..picture + at + 4].copy_from_slice(&value.to_be_bytes());
            field(0, 1);
            field(PICTURE_NAME, names[index]);
            field(WII_PICTURE_SIZE, u32::from(width) << 16 | u32::from(height));
            field(WII_PICTURE_FORMAT, 0x8000_0000);
            field(WII_PICTURE_ROLE, mark);
            field(WII_PICTURE_PIXELS, index as u32);
        }
        let strings_at = out.len();
        out.extend_from_slice(&strings);
        let pixels_at = out.len();
        out.extend_from_slice(&pixels);

        for (index, offset) in [tables, objects, strings_at, pixels_at].into_iter().enumerate() {
            let at = GIANTS_SECTIONS + index * 16;
            out[at..at + 4].copy_from_slice(&(offset as u32).to_be_bytes());
        }
        out
    }

    #[test]
    fn a_wii_screen_gives_each_picture_with_its_alpha() {
        let (colour, alpha, other): (Vec<u8>, Vec<u8>, Vec<u8>) = (vec![1; 32], vec![2; 32], vec![3; 32]);
        let folder = "levels/includes/ui_main/sprites/elementalicons";
        let pictures = screen(&build_wii(&[
            // An alpha may come before its own picture.
            (&format!("{folder}/fire_128.png_ALPHACHANNEL"), 0, 8, 8, &alpha),
            (&format!("{folder}/fire_128.png"), 1, 8, 8, &colour),
            (&format!("{folder}/life_128.png"), 2, 8, 8, &other),
            // An alpha of another size isn't this picture's.
            (&format!("{folder}/life_128.png_ALPHACHANNEL"), 0, 16, 8, &[4; 64]),
        ]))
        .unwrap();
        let read: Vec<_> = pictures.iter().map(|picture| (picture.source.as_str(), picture.width, picture.alpha.as_deref())).collect();
        assert_eq!(read, [("fire_128", 8, Some(&alpha[..])), ("life_128", 8, None), ("life_128", 16, None)]);
        assert_eq!(pictures[0].pixels, colour);
        assert_eq!(pictures[0].format, 0x79dd_819e);
    }

    #[test]
    fn a_wii_file_of_one_picture_gives_it_with_its_alpha() {
        let (colour, alpha) = ((0..=255).collect::<Vec<u8>>(), vec![9; 256]);
        let pictures = screen(&build_wii(&[("", 1, 16, 32, &colour), ("", 0, 16, 32, &alpha)])).unwrap();
        assert_eq!(pictures.len(), 1);
        assert_eq!((pictures[0].source.as_str(), pictures[0].width, pictures[0].height), ("", 16, 32));
        assert_eq!((pictures[0].pixels.as_slice(), pictures[0].alpha.as_deref()), (&colour[..], Some(&alpha[..])));
        // Two pictures not marked as an alpha stay two.
        assert_eq!(screen(&build_wii(&[("", 1, 16, 32, &colour), ("", 1, 16, 32, &alpha)])).unwrap().len(), 2);
    }

    #[test]
    fn a_giants_screen_gives_each_picture_with_its_name() {
        let pixels: Vec<u8> = (0..=255).collect();
        let path = "levels/includes/ui_main/sprites/collections/sky2/portraits/airdragon.png";
        let pictures = screen(&build_screen(path, 0x942d_575f, 16, 16, &pixels)).unwrap();
        assert_eq!(pictures.len(), 1);
        assert_eq!(pictures[0].source, "airdragon");
        assert_eq!(pictures[0].format, 0x942d_575f);
        assert_eq!((pictures[0].width, pictures[0].height), (16, 16));
        assert_eq!(pictures[0].pixels, pixels);
    }
}
