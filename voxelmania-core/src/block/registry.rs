use std::collections::{HashMap, hash_map::Entry};

use crate::block::{BlockDefinition, BlockId, errors::RegistryError};

#[derive(Debug)]
pub struct BlockRegistry {
    definitions: HashMap<BlockId, BlockDefinition>,
}

impl BlockRegistry {
    pub fn new() -> Self {
        let mut definitions = HashMap::new();
        definitions.insert(BlockId::AIR, BlockDefinition::new("air"));
        Self { definitions }
    }

    /// Registers a block definition under the given [BlockId].
    /// 
    /// # Errors
    /// 
    /// Returns [RegistryError::AlreadyExists] if `id` is already registered.
    /// The existing definition is left unchanged and `definition` is dropped.
    pub fn register(
        &mut self,
        id: BlockId,
        definition: BlockDefinition,
    ) -> Result<(), RegistryError> {
        match self.definitions.entry(id) {
            Entry::Occupied(_) => Err(RegistryError::AlreadyExists(id)),
            Entry::Vacant(slot) => {
                slot.insert(definition);
                Ok(())
            }
        }
    }

    /// It is trying to find the definition of the block using its [BlockId].
    pub fn get(&self, id: BlockId) -> Option<&BlockDefinition> {
        self.definitions.get(&id)
    }

    /// # Warning
    ///
    /// This function is experimental and is currently under review. Its use is not recommended.
    #[deprecated(
        note = "This function is experimental and is currently under review. Its use is not recommended."
    )]
    pub fn get_mut(&mut self, id: BlockId) -> Result<&mut BlockDefinition, RegistryError> {
        if id == BlockId::AIR {
            return Err(RegistryError::ProtectedBlock(id));
        }
        self.definitions.get_mut(&id).ok_or(RegistryError::NotFound(id))
    }

    /// Checks whether the structure contains a key with the specified [BlockId]
    pub fn contains(&self, id: BlockId) -> bool {
        self.definitions.contains_key(&id)
    }

    /// Removes the block definition by [BlockId] and returns it.
    ///
    /// # Errors
    ///
    /// - [RegistryError::ProtectedBlock] if `id` is [BlockId::AIR]
    /// - [RegistryError::NotFound] if no block is registered under `id`
    pub fn remove(&mut self, id: BlockId) -> Result<BlockDefinition, RegistryError> {
        if id == BlockId::AIR {
            return Err(RegistryError::ProtectedBlock(id));
        }
        self.definitions.remove(&id).ok_or(RegistryError::NotFound(id))
    }

    /// Returns the current number of elements in the storage.
    pub fn len(&self) -> usize {
        self.definitions.len()
    }

    /// Checks whether the storage is empty.
    pub fn is_empty(&self) -> bool {
        self.definitions.is_empty()
    }
}

impl Default for BlockRegistry {
    fn default() -> Self {
        Self::new()
    }
}
