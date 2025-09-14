use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq)]
pub enum DomainError {
    #[error("Invalid todo text: {0}")]
    InvalidText(String),
    #[error("Invalid priority: {0}")]
    InvalidPriority(char),
    #[error("Todo already completed")]
    AlreadyCompleted,
    #[error("Todo not found with id: {0}")]
    NotFound(String),
    #[error("Invalid project name: {0}")]
    InvalidProject(String),
    #[error("Invalid context name: {0}")]
    InvalidContext(String),
    #[error("Empty todo list")]
    EmptyTodoList,
}

pub type DomainResult<T> = Result<T, DomainError>;
