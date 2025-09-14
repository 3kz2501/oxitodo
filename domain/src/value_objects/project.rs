use crate::{DomainError, DomainResult};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Project(Arc<str>);

impl Project {
    pub fn new(name: impl Into<String>) -> DomainResult<Self> {
        let name = name.into();
        Self::validate_name(&name)?;
        Ok(Self(name.into()))
    }

    fn validate_name(name: &str) -> DomainResult<()> {
        if name.trim().is_empty() {
            return Err(DomainError::InvalidProject(
                "Project name cannot be empty".to_string(),
            ));
        }
        if name.contains(char::is_whitespace) {
            return Err(DomainError::InvalidProject(
                "Project name cannot contain whitespace".to_string(),
            ));
        }
        if name.len() > 50 {
            return Err(DomainError::InvalidProject(
                "Project name too long".to_string(),
            ));
        }
        Ok(())
    }

    pub fn name(&self) -> &str {
        &self.0
    }
}
