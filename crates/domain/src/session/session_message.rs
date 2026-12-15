/// One thing said or done in a session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionMessage {
    pub role: MessageRole,
    pub body: MessageBody,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageRole {
    User,
    Assistant,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MessageBody {
    Text(String),
    ToolUse { name: String },
}
