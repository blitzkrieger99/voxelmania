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
    pub fn new() -> Self {
        Self {
            chunks: HashMap::new(),
            block_registry: BlockRegistry::new(),
        }
    }

    // === CHUNKS ===
    pub fn chunk(&self, cp: &ChunkPosition) -> Option<&Chunk> {
        self.chunks.get(cp)
    }

    pub fn chunk_mut(&mut self, cp: &ChunkPosition) -> Option<&mut Chunk> {
        self.chunks.get_mut(cp)
    }

    pub fn insert_chunk(&mut self, cp: ChunkPosition, chunk: Chunk) -> Option<Chunk> {
        self.chunks.insert(cp, chunk)
    }

    pub fn remove_chunk(&mut self, cp: &ChunkPosition) -> Option<Chunk> {
        self.chunks.remove(cp)
    }

    pub fn contains_chunk(&self, cp: &ChunkPosition) -> bool {
        self.chunks.contains_key(cp)
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    pub fn clear_chunk(&mut self) {
        self.chunks.clear();
    }

    // === BLOCKS ===
    pub fn block_registry(&self) -> &BlockRegistry {
        &self.block_registry
    }

    pub fn block_registry_mut(&mut self) -> &mut BlockRegistry {
        &mut self.block_registry
    }

    /// Returns the block at the specified world coordinates.
    pub fn get_block(&self, wx: i32, wy: i32, wz: i32) -> Option<&Block> {
        let (chunk_position, bx, by, bz) = world_to_local(wx, wy, wz);
        self.chunk(&chunk_position)?.get_block(bx, by, bz)
    }

    /// Sets the block at the specified world coordinates.
    ///
    /// Returns false only if the chunk does not exist
    pub fn set_block(&mut self, wx: i32, wy: i32, wz: i32, block: Block) -> bool {
        let (chunk_position, bx, by, bz) = world_to_local(wx, wy, wz);
        let Some(chunk) = self.chunk_mut(&chunk_position) else {
            return false;
        };

        chunk.set_block(bx, by, bz, block)
    }
}

fn world_to_local(wx: i32, wy: i32, wz: i32) -> (ChunkPosition, usize, usize, usize) {
    (
        ChunkPosition::new(wx >> CHUNK_SHIFT, wy >> CHUNK_SHIFT, wz >> CHUNK_SHIFT),
        (wx & CHUNK_MASK) as usize,
        (wy & CHUNK_MASK) as usize,
        (wz & CHUNK_MASK) as usize,
    )
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::BlockId;

    #[test]
    fn negative_world_coordinates_use_negative_chunk_and_local_coordinates() {
        let (chunk_position, bx, by, bz) = world_to_local(-1, -16, 31);

        assert_eq!(chunk_position, ChunkPosition::new(-1, -1, 1));
        assert_eq!((bx, by, bz), (15, 0, 15));
    }

    #[test]
    fn roundtrip_block_through_world_api() {
        let mut world = World::new();
        world.insert_chunk(ChunkPosition::new(-1, 0, 0), Chunk::new());
        let block = Block::new(BlockId::new(1));

        assert!(world.set_block(-1, 0, 0, block));
        assert_eq!(world.get_block(-1, 0, 0), Some(&block));
    }

    #[test]
    fn set_block_without_chunk_fails() {
        let mut world = World::new();

        assert!(!world.set_block(0, 0, 0, Block::new(BlockId::new(1))));
        assert!(world.get_block(0, 0, 0).is_none());
    }
}
