pub mod definition;
pub mod errors;
pub mod registry;
pub mod types;

pub use definition::BlockDefinition;
pub use registry::BlockRegistry;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockId(u16);
impl BlockId {
    pub const AIR: Self = Self(0);
    pub const fn new(id: u16) -> Self {
        Self(id)
    }

    pub const fn value(&self) -> u16 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block {
    id: BlockId,
}

impl Block {
    pub const fn new(id: BlockId) -> Self {
        Self { id }
    }

    pub const fn id(&self) -> BlockId {
        self.id
    }
}
