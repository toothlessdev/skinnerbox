use skinnerbox_domain::agent::AgentEvent;
use skinnerbox_domain::session::{MessageRole, TranscriptEntry, append_tool};

/// The turn that is running now, built from agent events until the session record has it.
pub struct LiveTurn {
    pub prompt: String,
    pub entries: Vec<TranscriptEntry>,
    /// Text of the block being generated, before its finished `Text` event arrives.
    pub streaming_text: String,
}

impl LiveTurn {
    pub fn new(prompt: String) -> Self {
        Self {
            prompt,
            entries: Vec::new(),
            streaming_text: String::new(),
        }
    }

    pub fn apply(&mut self, event: &AgentEvent) {
        match event {
            AgentEvent::TextDelta(delta) => self.streaming_text.push_str(delta),
            AgentEvent::Text(text) => {
                self.streaming_text.clear();
                self.entries.push(TranscriptEntry::Text {
                    role: MessageRole::Assistant,
                    text: text.clone(),
                });
            }
            AgentEvent::ToolUse { name, .. } => append_tool(&mut self.entries, name),
            AgentEvent::Started { .. } | AgentEvent::ToolResult { .. } => {}
        }
    }

    /// The prompt, what came back so far, and the block being generated, in order.
    pub fn visible_entries(&self) -> Vec<TranscriptEntry> {
        let prompt = TranscriptEntry::Text {
            role: MessageRole::User,
            text: self.prompt.clone(),
        };
        let streaming = (!self.streaming_text.is_empty()).then(|| TranscriptEntry::Text {
            role: MessageRole::Assistant,
            text: format!("{}▍", self.streaming_text),
        });
        std::iter::once(prompt)
            .chain(self.entries.iter().cloned())
            .chain(streaming)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deltas_are_replaced_by_the_finished_block() {
        let mut turn = LiveTurn::new("hi".to_owned());
        turn.apply(&AgentEvent::TextDelta("po".to_owned()));
        assert_eq!(turn.visible_entries().len(), 2);
        turn.apply(&AgentEvent::Text("pong".to_owned()));
        turn.apply(&AgentEvent::ToolUse {
            name: "Bash".to_owned(),
            detail: None,
        });
        turn.apply(&AgentEvent::ToolUse {
            name: "Bash".to_owned(),
            detail: None,
        });
        let entries = turn.visible_entries();
        assert_eq!(entries.len(), 3);
        assert_eq!(
            entries[2],
            TranscriptEntry::ToolRun {
                counts: vec![("Bash".to_owned(), 2)]
            }
        );
    }
}
