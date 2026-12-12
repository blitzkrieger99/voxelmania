#[derive(Debug, Clone)]
pub struct BlockDefinition {
    name: String,
}

impl BlockDefinition {
    /// Creates a new block definition.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), }
    }

    /// Returns the block name.
    pub fn name(&self) -> &str {
        &self.name
    }
}
