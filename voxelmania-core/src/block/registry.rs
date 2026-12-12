use std::collections::HashMap;

use crate::block::{BlockDefinition, BlockId};

#[derive(Debug, Default)]
pub struct BlockRegistry {
    definitions: HashMap<BlockId, BlockDefinition>,
}

impl BlockRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, id: BlockId, definition: BlockDefinition) {
        self.definitions.insert(id, definition);
    }

    pub fn get(&self, id: BlockId) -> Option<&BlockDefinition> {
        self.definitions.get(&id)
    }

    pub fn contains(&self, id: BlockId) -> bool {
        self.definitions.contains_key(&id)
    }

    pub fn remove(&mut self, id: BlockId) -> Option<BlockDefinition> {
        self.definitions.remove(&id)
    }

    pub fn len(&self) -> usize {
        self.definitions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.definitions.is_empty()
    }
}
