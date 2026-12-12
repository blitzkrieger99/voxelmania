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

    pub fn get_block(&self, wx: i32, wy: i32, wz: i32) -> Option<&Block> {
        let (cp, bx, by, bz) = Self::locate(wx, wy, wz);
        self.chunk(&cp)?.get(bx, by, bz)
    }

    pub fn set_block(&mut self, x: i32, y: i32, z: i32, block: Block) -> bool {
        let (cp, bx, by, bz) = Self::locate(x, y, z);
        let Some(chunk) = self.chunks.get_mut(&cp) else {
            return false;
        };

        chunk.set(bx, by, bz, block)
    }

    pub fn iter_chunks(&self) -> impl Iterator<Item = (&ChunkPosition, &Chunk)> {
        self.chunks.iter()
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::{Block, BlockId};

    #[test]
    fn negative_coords_land_in_negative_chunk() {
        let (cp, lx, ly, lz) = World::locate(-1, -1, -1);
        assert_eq!(cp, ChunkPosition::new(-1, -1, -1));
        assert_eq!((lx, ly, lz), (15, 15, 15));
    }

    #[test]
    fn positive_edge_coords() {
        let (cp, lx, ly, lz) = World::locate(31, 16, 47);
        assert_eq!(cp, ChunkPosition::new(1, 1, 2));
        assert_eq!((lx, ly, lz), (15, 0, 15));
    }

    #[test]
    fn roundtrip_through_public_api() {
        let mut world = World::new();
        world.insert_chunk(ChunkPosition::new(-1, 0, 0), Chunk::new());
        let stone = Block::new(BlockId::new(1));
        // x = -1 должен попасть в чанк -1, локально 15 — а не в чанк 0 с локальной -1
        assert!(world.set_block(-1, 0, 0, stone));
        assert_eq!(world.get_block(-1, 0, 0), Some(&stone));
    }

    #[test]
    fn set_block_without_chunk_fails() {
        let mut world = World::new();
        assert!(!world.set_block(0, 0, 0, Block::new(BlockId::new(1))));
        assert!(world.get_block(0, 0, 0).is_none());
    }
}
