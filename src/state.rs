use colored::Colorize;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct Todo {
    pub name: String,
    pub completed: bool,
}

#[derive(Default)]
pub struct AppState {
    pub todos: Vec<Todo>,
    pub preview_url: Option<String>,
}

pub type SharedState = Arc<RwLock<AppState>>;

pub fn new_state() -> SharedState {
    Arc::new(RwLock::new(AppState::default()))
}

pub fn render_todos(todos: &[Todo]) {
    if todos.is_empty() {
        return;
    }
    println!();
    println!("{}", "📋 Todos".bold());
    for t in todos {
        let mark = if t.completed {
            "✔".green().to_string()
        } else {
            "·".dimmed().to_string()
        };
        let name = if t.completed {
            t.name.clone().dimmed().strikethrough().to_string()
        } else {
            t.name.clone()
        };
        println!("  {} {}", mark, name);
    }
    println!();
}
