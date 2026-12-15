use super::agent_effort::AgentEffort;
use super::agent_model::AgentModel;
use super::agent_permission_mode::AgentPermissionMode;

/// One prompt to an agent, in a new session or continuing `session_id`.
#[derive(Clone, Debug, Default)]
pub struct AgentRequest {
    pub prompt: String,
    pub session_id: Option<String>,
    pub cwd: Option<String>,
    pub permission_mode: AgentPermissionMode,
    pub model: AgentModel,
    pub effort: AgentEffort,
}
