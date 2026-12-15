use serde::{Deserialize, Serialize};

use super::{GraphNodePosition, Progress, TaskGraph, TaskStatus};

/// One task: what it is, how far it got, what it waits on, and the session working on it.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TaskNode {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default)]
    pub status: TaskStatus,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub depends_on: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Where the user left the node on the canvas, in zoom-1 pixels. Laid out automatically when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<GraphNodePosition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub children: Option<TaskGraph>,
}

impl TaskNode {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: String::new(),
            status: TaskStatus::default(),
            depends_on: Vec::new(),
            session_id: None,
            position: None,
            children: None,
        }
    }

    pub fn progress(&self) -> Option<Progress> {
        self.children.as_ref().map(TaskGraph::progress)
    }

    pub fn has_children(&self) -> bool {
        self.children
            .as_ref()
            .is_some_and(|children| !children.nodes.is_empty())
    }
}
