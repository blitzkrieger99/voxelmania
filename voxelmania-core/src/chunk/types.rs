use crate::chunk::CHUNK_SIZE;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChunkPosition {
    x: i32,
    y: i32,
    z: i32,
}

impl ChunkPosition {
    /// Creates a new chunk position.
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    /// Returns the X coordinate.
    pub const fn x(&self) -> i32 {
        self.x
    }

    /// Returns the Y coordinate.
    pub const fn y(&self) -> i32 {
        self.y
    }

    /// Returns the Z coordinate.
    pub const fn z(&self) -> i32 {
        self.z
    }

    /// Returns the coordinates of the chunks start in world space.
    pub const fn to_world_position(self) -> (i32, i32, i32) {
        (
            self.x * CHUNK_SIZE as i32,
            self.y * CHUNK_SIZE as i32,
            self.z * CHUNK_SIZE as i32,
        )
    }
}
