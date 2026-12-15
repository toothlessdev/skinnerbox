//! A task's conversation with an agent: the session record read live, the running turn
//! streamed from `claude -p --output-format stream-json`, and a box to continue it.

pub mod components;
mod services;
pub mod views;

pub use services::agent_claude_impl::AgentClaudeImpl;
pub use views::chat_target::ChatTarget;
pub use views::session_chat_view::{SessionChatEvent, SessionChatView};
