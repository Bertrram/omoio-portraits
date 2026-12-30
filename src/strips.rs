//! A piece of a model as Spyro's Adventure keeps it on the Wii: an
//! `igGeometryAttr`, with an `igVertexBuffer` at 0x10 and an
//! `igIndexBuffer` at 0x14, each giving the number of its block of memory at
//! 0x14.
//!
//! The first has the number of corners at 0x08 and an `igVertexFormat` at
//! 0x18, which has how long a corner is at 0x08. The block has the corners'
//! places and normals together, ten bytes each: three 16-bit numbers, three
//! 8-bit ones and one that isn't used. Then their colours, two or four bytes
//! or none, and where on its picture each is, two 16-bit numbers. A piece
//! with bones has four bytes a corner twice more, how much of which bones
//! move it. Each of these is filled up to 32 bytes, and after them is how
//! many bits of a place, a normal and a picture's place are after the point,
//! 32-bit each.
//!
//! The second has the number of corners it lists at 0x08, and how many bytes
//! it takes to say how long its strips are at 0x0C. The block is a list for
//! the Wii's graphics chip: 0x9F, how many corners the strip has, 16-bit,
//! and for each corner its number once for every part of it: the place, the
//! normal, the colour if it has one and the picture's. They are 8-bit in
//! some and 16-bit in others, as the block's size tells. Zeros fill it up.
//!
//! Worked out from the game's own file, 30 December 2026: all 86 pieces of
//! its 45 hats read to the end this way, with every number of a corner the
//! same.

use crate::edge::Mesh;
use crate::igz::Objects;

pub const PIECE: &str = "igGeometryAttr";
const CORNERS: usize = 0x10;
const ORDER: usize = 0x14;
const COUNT: usize = 0x08;
const BLOCK: usize = 0x14;
const FORMAT: usize = 0x18;
const CORNER_LENGTH: usize = 0x08;
const STRIPS_LENGTH: usize = 0x0c;
const PLACE_LENGTH: usize = 10;
const PICTURE_PLACE_LENGTH: usize = 4;
const BONES_LENGTH: usize = 4;
const POINTS_LENGTH: usize = 12;
const FILLED_TO: usize = 32;
const STRIP: u8 = 0x9f;
const STRIP_HEAD: usize = 3;

pub fn mesh(objects: &Objects, piece: usize) -> Option<Mesh> {
    let (corners, order) = (objects.object(piece, CORNERS)?, objects.object(piece, ORDER)?);
    let count = objects.word(corners, COUNT)? as usize;
    let length = objects.word(objects.object(corners, FORMAT)?, CORNER_LENGTH)? as usize;
    let more = length.checked_sub(PLACE_LENGTH + PICTURE_PLACE_LENGTH)?;
    let bones = if more >= BONES_LENGTH * 2 { 2 } else { 0 };
    let colour = more - bones * BONES_LENGTH;
    let block = objects.numbered_block(corners, BLOCK)?;
    let filled = |length: usize| count.checked_mul(length).map(|bytes| bytes.next_multiple_of(FILLED_TO));
    let pictured = filled(PLACE_LENGTH)? + filled(colour)?;
    let end = pictured + filled(PICTURE_PLACE_LENGTH)? + bones * filled(BONES_LENGTH)?;
    if block.len() != end + POINTS_LENGTH {
        return None;
    }
    let size = |at: usize| {
        let bits = block.get(end + at * 4..end + at * 4 + 4)?;
        (bits[..3] == [0; 3] && bits[3] < 16).then(|| f32::from(1u16 << bits[3]))
    };
    let [place, normal, picture] = [size(0)?, size(1)?, size(2)?];
    let half = |at: usize| f32::from(i16::from_be_bytes([block[at], block[at + 1]]));

    let words = (objects.word(order, STRIPS_LENGTH)? & 0xff_ffff) as usize / 4;
    let listed = objects.word(order, COUNT)? as usize;
    let numbers = if colour > 0 { 4 } else { 3 };
    let order = objects.numbered_block(order, BLOCK)?;
    let wide = if order.len() >= words * STRIP_HEAD + listed.checked_mul(numbers * 2)? { 2 } else { 1 };
    Some(Mesh {
        places: (0..count).map(|corner| [0, 2, 4].map(|more| half(corner * PLACE_LENGTH + more) / place)).collect(),
        normals: (0..count).map(|corner| [6, 7, 8].map(|more| f32::from(block[corner * PLACE_LENGTH + more] as i8) / normal)).collect(),
        colours: Vec::new(),
        on_picture: (0..count).map(|corner| [0, 2].map(|more| half(pictured + corner * PICTURE_PLACE_LENGTH + more) / picture)).collect(),
        triangles: triangles(order, numbers, wide, count)?,
    })
}

/// The triangles of the strips in a list, whose corners have so many
/// `numbers`, each `wide` bytes. `None` for a list with anything else in it.
fn triangles(mut list: &[u8], numbers: usize, wide: usize, corners: usize) -> Option<Vec<[u16; 3]>> {
    let mut triangles = Vec::new();
    while let Some((&first, rest)) = list.split_first() {
        if first == 0 {
            list = rest;
            continue;
        }
        let count = usize::from(u16::from_be_bytes([*rest.first()?, *rest.get(1)?]));
        let strip = rest.get(2..2 + count * numbers * wide).filter(|_| first == STRIP)?;
        list = &rest[2 + strip.len()..];
        let corner = |bytes: &[u8]| if wide == 2 { u16::from_be_bytes([bytes[0], bytes[1]]) } else { u16::from(bytes[0]) };
        let strip: Vec<u16> = strip.chunks_exact(numbers * wide).map(corner).collect();
        if strip.iter().any(|&corner| usize::from(corner) >= corners) {
            return None;
        }
        // Every other triangle of a strip goes the other way round.
        let turned = |(at, three): (usize, &[u16])| if at % 2 == 0 { [three[0], three[1], three[2]] } else { [three[1], three[0], three[2]] };
        triangles.extend(strip.windows(3).enumerate().map(turned));
    }
    Some(triangles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_become_triangles() {
        // Four corners of three numbers each, 8-bit, among zeros.
        let list = [0, STRIP, 0, 4, 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 0, 0];
        assert_eq!(triangles(&list, 3, 1, 4), Some(vec![[0, 1, 2], [2, 1, 3]]));
        // A corner the piece doesn't have, one cut short, and something else.
        assert_eq!(triangles(&list, 3, 1, 3), None);
        assert_eq!(triangles(&list[..12], 3, 1, 4), None);
        assert_eq!(triangles(&[0x90, 0, 0], 3, 1, 4), None);
        // The same with 16-bit numbers.
        let list: Vec<u8> = [STRIP, 0, 3].into_iter().chain([1u16, 1, 1, 0, 0, 0, 2, 2, 2].into_iter().flat_map(u16::to_be_bytes)).collect();
        assert_eq!(triangles(&list, 3, 2, 3), Some(vec![[1, 0, 2]]));
    }
}
