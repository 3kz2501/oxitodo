use crate::{Context, Priority, Project, Todo};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct TodoAnalysisResult {
    pub total_count: usize,
    pub completed_count: usize,
    pub pending_count: usize,
    pub completion_rate: f32,
    pub projects: Vec<Project>,
    pub contexts: Vec<Context>,
    pub priority_distribution: HashMap<Priority, usize>,
}

pub fn analyze_todos(todos: &[Todo]) -> TodoAnalysisResult {
    let total_count = todos.len();
    let completed_count = todos.iter().filter(|t| t.is_completed()).count();
    let pending_count = total_count - completed_count;
    let completion_rate = if total_count > 0 {
        (completed_count as f32 / total_count as f32) * 100.0
    } else {
        0.0
    };

    let mut all_projects = Vec::new();
    let mut all_contexts = Vec::new();
    let mut priority_distribution = HashMap::new();
    for todo in todos {
        if let Some(priority) = todo.priority() {
            *priority_distribution.entry(priority.clone()).or_insert(0) += 1;
        }
        for project in todo.projects() {
            if !all_projects.contains(project) {
                all_projects.push(project.clone());
            }
        }
        for context in todo.contexts() {
            if !all_contexts.contains(context) {
                all_contexts.push(context.clone());
            }
        }
    }

    TodoAnalysisResult {
        total_count,
        completed_count,
        pending_count,
        completion_rate,
        projects: all_projects,
        contexts: all_contexts,
        priority_distribution,
    }
}

pub fn find_overdue_todos(todos: &[Todo], days_overdue: i64) -> Vec<&Todo> {
    use chrono::{Duration, Utc};
    let threshold_date = Utc::now() - Duration::days(days_overdue);
    todos
        .iter()
        .filter(|t| !t.is_completed() && t.creation_date() < threshold_date)
        .collect()
}

pub fn get_productivity_score(todos: &[Todo]) -> f32 {
    if todos.is_empty() {
        return 0.0;
    }
    let total_score: f32 = todos
        .iter()
        .map(|t| {
            let completion_score = if t.is_completed() { 1.0 } else { 0.0 };
            let priority_score = match t.priority() {
                Some(Priority::A) => 3.0,
                Some(Priority::B) => 2.0,
                Some(Priority::C) => 1.0,
                _ => 0.5,
            };
            completion_score * priority_score
        })
        .sum();
    total_score / todos.len() as f32
}
