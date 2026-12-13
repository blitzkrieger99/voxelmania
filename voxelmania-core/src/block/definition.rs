use crate::block::types::BlockName;

#[derive(Debug, Clone)]
pub struct BlockDefinition {
    name: BlockName,
}

impl BlockDefinition {
    pub fn new(name: BlockName) -> Self {
        Self { name: name }
    }

    pub fn name(&self) -> &BlockName {
        &self.name
    }
}
