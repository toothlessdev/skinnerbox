use std::path::PathBuf;

use anyhow::Context as _;
use serde_json::Value;
use skinnerbox_domain::session::{MessageBody, MessageRole, SessionMessage, SessionTranscript};

/// A transcript and how long ago its record was last written.
pub struct TranscriptSnapshot {
    pub transcript: SessionTranscript,
    pub seconds_since_write: u64,
}

/// Reads a Claude Code session record from `~/.claude/projects/*/<session_id>.jsonl`.
pub fn read_session_transcript(session_id: &str) -> anyhow::Result<TranscriptSnapshot> {
    let path = find_session_file(session_id)?;
    let text = std::fs::read_to_string(&path)
        .with_context(|| format!("{} 를 읽지 못했습니다", path.display()))?;
    let seconds_since_write = std::fs::metadata(&path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|modified| modified.elapsed().ok())
        .map_or(0, |elapsed| elapsed.as_secs());

    let mut transcript = SessionTranscript {
        session_id: session_id.to_owned(),
        ..SessionTranscript::default()
    };
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        match serde_json::from_str::<Value>(line) {
            Ok(record) => apply_record(&mut transcript, &record),
            Err(_) => transcript.skipped_lines += 1,
        }
    }
    Ok(TranscriptSnapshot {
        transcript,
        seconds_since_write,
    })
}

fn find_session_file(session_id: &str) -> anyhow::Result<PathBuf> {
    let home = std::env::var_os("HOME").context("HOME 이 설정되어 있지 않습니다")?;
    let projects = PathBuf::from(home).join(".claude").join("projects");
    let file_name = format!("{session_id}.jsonl");
    std::fs::read_dir(&projects)
        .with_context(|| format!("{} 를 열지 못했습니다", projects.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path().join(&file_name))
        .find(|candidate| candidate.is_file())
        .with_context(|| format!("세션 {session_id} 의 기록을 찾지 못했습니다"))
}

fn apply_record(transcript: &mut SessionTranscript, record: &Value) {
    match record["type"].as_str() {
        Some("custom-title") => {
            transcript.title = record["customTitle"].as_str().map(str::to_owned);
        }
        Some("user") => apply_message(transcript, record, MessageRole::User),
        Some("assistant") => apply_message(transcript, record, MessageRole::Assistant),
        _ => {}
    }
}

fn apply_message(transcript: &mut SessionTranscript, record: &Value, role: MessageRole) {
    let is_side_record = [&record["isSidechain"], &record["isMeta"]]
        .iter()
        .any(|flag| flag.as_bool() == Some(true));
    if is_side_record {
        return;
    }
    if transcript.cwd.is_none() {
        transcript.cwd = record["cwd"].as_str().map(str::to_owned);
    }

    let content = &record["message"]["content"];
    if let Some(text) = content.as_str() {
        push_text(transcript, role, text);
        return;
    }
    for block in content.as_array().into_iter().flatten() {
        match block["type"].as_str() {
            Some("text") => push_text(transcript, role, block["text"].as_str().unwrap_or_default()),
            Some("tool_use") => transcript.messages.push(SessionMessage {
                role,
                body: MessageBody::ToolUse {
                    name: block["name"].as_str().unwrap_or("tool").to_owned(),
                },
            }),
            _ => {}
        }
    }
}

/// Text that starts with a tag is a command echo or system note, not something a person wrote.
fn push_text(transcript: &mut SessionTranscript, role: MessageRole, text: &str) {
    let text = text.trim();
    if text.is_empty() || text.starts_with('<') {
        return;
    }
    transcript.messages.push(SessionMessage {
        role,
        body: MessageBody::Text(text.to_owned()),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn transcript_of(lines: &[&str]) -> SessionTranscript {
        let mut transcript = SessionTranscript::default();
        for line in lines {
            let record: Value = serde_json::from_str(line).expect("test line is JSON");
            apply_record(&mut transcript, &record);
        }
        transcript
    }

    #[test]
    fn keeps_spoken_text_and_tool_names() {
        let transcript = transcript_of(&[
            r#"{"type":"user","cwd":"/work","message":{"content":"hello"}}"#,
            r#"{"type":"assistant","message":{"content":[{"type":"thinking"},{"type":"text","text":"hi"},{"type":"tool_use","name":"Bash"}]}}"#,
            r#"{"type":"user","message":{"content":[{"type":"tool_result","content":"ok"}]}}"#,
            r#"{"type":"user","message":{"content":"<command-name>/model</command-name>"}}"#,
            r#"{"type":"user","isMeta":true,"message":{"content":"meta"}}"#,
        ]);
        let bodies: Vec<_> = transcript
            .messages
            .iter()
            .map(|message| message.body.clone())
            .collect();
        assert_eq!(
            bodies,
            vec![
                MessageBody::Text("hello".to_owned()),
                MessageBody::Text("hi".to_owned()),
                MessageBody::ToolUse {
                    name: "Bash".to_owned()
                },
            ]
        );
        assert_eq!(transcript.cwd.as_deref(), Some("/work"));
    }
}
