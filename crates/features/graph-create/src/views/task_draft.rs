use std::path::PathBuf;

use skinnerbox_domain::agent::{AgentEffort, AgentModel};

/// What the dialog collected. The screen adds the task to the project's graph and opens a
/// new session for it with this model and effort.
#[derive(Clone, Debug)]
pub struct TaskDraft {
    pub project_dir: PathBuf,
    pub title: String,
    pub description: String,
    pub model: AgentModel,
    pub effort: AgentEffort,
}
