//! A task's conversation with an agent: the session record read live, the running turn
//! streamed from `claude -p --output-format stream-json`, and a box to continue it.

mod services;

pub use services::agent_claude_impl::AgentClaudeImpl;
