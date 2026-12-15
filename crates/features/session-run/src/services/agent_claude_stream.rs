//! Reads the lines `claude -p --output-format stream-json --verbose --include-partial-messages`
//! prints. Each line is one JSON object; the ones the app needs become `AgentEvent`s.

use serde_json::Value;
use skinnerbox_domain::agent::{AgentEvent, AgentResponse};

#[derive(Clone, Debug, PartialEq)]
pub enum StreamItem {
    Event(AgentEvent),
    Finished(AgentResponse),
}

const DETAIL_KEYS: [&str; 5] = ["command", "file_path", "pattern", "url", "description"];
const DETAIL_LENGTH: usize = 80;

pub fn parse_stream_line(line: &str) -> Vec<StreamItem> {
    let Ok(record) = serde_json::from_str::<Value>(line) else {
        return Vec::new();
    };
    // Lines from a sub-agent carry the tool call they belong to; the drawer shows the main turn.
    if !record["parent_tool_use_id"].is_null() {
        return Vec::new();
    }
    match record["type"].as_str() {
        Some("system") => started(&record).into_iter().collect(),
        Some("stream_event") => text_delta(&record).into_iter().collect(),
        Some("assistant") => assistant_blocks(&record),
        Some("user") => tool_results(&record),
        Some("result") => vec![StreamItem::Finished(response(&record))],
        _ if record.get("total_cost_usd").is_some() => {
            vec![StreamItem::Finished(response(&record))]
        }
        _ => Vec::new(),
    }
}

fn started(record: &Value) -> Option<StreamItem> {
    if record["subtype"].as_str() != Some("init") {
        return None;
    }
    let session_id = record["session_id"].as_str()?.to_owned();
    Some(StreamItem::Event(AgentEvent::Started { session_id }))
}

fn text_delta(record: &Value) -> Option<StreamItem> {
    let event = &record["event"];
    let is_text_delta = event["type"].as_str() == Some("content_block_delta")
        && event["delta"]["type"].as_str() == Some("text_delta");
    if !is_text_delta {
        return None;
    }
    let text = event["delta"]["text"].as_str()?.to_owned();
    Some(StreamItem::Event(AgentEvent::TextDelta(text)))
}

fn content_blocks(record: &Value) -> impl Iterator<Item = &Value> {
    record["message"]["content"]
        .as_array()
        .into_iter()
        .flatten()
}

fn assistant_blocks(record: &Value) -> Vec<StreamItem> {
    content_blocks(record)
        .filter_map(|block| match block["type"].as_str() {
            Some("text") => {
                let text = block["text"].as_str()?.to_owned();
                Some(AgentEvent::Text(text))
            }
            Some("tool_use") => Some(AgentEvent::ToolUse {
                name: block["name"].as_str().unwrap_or("tool").to_owned(),
                detail: tool_detail(&block["input"]),
            }),
            _ => None,
        })
        .map(StreamItem::Event)
        .collect()
}

fn tool_results(record: &Value) -> Vec<StreamItem> {
    content_blocks(record)
        .filter(|block| block["type"].as_str() == Some("tool_result"))
        .map(|block| {
            let is_error = block["is_error"].as_bool().unwrap_or_default();
            StreamItem::Event(AgentEvent::ToolResult { is_error })
        })
        .collect()
}

/// The one input field that says what a tool call is about, shortened.
fn tool_detail(input: &Value) -> Option<String> {
    let text = DETAIL_KEYS.iter().find_map(|key| input[key].as_str())?;
    let first_line = text.lines().next().unwrap_or_default();
    Some(first_line.chars().take(DETAIL_LENGTH).collect())
}

fn response(record: &Value) -> AgentResponse {
    AgentResponse {
        session_id: record["session_id"].as_str().map(str::to_owned),
        is_error: record["is_error"].as_bool().unwrap_or_default(),
        result_text: record["result"].as_str().unwrap_or_default().to_owned(),
        duration_ms: record["duration_ms"].as_u64(),
        cost_usd: record["total_cost_usd"].as_f64(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn events(line: &str) -> Vec<StreamItem> {
        parse_stream_line(line)
    }

    #[test]
    fn reads_init_deltas_and_blocks() {
        assert_eq!(
            events(r#"{"type":"system","subtype":"init","session_id":"s1"}"#),
            vec![StreamItem::Event(AgentEvent::Started {
                session_id: "s1".to_owned()
            })]
        );
        assert_eq!(
            events(
                r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"po"}},"parent_tool_use_id":null}"#
            ),
            vec![StreamItem::Event(AgentEvent::TextDelta("po".to_owned()))]
        );
        assert_eq!(
            events(
                r#"{"type":"assistant","message":{"content":[{"type":"text","text":"pong"},{"type":"tool_use","name":"Bash","input":{"command":"ls -la\nmore"}}]}}"#
            ),
            vec![
                StreamItem::Event(AgentEvent::Text("pong".to_owned())),
                StreamItem::Event(AgentEvent::ToolUse {
                    name: "Bash".to_owned(),
                    detail: Some("ls -la".to_owned())
                }),
            ]
        );
    }

    #[test]
    fn reads_the_result_and_skips_sub_agents_and_hooks() {
        let result = events(
            r#"{"type":"result","is_error":false,"result":"pong","duration_ms":1200,"total_cost_usd":0.01,"session_id":"s1"}"#,
        );
        assert_eq!(
            result,
            vec![StreamItem::Finished(AgentResponse {
                session_id: Some("s1".to_owned()),
                is_error: false,
                result_text: "pong".to_owned(),
                duration_ms: Some(1200),
                cost_usd: Some(0.01),
            })]
        );
        assert!(events(r#"{"type":"assistant","parent_tool_use_id":"toolu_1","message":{"content":[{"type":"text","text":"inner"}]}}"#).is_empty());
        assert!(
            events(r#"{"type":"system","subtype":"hook_started","session_id":"s1"}"#).is_empty()
        );
        assert!(events("not json").is_empty());
    }
}
