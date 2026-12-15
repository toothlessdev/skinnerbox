use std::sync::Arc;

use skinnerbox_domain::agent::Agent;

/// Who the chat view talks to and where: continue `session_id`, or start a new session in `cwd`.
pub struct ChatTarget {
    pub agent: Arc<dyn Agent>,
    pub session_id: Option<String>,
    pub cwd: Option<String>,
    /// The session linked to the task now, when this chat starts a new one that replaces it.
    pub replaces_session: Option<String>,
}
