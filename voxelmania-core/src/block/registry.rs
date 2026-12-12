use std::collections::HashMap;

use crate::block::{BlockDefinition, BlockId, registry};

#[derive(Debug, Default)]
pub struct BlockRegistry {
    definitions: HashMap<BlockId, BlockDefinition>,
}

impl BlockRegistry {
    pub fn new() -> Self {
        let mut registry = Self::default();

        registry
            .register(BlockId::AIR, BlockDefinition::new("Air"))
            .expect("AIR registration failed");

        registry
    }

    /// Registers a block by ID in the collection, checking for uniqueness.
    ///
    /// If the ID already exists, it returns an error with the provided block definition `Err(definition)`.
    /// If not, it saves the block and returns success `Ok(())`.
    pub fn register(
        &mut self,
        id: BlockId,
        definition: BlockDefinition,
    ) -> Result<(), BlockDefinition> {
        if self.definitions.contains_key(&id) {
            return Err(definition);
        }

        self.definitions.insert(id, definition);
        Ok(())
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
    pub fn get_mut(&mut self, id: BlockId) -> Option<&mut BlockDefinition> {
        self.definitions.get_mut(&id)
    }

    /// Checks whether the structure contains a key with the specified [BlockId]
    pub fn contains(&self, id: BlockId) -> bool {
        self.definitions.contains_key(&id)
    }

    /// Removes the entry by [BlockId] from the internal collection and returns the deleted value, if any.
    pub fn remove(&mut self, id: BlockId) -> Option<BlockDefinition> {
        self.definitions.remove(&id)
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
