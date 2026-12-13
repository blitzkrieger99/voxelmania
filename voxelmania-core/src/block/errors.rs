use thiserror::Error;

use crate::block::BlockId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RegistryError {
    #[error("the block is already registered under id {0:?}")]
    AlreadyExists(BlockId),

    #[error("no block is registered under id {0:?}")]
    NotFound(BlockId),

    #[error("block with id {0:?} is protected and cannot be modified or removed")]
    ProtectedBlock(BlockId),
}
