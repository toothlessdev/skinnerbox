use super::{MessageBody, MessageRole, SessionMessage};

/// A Claude session's conversation as the app shows it: what was said and which tools ran.
#[derive(Clone, Debug, Default)]
pub struct SessionTranscript {
    pub session_id: String,
    pub title: Option<String>,
    pub cwd: Option<String>,
    pub messages: Vec<SessionMessage>,
    /// Lines of the record that could not be read and were left out.
    pub skipped_lines: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionActivity {
    Active,
    Idle,
}

impl SessionActivity {
    /// A session counts as active while its record was written in the last two minutes.
    const ACTIVE_WINDOW_SECS: u64 = 120;

    pub fn from_seconds_since_write(seconds: u64) -> Self {
        if seconds < Self::ACTIVE_WINDOW_SECS {
            return Self::Active;
        }
        Self::Idle
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "활성",
            Self::Idle => "대기",
        }
    }
}

/// A line of the conversation as it is shown: text, or a run of tool calls in a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TranscriptEntry {
    Text { role: MessageRole, text: String },
    ToolRun { counts: Vec<(String, usize)> },
}

impl SessionTranscript {
    /// The last `count` entries, oldest first. Tool calls in a row become one entry that
    /// counts each tool, so a long run of `Bash` does not push the conversation away.
    pub fn recent_entries(&self, count: usize) -> Vec<TranscriptEntry> {
        let mut entries: Vec<TranscriptEntry> = Vec::new();
        for message in &self.messages {
            match &message.body {
                MessageBody::ToolUse { name } => append_tool(&mut entries, name),
                MessageBody::Text(text) => entries.push(TranscriptEntry::Text {
                    role: message.role,
                    text: text.clone(),
                }),
            }
        }
        let start = entries.len().saturating_sub(count);
        entries.split_off(start)
    }
}

/// Adds one call of `name` to the run of tool calls at the end, or starts a run.
pub fn append_tool(entries: &mut Vec<TranscriptEntry>, name: &str) {
    let Some(TranscriptEntry::ToolRun { counts }) = entries.last_mut() else {
        entries.push(TranscriptEntry::ToolRun {
            counts: vec![(name.to_owned(), 1)],
        });
        return;
    };
    match counts.iter_mut().find(|(tool, _)| tool == name) {
        Some((_, count)) => *count += 1,
        None => counts.push((name.to_owned(), 1)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(role: MessageRole, body: MessageBody) -> SessionMessage {
        SessionMessage { role, body }
    }

    fn tool(name: &str) -> SessionMessage {
        message(
            MessageRole::Assistant,
            MessageBody::ToolUse {
                name: name.to_owned(),
            },
        )
    }

    #[test]
    fn tool_calls_in_a_row_become_one_entry() {
        let transcript = SessionTranscript {
            messages: vec![
                message(MessageRole::User, MessageBody::Text("go".to_owned())),
                tool("Bash"),
                tool("Edit"),
                tool("Bash"),
                message(MessageRole::Assistant, MessageBody::Text("done".to_owned())),
            ],
            ..SessionTranscript::default()
        };
        let entries = transcript.recent_entries(2);
        assert_eq!(
            entries,
            vec![
                TranscriptEntry::ToolRun {
                    counts: vec![("Bash".to_owned(), 2), ("Edit".to_owned(), 1)],
                },
                TranscriptEntry::Text {
                    role: MessageRole::Assistant,
                    text: "done".to_owned(),
                },
            ]
        );
    }
}
