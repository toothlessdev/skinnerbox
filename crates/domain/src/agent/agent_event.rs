/// What an agent reports while a turn runs, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum AgentEvent {
    /// The session the turn runs in. For a new session this is its new id.
    Started {
        session_id: String,
    },
    /// A piece of text as it is generated.
    TextDelta(String),
    /// A finished block of text; it replaces the deltas that built it.
    Text(String),
    ToolUse {
        name: String,
        detail: Option<String>,
    },
    ToolResult {
        is_error: bool,
    },
}
