//! The Wii U's graphics chip keeps a texture in tiles, not row by row. This
//! puts the blocks of a DXT5 or DXN picture (128 bits each), or of a DXT1
//! one (64 bits), back in rows. The chip belongs to AMD's R600 family, set
//! up with 2 pipes, 4 banks and a 256-byte pipe interleave. A texture is 2D
//! tiled, padded out to whole macro tiles (32 x 16 blocks), or 1D tiled,
//! padded to whole micro tiles (8 x 8); the game's own pictures show which
//! by their size, a 120-pixel icon being 2D and a 160-pixel one 1D. Written
//! from the family's addressing rules and checked by eye against the game's
//! own pictures. A picture with smaller copies of itself after it, as a
//! model's has, is longer than its own size says: it is 2D tiled when it
//! fills a whole macro tile.

const MICRO: usize = 8;
const PIPES: usize = 2;
const BANKS: usize = 4;
const PIPE_BITS: usize = 1;
const BANK_BITS: usize = 2;
const INTERLEAVE_BITS: usize = 8;
const MACRO_WIDE: usize = MICRO * BANKS;
const MACRO_HIGH: usize = MICRO * PIPES;

/// Where a block sits among the 64 of its 8 x 8 micro tile. The first two
/// bits change places with the size of a block.
fn micro_index(x: usize, y: usize, block: usize) -> usize {
    let (first, second) = if block == 16 { (y, x) } else { (x, y) };
    (first & 1) | (second & 1) << 1 | (x >> 1 & 1) << 2 | (x >> 2 & 1) << 3 | (y >> 1 & 1) << 4 | (y >> 2 & 1) << 5
}

/// The byte where block (x, y) is kept in a 2D tiled surface `pitch` blocks
/// wide. Each micro tile belongs to one pipe and bank; a macro tile's bytes
/// are spread over all of them, 256 at a time.
fn macro_tiled(x: usize, y: usize, pitch: usize, block: usize) -> usize {
    let pipe = ((y >> 3) ^ (x >> 3)) & 1;
    let bank = ((y / (16 * PIPES)) ^ (x >> 3)) & 1 | (((y / (8 * PIPES)) ^ (x >> 4)) & 1) << 1;
    let macro_bytes = MACRO_WIDE * MACRO_HIGH * block;
    let macro_offset = (x / MACRO_WIDE + pitch / MACRO_WIDE * (y / MACRO_HIGH)) * macro_bytes;
    let total = micro_index(x, y, block) * block + (macro_offset >> (PIPE_BITS + BANK_BITS));
    let interleave = (1 << INTERLEAVE_BITS) - 1;
    (total & !interleave) << (PIPE_BITS + BANK_BITS)
        | bank << (INTERLEAVE_BITS + PIPE_BITS)
        | pipe << INTERLEAVE_BITS
        | total & interleave
}

/// The byte where block (x, y) is kept in a 1D tiled surface: whole micro
/// tiles, row after row.
fn micro_tiled(x: usize, y: usize, pitch: usize, block: usize) -> usize {
    ((y / MICRO) * (pitch / MICRO) + x / MICRO) * MICRO * MICRO * block + micro_index(x, y, block) * block
}

/// The blocks of a tiled surface `wide` x `high` blocks of `block` bytes, in
/// rows. `None` when the data is too short for that size. `smaller` says
/// that smaller copies follow it.
pub fn untile(tiled: &[u8], wide: usize, high: usize, block: usize, smaller: bool) -> Option<Vec<u8>> {
    let padded_2d = wide.next_multiple_of(MACRO_WIDE) * high.next_multiple_of(MACRO_HIGH) * block;
    let two_d = if smaller { wide >= MACRO_WIDE && high >= MACRO_HIGH } else { tiled.len() >= padded_2d };
    let pitch = wide.next_multiple_of(if two_d { MACRO_WIDE } else { MICRO });
    let mut rows = vec![0; wide * high * block];
    for y in 0..high {
        for x in 0..wide {
            let from = if two_d { macro_tiled(x, y, pitch, block) } else { micro_tiled(x, y, pitch, block) };
            let to = (y * wide + x) * block;
            rows[to..to + block].copy_from_slice(tiled.get(from..from + block)?);
        }
    }
    Some(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dxt5::BLOCK_BYTES;

    fn every_block_somewhere_else(address: impl Fn(usize, usize) -> usize, wide: usize, high: usize) {
        let mut taken = vec![false; wide * high];
        for y in 0..high {
            for x in 0..wide {
                let at = address(x, y);
                assert_eq!(at % BLOCK_BYTES, 0);
                assert!(at / BLOCK_BYTES < taken.len(), "({x}, {y}) lands outside the surface");
                assert!(!taken[at / BLOCK_BYTES], "({x}, {y}) lands on another block");
                taken[at / BLOCK_BYTES] = true;
            }
        }
    }

    #[test]
    fn each_block_has_its_own_place() {
        every_block_somewhere_else(|x, y| macro_tiled(x, y, 64, BLOCK_BYTES), 64, 64);
        every_block_somewhere_else(|x, y| macro_tiled(x, y, 128, BLOCK_BYTES), 128, 128);
        every_block_somewhere_else(|x, y| micro_tiled(x, y, 16, BLOCK_BYTES), 16, 16);
    }

    #[test]
    fn blocks_land_where_the_game_put_them() {
        // Worked out by hand from the rules, and matching Spyro's portrait.
        assert_eq!(macro_tiled(0, 0, 64, BLOCK_BYTES), 0);
        assert_eq!(macro_tiled(0, 1, 64, BLOCK_BYTES), 16);
        assert_eq!(macro_tiled(1, 0, 64, BLOCK_BYTES), 32);
        assert_eq!(macro_tiled(0, 8, 64, BLOCK_BYTES), 256);
        assert_eq!(macro_tiled(8, 0, 64, BLOCK_BYTES), 768);
        assert_eq!(micro_tiled(8, 0, 16, BLOCK_BYTES), 1024);
    }

    #[test]
    fn too_little_data_is_refused() {
        assert!(untile(&[0; 100], 64, 64, BLOCK_BYTES, false).is_none());
        assert_eq!(untile(&vec![0; 64 * 64 * 16], 64, 64, BLOCK_BYTES, false).map(|rows| rows.len()), Some(64 * 64 * 16));
    }

    #[test]
    fn the_size_of_the_data_tells_the_layout() {
        // A 120-pixel icon fills whole macro tiles once padded: 2D. A
        // 160-pixel one is only big enough for micro tiles: 1D. The block at
        // (8, 0) is kept at a different byte in each layout, so marking it
        // there shows which one was read.
        let marked = |at: usize, size: usize| {
            let mut data = vec![0u8; size];
            data[at..at + BLOCK_BYTES].fill(7);
            data
        };
        assert_ne!(macro_tiled(8, 0, 32, BLOCK_BYTES), micro_tiled(8, 0, 32, BLOCK_BYTES));
        let two_d = untile(&marked(macro_tiled(8, 0, 32, BLOCK_BYTES), 32 * 32 * 16), 30, 30, BLOCK_BYTES, false).unwrap();
        assert_eq!(two_d[8 * BLOCK_BYTES], 7);
        let one_d = untile(&marked(micro_tiled(8, 0, 40, BLOCK_BYTES), 40 * 40 * 16), 40, 40, BLOCK_BYTES, false).unwrap();
        assert_eq!(one_d[8 * BLOCK_BYTES], 7);
    }

    #[test]
    fn small_blocks_change_the_first_two_bits() {
        every_block_somewhere_else(|x, y| macro_tiled(x, y, 64, 8) * 2, 64, 64);
        every_block_somewhere_else(|x, y| micro_tiled(x, y, 16, 8) * 2, 16, 16);
        assert_eq!((macro_tiled(1, 0, 64, 8), macro_tiled(0, 1, 64, 8)), (8, 16));
        assert_eq!((micro_tiled(1, 0, 16, 8), micro_tiled(0, 1, 16, 8)), (8, 16));
    }

    #[test]
    fn a_picture_with_smaller_ones_after_it_is_2d_tiled_from_a_whole_macro_tile() {
        // 16 x 16 blocks and what follows them are long enough for 2D.
        let mut tiled = vec![0; 32 * 16 * 8];
        tiled[micro_tiled(8, 0, 16, 8)] = 7;
        assert_eq!(untile(&tiled, 16, 16, 8, true).unwrap()[8 * 8], 7);
        let mut tiled = vec![0; 32 * 32 * 8];
        tiled[macro_tiled(8, 0, 32, 8)] = 7;
        assert_eq!(untile(&tiled, 32, 32, 8, true).unwrap()[8 * 8], 7);
    }
}
