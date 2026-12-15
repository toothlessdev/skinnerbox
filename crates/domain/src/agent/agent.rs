use super::{AgentError, AgentEvent, AgentRequest, AgentResponse};

/// The port the app talks to an AI coding agent through. Implementations live in feature
/// crates (`AgentClaudeImpl` runs the Claude Code CLI); the domain only says what a turn is.
pub trait Agent: Send + Sync {
    /// Runs one turn, reporting each event as it happens. Blocks until the turn ends,
    /// so callers run it off the UI thread.
    fn run(
        &self,
        request: &AgentRequest,
        on_event: &mut dyn FnMut(AgentEvent),
    ) -> Result<AgentResponse, AgentError>;
}
