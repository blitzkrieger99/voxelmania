use thiserror::Error;

use crate::block::{
    BlockId,
    types::{BlockName, NameError},
};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RegistryError {
    #[error("a block named \"{0}\" is already registered")]
    NameTaken(BlockName),

    #[error("no more block ids available (limit is 65536)")]
    Full,

    #[error(transparent)]
    InvalidName(#[from] NameError),

    #[error("no block is registered under id {0:?}")]
    NotFound(BlockId),

    #[error("block with id {0:?} is protected and cannot be modified or removed")]
    ProtectedBlock(BlockId),
}
