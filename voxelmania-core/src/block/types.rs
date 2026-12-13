use std::{fmt, str::FromStr};

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BlockName {
    full: String,
    colon: usize, // ":" position in `full`
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum NameError {
    #[error("block name \"{0}\" must look like \"namespace:name\"")]
    Format(String),

    #[error("{part} \"{value}\" is empty or contains invalid characters (allowed: a-z, 0-9, _)")]
    InvalidPart { part: &'static str, value: String },
}

fn is_valid_part(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_'))
}

impl BlockName {
    pub fn new(namespace: &str, name: &str) -> Result<Self, NameError> {
        if !is_valid_part(namespace) {
            return Err(NameError::InvalidPart {
                part: "namespace",
                value: namespace.to_owned(),
            });
        }
        if !is_valid_part(name) {
            return Err(NameError::InvalidPart {
                part: "name",
                value: name.to_owned(),
            });
        }
        Ok(Self {
            full: format!("{namespace}:{name}"),
            colon: namespace.len(),
        })
    }

    pub fn namespace(&self) -> &str {
        &self.full[..self.colon]
    }

    pub fn name(&self) -> &str {
        &self.full[self.colon + 1..]
    }

    pub fn as_str(&self) -> &str {
        &self.full
    }
}

impl FromStr for BlockName {
    type Err = NameError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (ns, name) = s
            .split_once(':')
            .ok_or_else(|| NameError::Format(s.to_owned()))?;
        Self::new(ns, name)
    }
}

impl fmt::Display for BlockName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.full)
    }
}
