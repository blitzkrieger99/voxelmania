use std::collections::HashMap;

use crate::block::{BlockDefinition, BlockId, errors::RegistryError, types::BlockName};

#[derive(Debug)]
pub struct BlockRegistry {
    definitions: Vec<BlockDefinition>, // index = BlockId
    by_name: HashMap<String, BlockId>,
}

impl BlockRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            definitions: Vec::new(),
            by_name: HashMap::new(),
        };
        let air = BlockName::new("core", "air").expect("valid name");
        registry
            .register(BlockDefinition::new(air))
            .expect("AIR registration failed");
        registry
    }

    /// Registers a block definition and assigns it the next free [BlockId].
    ///
    /// # Errors
    ///
    /// - [RegistryError::NameTaken] if a block with the same name already exists
    /// - [RegistryError::Full] if all 65536 ids are in use
    ///
    /// On error the registry is left unchanged.
    pub fn register(&mut self, definition: BlockDefinition) -> Result<BlockId, RegistryError> {
        let key = definition.name().as_str();
        if self.by_name.contains_key(key) {
            return Err(RegistryError::NameTaken(definition.name().clone()));
        }

        let raw = u16::try_from(self.definitions.len()).map_err(|_| RegistryError::Full)?;
        let id = BlockId::new(raw);

        self.by_name.insert(key.to_owned(), id);
        self.definitions.push(definition);
        Ok(id)
    }

    /// It is trying to find the definition of the block using its [BlockId].
    pub fn get(&self, id: BlockId) -> Option<&BlockDefinition> {
        self.definitions.get(id.value() as usize)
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
        self.definitions
            .get_mut(id.value() as usize)
            .ok_or(RegistryError::NotFound(id))
    }

    pub fn id_of(&self, name: &str) -> Option<BlockId> {
        self.by_name.get(name).copied()
    }

    /// Checks whether the structure contains a key with the specified [BlockId]
    pub fn contains(&self, id: BlockId) -> bool {
        (id.value() as usize) < self.definitions.len()
    }

    /// Returns the current number of elements in the storage.
    pub fn len(&self) -> usize {
        self.definitions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.definitions.is_empty()
    }
}

impl Default for BlockRegistry {
    fn default() -> Self {
        Self::new()
    }
}
