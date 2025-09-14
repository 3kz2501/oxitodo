mod entities;
mod error;
mod service;
mod utils;
mod value_objects;

pub use entities::todo::{Todo, TodoContent, TodoStatus};
pub use error::{DomainError, DomainResult};
pub use service::analyzer::{
    TodoAnalysisResult, analyze_todos, find_overdue_todos, get_productivity_score,
};
pub use service::validation::validate_todo_creation;
pub use utils::Pipe;
pub use value_objects::{Context, Priority, Project, TodoId};
