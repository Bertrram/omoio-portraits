//! A piece of a model as the PS3's geometry library keeps it, which Giants
//! and Trap Team use: an `igPS3EdgeGeometrySegment`.
//!
//! The segment gives blocks, each a size and a pointer: 16 bytes of
//! settings at 0x08, the triangles at 0x10, the corners' places at 0x1C as
//! three floats each, their normals and the like at 0x38, and how those are
//! laid out at 0x78. The settings have the number of corners at 8 and three
//! times the number of triangles at 10, 16-bit both. The layout starts with
//! how many fields there are and how long a corner is; from 8 on it has
//! eight bytes a field: where it is, its form, how many numbers it has,
//! none, its size and what it is.
//!
//! The triangles are packed. A head has how many corners are given by their
//! distance, a bias, and the length of the first of three streams, 16-bit
//! each, then how many bits a distance takes. The first stream has a bit for
//! every corner written: 0 for the next one not used yet, 1 for one given in
//! the third stream, as its distance from the one eight before it there. The
//! second has two bits a triangle: 3 for three new corners, or which side of
//! the triangle before it shares, its third corner new.
//!
//! Worked out from the games' files, 30 December 2026: with this reading
//! the counts of all three streams add up to the block's size, and of the
//! ways to read the two bits this gives the shortest sides by far.

use crate::igz::Objects;

pub const SEGMENT: &str = "igPS3EdgeGeometrySegment";
const SETTINGS: usize = 0x08;
const TRIANGLES: usize = 0x10;
const PLACES: usize = 0x1c;
const REST: usize = 0x38;
const LAYOUT: usize = 0x78;
const CORNERS_BEFORE: usize = 8;
/// What a field is, and the forms it can have.
const NORMAL: u8 = 2;
const COLOUR: u8 = 3;
const PICTURE_PLACE: u8 = 8;
const HALVES: u8 = 3;
const BYTES: u8 = 4;
const PACKED: u8 = 6;

/// A piece of a model: its corners and its triangles, three corners each.
#[derive(Default)]
pub struct Mesh {
    pub places: Vec<[f32; 3]>,
    /// Empty when the piece has none.
    pub normals: Vec<[f32; 3]>,
    pub colours: Vec<[f32; 4]>,
    /// Where on its picture each corner is.
    pub on_picture: Vec<[f32; 2]>,
    pub triangles: Vec<[u16; 3]>,
}

pub fn mesh(objects: &Objects, segment: usize) -> Option<Mesh> {
    let settings = objects.block(segment, SETTINGS)?;
    let (corners, indices) = (usize::from(be16(settings, 8)?), usize::from(be16(settings, 10)?));
    let places = objects.block(segment, PLACES)?;
    let float = |bytes: &[u8], at: usize| be32(bytes, at).map(f32::from_bits).filter(|number| number.is_finite());
    let mut mesh = Mesh {
        places: (0..corners).map(|at| Some([float(places, at * 12)?, float(places, at * 12 + 4)?, float(places, at * 12 + 8)?])).collect::<Option<_>>()?,
        triangles: triangles(objects.block(segment, TRIANGLES)?, corners, indices / 3)?,
        ..Mesh::default()
    };
    let (Some(rest), Some(layout)) = (objects.block(segment, REST), objects.block(segment, LAYOUT)) else {
        return Some(mesh);
    };
    let stride = usize::from(*layout.get(1)?);
    for field in layout.get(8..)?.chunks_exact(8).take(usize::from(layout[0])) {
        let &[from, form, count, _, _, what, ..] = field else { continue };
        let at = |corner: usize| corner * stride + usize::from(from);
        match (what, form, count) {
            (NORMAL, PACKED, 1) => mesh.normals = (0..corners).map(|corner| be32(rest, at(corner)).map(normal)).collect::<Option<_>>()?,
            (COLOUR, BYTES, 4) => {
                let colour = |bytes: &[u8]| [0, 1, 2, 3].map(|channel| f32::from(bytes[channel]) / 255.0);
                mesh.colours = (0..corners).map(|corner| rest.get(at(corner)..at(corner) + 4).map(colour)).collect::<Option<_>>()?;
            }
            (PICTURE_PLACE, HALVES, 2) => {
                mesh.on_picture = (0..corners).map(|corner| Some([half(be16(rest, at(corner))?), half(be16(rest, at(corner) + 2)?)])).collect::<Option<_>>()?;
            }
            _ => {}
        }
    }
    Some(mesh)
}

/// The triangles of a piece with `corners` corners. `None` when they don't
/// add up.
fn triangles(packed: &[u8], corners: usize, count: usize) -> Option<Vec<[u16; 3]>> {
    let (given, bias, first) = (usize::from(be16(packed, 0)?), i32::from(be16(packed, 2)?), usize::from(be16(packed, 4)?));
    let wide = usize::from(*packed.get(6)?);
    let used = packed.get(8..8 + first)?;
    let sides = packed.get(8 + first..8 + first + count.div_ceil(4))?;
    let distances = packed.get(8 + first + count.div_ceil(4)..)?;
    let bit = |bytes: &[u8], at: usize| bytes.get(at / 8).map(|byte| usize::from(byte >> (7 - at % 8) & 1));
    let mut again: Vec<i32> = Vec::with_capacity(given);
    for at in 0..given {
        let distance = (0..wide).try_fold(0, |number, more| Some(number << 1 | bit(distances, at * wide + more)?))?;
        let before = at.checked_sub(CORNERS_BEFORE).map_or(0, |before| again[before]);
        again.push(i32::try_from(distance).ok()?.checked_add(before)?.checked_sub(bias)?);
    }
    let (mut read, mut fresh, mut again) = (0, 0, again.into_iter());
    let mut next = || {
        let corner = if bit(used, read)? == 1 {
            usize::try_from(again.next()?).ok()?
        } else {
            fresh += 1;
            fresh - 1
        };
        read += 1;
        u16::try_from(corner).ok().filter(|_| corner < corners)
    };
    let mut triangle = [0; 3];
    (0..count)
        .map(|at| {
            let [a, b, c] = triangle;
            triangle = match sides[at / 4] >> (6 - at % 4 * 2) & 3 {
                0 => [a, c, next()?],
                1 => [c, b, next()?],
                2 => [b, a, next()?],
                _ => [next()?, next()?, next()?],
            };
            Some(triangle)
        })
        .collect()
}

/// A normal of 11, 11 and 10 bits, the first in the lowest.
fn normal(packed: u32) -> [f32; 3] {
    let packed = packed as i32;
    [(packed << 21 >> 21) as f32 / 1023.0, (packed << 10 >> 21) as f32 / 1023.0, (packed >> 22) as f32 / 511.0]
}

/// A 16-bit float.
fn half(bits: u16) -> f32 {
    let (power, rest) = (i32::from(bits >> 10 & 31), f32::from(bits & 0x3ff) / 1024.0);
    let size = if power == 0 { rest * 2f32.powi(-14) } else { (1.0 + rest) * 2f32.powi(power - 15) };
    if bits & 0x8000 == 0 { size } else { -size }
}

fn be16(bytes: &[u8], at: usize) -> Option<u16> {
    bytes.get(at..at + 2).map(|b| u16::from_be_bytes([b[0], b[1]]))
}

fn be32(bytes: &[u8], at: usize) -> Option<u32> {
    bytes.get(at..at + 4).map(|b| u32::from_be_bytes(b.try_into().unwrap()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangles_share_sides_and_come_back_to_corners() {
        // Three corners each: new ones, and in the second the first again,
        // given as 2 with a bias of 2.
        let again = [0, 1, 0, 2, 0, 1, 3, 0, 0b0001_0000, 0b1111_0000, 0b0100_0000];
        assert_eq!(triangles(&again, 5, 2), Some(vec![[0, 1, 2], [0, 3, 4]]));
        // The number of a corner the piece doesn't have.
        assert_eq!(triangles(&again, 4, 2), None);
        // Three triangles, each sharing another side of the one before it.
        let shared = [0, 0, 0, 0, 0, 1, 0, 0, 0, 0b1100_0110];
        assert_eq!(triangles(&shared, 6, 4), Some(vec![[0, 1, 2], [0, 2, 3], [3, 2, 4], [2, 3, 5]]));
        // Cut short.
        assert_eq!(triangles(&shared[..9], 6, 4), None);
        assert_eq!(triangles(&[], 6, 4), None);
    }

    #[test]
    fn small_numbers_are_read_as_the_graphics_chip_does() {
        assert_eq!([0x3c00, 0xc000, 0x3800, 0].map(half), [1.0, -2.0, 0.5, 0.0]);
        assert_eq!(normal(1023 | 0x401 << 11), [1.0, -1.0, 0.0]);
        assert_eq!(normal(511 << 22), [0.0, 0.0, 1.0]);
    }
}
