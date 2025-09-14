use crate::{Context, Priority, Project, TodoId};
use crate::{DomainError, DomainResult};
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq)]
pub enum TodoStatus {
    Pending,
    Completed(DateTime<Utc>),
}

impl TodoStatus {
    pub fn is_completed(&self) -> bool {
        matches!(self, TodoStatus::Completed(_))
    }
    pub fn is_pending(&self) -> bool {
        matches!(self, TodoStatus::Pending)
    }
    pub fn completion_date(&self) -> Option<DateTime<Utc>> {
        match self {
            TodoStatus::Pending => None,
            TodoStatus::Completed(date) => Some(*date),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TodoContent {
    pub text: String,
    pub description: String,
    pub projects: Vec<Project>,
    pub contexts: Vec<Context>,
    pub creation_date: DateTime<Utc>,
    pub metadata: HashMap<String, String>,
}

impl TodoContent {
    fn new(text: String) -> DomainResult<Self> {
        Ok(Self {
            text,
            description: String::new(),
            projects: Vec::new(),
            contexts: Vec::new(),
            creation_date: Utc::now(),
            metadata: HashMap::new(),
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Todo {
    id: TodoId,
    status: TodoStatus,
    priority: Option<Priority>,
    content: Arc<TodoContent>,
    display_cache: Option<Arc<str>>,
}

impl Todo {
    pub fn create(id: TodoId, text: impl Into<String>) -> DomainResult<Self> {
        let text = text.into();
        Self::validate_text(&text)?;

        let content = TodoContent::new(text.to_owned())?;
        Ok(Self {
            id,
            status: TodoStatus::Pending,
            priority: None,
            content: Arc::new(content),
            display_cache: None,
        })
    }

    fn validate_text(text: &str) -> DomainResult<()> {
        if text.trim().is_empty() {
            return Err(DomainError::InvalidText(
                "Todo text cannot be empty".to_string(),
            ));
        }
        if text.len() > 512 {
            return Err(DomainError::InvalidText("Todo text too long".to_string()));
        }
        Ok(())
    }

    pub fn with_priority(self, priority: Priority) -> Self {
        Self {
            priority: Some(priority),
            display_cache: None,
            ..self
        }
    }

    pub fn without_priority(self) -> Self {
        Self {
            priority: None,
            display_cache: None,
            ..self
        }
    }

    pub fn complete(self) -> DomainResult<Self> {
        match self.status {
            TodoStatus::Pending => Ok(Self {
                status: TodoStatus::Completed(Utc::now()),
                display_cache: None,
                ..self
            }),
            TodoStatus::Completed(_) => Err(DomainError::AlreadyCompleted),
        }
    }

    pub fn uncomplete(self) -> Self {
        Self {
            status: TodoStatus::Pending,
            display_cache: None,
            ..self
        }
    }

    pub fn with_text(self, new_text: impl Into<String>) -> DomainResult<Self> {
        let new_text = new_text.into();
        Self::validate_text(&new_text)?;

        let new_content = TodoContent {
            text: new_text.to_owned(),
            ..(*self.content).clone()
        };

        Ok(Self {
            content: Arc::new(new_content),
            display_cache: None,
            ..self
        })
    }

    pub fn with_description(self, description: impl Into<String>) -> Self {
        let new_content = TodoContent {
            description: description.into(),
            ..(*self.content).clone()
        };

        Self {
            content: Arc::new(new_content),
            display_cache: None,
            ..self
        }
    }

    pub fn add_project(self, project: Project) -> Self {
        let mut new_projects = self.content.projects.clone();
        if !new_projects.contains(&project) {
            new_projects.push(project);
        }

        let new_content = TodoContent {
            projects: new_projects,
            ..(*self.content).clone()
        };

        Self {
            content: Arc::new(new_content),
            display_cache: None,
            ..self
        }
    }

    pub fn remove_project(self, project: &Project) -> Self {
        let new_projects: Vec<Project> = self
            .content
            .projects
            .iter()
            .filter(|p| *p != project)
            .cloned()
            .collect();

        let new_content = TodoContent {
            projects: new_projects,
            ..(*self.content).clone()
        };

        Self {
            content: Arc::new(new_content),
            display_cache: None,
            ..self
        }
    }

    pub fn add_context(self, context: Context) -> Self {
        let mut new_contexts = self.content.contexts.clone();
        if !new_contexts.contains(&context) {
            new_contexts.push(context);
        }

        let new_content = TodoContent {
            contexts: new_contexts,
            ..(*self.content).clone()
        };

        Self {
            content: Arc::new(new_content),
            display_cache: None,
            ..self
        }
    }

    pub fn remove_context(self, context: &Context) -> Self {
        let new_contexts: Vec<Context> = self
            .content
            .contexts
            .iter()
            .filter(|c| *c != context)
            .cloned()
            .collect();

        let new_content = TodoContent {
            contexts: new_contexts,
            ..(*self.content).clone()
        };

        Self {
            content: Arc::new(new_content),
            display_cache: None,
            ..self
        }
    }

    pub fn set_metadata(self, key: impl Into<String>, value: impl Into<String>) -> Self {
        let mut new_metadata = self.content.metadata.clone();
        new_metadata.insert(key.into(), value.into());

        let new_content = TodoContent {
            metadata: new_metadata,
            ..(*self.content).clone()
        };

        Self {
            content: Arc::new(new_content),
            display_cache: None,
            ..self
        }
    }

    // Getters
    pub fn id(&self) -> &TodoId {
        &self.id
    }
    pub fn status(&self) -> &TodoStatus {
        &self.status
    }
    pub fn priority(&self) -> Option<Priority> {
        self.priority
    }
    pub fn text(&self) -> &str {
        &self.content.text
    }
    pub fn description(&self) -> &str {
        &self.content.description
    }
    pub fn projects(&self) -> &[Project] {
        &self.content.projects
    }
    pub fn contexts(&self) -> &[Context] {
        &self.content.contexts
    }
    pub fn creation_date(&self) -> DateTime<Utc> {
        self.content.creation_date
    }
    pub fn metadata(&self) -> &HashMap<String, String> {
        &self.content.metadata
    }
    pub fn is_completed(&self) -> bool {
        self.status.is_completed()
    }
    pub fn completion_date(&self) -> Option<DateTime<Utc>> {
        self.status.completion_date()
    }

    // Display representation
    pub fn display_text(&mut self) -> &str {
        if self.display_cache.is_none() {
            let display = self.format_for_display();
            self.display_cache = Some(display.into());
        }
        self.display_cache.as_deref().unwrap()
    }
    fn format_for_display(&self) -> String {
        let status = if self.is_completed() { "x" } else { "" };
        let priority_str = self
            .priority
            .map(|p| format!("({}) ", p.to_char()))
            .unwrap_or_default();
        let creation_str = if !status.is_empty() {
            ""
        } else {
            &format!("{} ", self.creation_date().format("%Y-%m-%d"))
        };

        let mut line = format!(
            "{} {}{}{}",
            status, priority_str, creation_str, self.content.text
        );

        // add projects and contexts
        for project in &self.content.projects {
            line.push_str(&format!(" +{}", project.name()));
        }
        for context in &self.content.contexts {
            line.push_str(&format!(" @{}", context.name()));
        }
        line
    }

    pub fn has_project(&self, project: &Project) -> bool {
        self.content.projects.contains(project)
    }
    pub fn has_context(&self, context: &Context) -> bool {
        self.content.contexts.contains(context)
    }
    pub fn matches_text(&self, query: &str) -> bool {
        self.content
            .text
            .to_lowercase()
            .contains(&query.to_lowercase())
    }
}
