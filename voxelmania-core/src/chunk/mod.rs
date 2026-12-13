pub mod types;

use crate::block::{Block, BlockId};

pub const CHUNK_SIZE: usize = 16;
pub const CHUNK_VOLUME: usize = CHUNK_SIZE.pow(3);

#[derive(Debug, Clone)]
pub struct Chunk {
    blocks: [Block; CHUNK_VOLUME],
    dirty: bool,
}

impl Chunk {
    /// Creates a void chunk
    pub fn new() -> Self {
        Self {
            blocks: [Block::new(BlockId::AIR); CHUNK_VOLUME],
            dirty: true,
        }
    }

    /// Returns a block at the specified local coordinates.
    pub fn get(&self, bx: usize, by: usize, bz: usize) -> Option<&Block> {
        let index = Self::index(bx, by, bz)?;

        self.blocks.get(index)
    }

    pub fn get_block(&self, bx: usize, by: usize, bz: usize) -> Option<&Block> {
        self.get(bx, by, bz)
    }

    /// Returns chunk dirty flag boolean value
    pub fn dirty(&self) -> bool {
        self.dirty
    }

    pub fn clear_dirty(&mut self) {
        self.dirty = false;
    }

    /// Sets a block at the specified local coordinates.
    ///
    /// Returns false if the coordinates are outside the chunk.
    pub fn set(&mut self, bx: usize, by: usize, bz: usize, block: Block) -> bool {
        let Some(index) = Self::index(bx, by, bz) else {
            return false;
        };

        self.blocks[index] = block;
        self.dirty = true;
        true
    }

    pub fn set_block(&mut self, bx: usize, by: usize, bz: usize, block: Block) -> bool {
        self.set(bx, by, bz, block)
    }

    /// Returns the number of blocks in the chunk.
    pub const fn volume() -> usize {
        CHUNK_VOLUME
    }

    fn index(x: usize, y: usize, z: usize) -> Option<usize> {
        if x >= CHUNK_SIZE || y >= CHUNK_SIZE || z >= CHUNK_SIZE {
            return None;
        }

        Some(x + CHUNK_SIZE * (y + CHUNK_SIZE * z))
    }
}

impl Default for Chunk {
    fn default() -> Self {
        Self::new()
    }
}
