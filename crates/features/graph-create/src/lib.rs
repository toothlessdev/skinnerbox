//! The "새 작업" dialog: pick a project, name the task, choose the agent, open it in chat.

mod views;

pub use views::task_create_view::{TaskCreateEvent, TaskCreateView};
pub use views::task_draft::TaskDraft;
