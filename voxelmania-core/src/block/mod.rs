pub mod definition;
pub mod registry;

pub use definition::BlockDefinition;
pub use registry::BlockRegistry;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockId(u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block {
    id: BlockId,
}
