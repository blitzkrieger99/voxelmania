#[derive(Debug, Clone)]
pub struct BlockDefinition {
    name: String,
}

impl BlockDefinition {
    pub fn name(&self) -> &str {
        &self.name
    }
}
