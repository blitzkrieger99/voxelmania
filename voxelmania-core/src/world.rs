use std::collections::HashMap;

use crate::{
    block::{Block, BlockRegistry},
    chunk::{CHUNK_SIZE, Chunk, types::ChunkPosition},
};

const CHUNK_SHIFT: u32 = CHUNK_SIZE.ilog2();
const CHUNK_MASK: i32 = (CHUNK_SIZE - 1) as i32;

#[derive(Debug)]
pub struct World {
    chunks: HashMap<ChunkPosition, Chunk>,
    block_registry: BlockRegistry,
}

impl World {
    fn locate(x: i32, y: i32, z: i32) -> (ChunkPosition, usize, usize, usize) {
        (
            ChunkPosition::new(x >> CHUNK_SHIFT, y >> CHUNK_SHIFT, z >> CHUNK_SHIFT),
            (x & CHUNK_MASK) as usize,
            (y & CHUNK_MASK) as usize,
            (z & CHUNK_MASK) as usize,
        )
    }

    /// Creates a new empty world.
    pub fn new() -> Self {
        Self {
            chunks: HashMap::new(),
            block_registry: BlockRegistry::new(),
        }
    }

    /// Inserts a [Chunk] at the specified [ChunkPosition].
    ///
    /// Returns the previous [Chunk] if one existed.
    pub fn insert_chunk(&mut self, position: ChunkPosition, chunk: Chunk) -> Option<Chunk> {
        self.chunks.insert(position, chunk)
    }

    /// Returns [Chunk] by [ChunkPosition]
    pub fn chunk(&self, position: &ChunkPosition) -> Option<&Chunk> {
        self.chunks.get(position)
    }

    /// Returns [Chunk] with edit access
    pub fn chunk_mut(&mut self, position: &ChunkPosition) -> Option<&mut Chunk> {
        self.chunks.get_mut(position)
    }

    /// Returns chunks count
    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    /// Removes [Chunk] by [ChunkPosition]
    pub fn remove_chunk(&mut self, position: &ChunkPosition) -> Option<Chunk> {
        self.chunks.remove(position)
    }

    pub fn contains_chunk(&self, position: &ChunkPosition) -> bool {
        self.chunks.contains_key(position)
    }

    pub fn block_registry(&self) -> &BlockRegistry {
        &self.block_registry
    }

    pub fn block_registry_mut(&mut self) -> &mut BlockRegistry {
        &mut self.block_registry
    }

    pub fn get_block(&self, bx: i32, by: i32, bz: i32) -> Option<&Block> {
        let (cp, bx, by, bz) = Self::locate(bx, by, bz);
        self.chunk(&cp)?.get(bx, by, bz)
    }

    pub fn set_block(&mut self, x: i32, y: i32, z: i32, block: Block) -> bool {
        let (cp, bx, by, bz) = Self::locate(x, y, z);
        let Some(chunk) = self.chunks.get_mut(&cp) else {
            return false;
        };
        chunk.set(bx, by, bz, block)
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}
