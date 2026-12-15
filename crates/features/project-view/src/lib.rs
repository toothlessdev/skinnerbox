//! The project list in the left sidebar: each project is a folder with a task graph.

mod components;
mod services;
mod views;

pub use views::project_sidebar_view::{
    PROJECT_SIDEBAR_WIDTH, ProjectSidebarEvent, ProjectSidebarView,
};
