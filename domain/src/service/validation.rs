use crate::error::{DomainError, DomainResult};

pub fn validate_todo_creation(text: &str) -> DomainResult<()> {
    if text.trim().is_empty() {
        return Err(DomainError::InvalidText(
            "Todo text cannot be empty.".to_string(),
        ));
    }
    if text.len() > 512 {
        return Err(DomainError::InvalidText(
            "Todo text cannot exceed 512 characters.".to_string(),
        ));
    }
    if text.contains('\n') || text.contains('\r') {
        return Err(DomainError::InvalidText(
            "Todo text cannot contain newline characters.".to_string(),
        ));
    }
    Ok(())
}
