use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Stdio};

use skinnerbox_domain::agent::{Agent, AgentError, AgentEvent, AgentRequest, AgentResponse};

use super::agent_claude_stream::{StreamItem, parse_stream_line};

/// `Agent` backed by the Claude Code CLI in print mode:
/// `claude -p [--resume <id>] --output-format stream-json --verbose --include-partial-messages -- <prompt>`.
///
/// The turn is written to the session record like any other, so the conversation can be
/// continued here, in a terminal or in the desktop app. Print mode cannot ask for
/// permission, so tools that need approval under the request's permission mode are refused.
pub struct AgentClaudeImpl {
    program: String,
}

impl AgentClaudeImpl {
    pub fn new() -> Self {
        Self {
            program: "claude".to_owned(),
        }
    }

    fn command(&self, request: &AgentRequest) -> Command {
        let mut command = Command::new(&self.program);
        command.args([
            "-p",
            "--output-format",
            "stream-json",
            "--verbose",
            "--include-partial-messages",
        ]);
        command.args(agent_settings_args(request));
        if let Some(session_id) = &request.session_id {
            command.args(["--resume", session_id]);
        }
        command
            .arg("--")
            .arg(&request.prompt)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(cwd) = &request.cwd {
            command.current_dir(cwd);
        }
        command
    }
}

impl Default for AgentClaudeImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl Agent for AgentClaudeImpl {
    fn run(
        &self,
        request: &AgentRequest,
        on_event: &mut dyn FnMut(AgentEvent),
    ) -> Result<AgentResponse, AgentError> {
        let mut child = self.command(request).spawn().map_err(|error| {
            AgentError(format!(
                "claude 를 실행하지 못했습니다. PATH 에 claude CLI 가 있는지 확인하세요: {error}"
            ))
        })?;

        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| AgentError("claude 의 출력을 열지 못했습니다".to_owned()))?;

        let mut response = None;
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            for item in parse_stream_line(&line) {
                match item {
                    StreamItem::Event(event) => on_event(event),
                    StreamItem::Finished(finished) => response = Some(finished),
                }
            }
        }

        let mut stderr = String::new();
        if let Some(mut pipe) = child.stderr.take() {
            pipe.read_to_string(&mut stderr).ok();
        }
        let status = child
            .wait()
            .map_err(|error| AgentError(format!("claude 를 기다리지 못했습니다: {error}")))?;
        response.ok_or_else(|| {
            AgentError(format!(
                "claude 가 결과 없이 끝났습니다({status}): {}",
                stderr.trim()
            ))
        })
    }
}

/// `--permission-mode`, and `--model` and `--effort` when the request names them.
fn agent_settings_args(request: &AgentRequest) -> Vec<&'static str> {
    let mut args = vec!["--permission-mode", request.permission_mode.cli_value()];
    if let Some(model) = request.model.cli_value() {
        args.extend(["--model", model]);
    }
    if let Some(effort) = request.effort.cli_value() {
        args.extend(["--effort", effort]);
    }
    args
}

#[cfg(test)]
mod tests {
    use skinnerbox_domain::agent::{AgentEffort, AgentModel, AgentPermissionMode, AgentRequest};

    use super::agent_settings_args;

    #[test]
    fn default_request_passes_only_the_permission_mode() {
        let request = AgentRequest::default();

        assert_eq!(
            agent_settings_args(&request),
            ["--permission-mode", "manual"]
        );
    }

    #[test]
    fn chosen_model_and_effort_become_flags() {
        let request = AgentRequest {
            permission_mode: AgentPermissionMode::AcceptEdits,
            model: AgentModel::Sonnet,
            effort: AgentEffort::ExtraHigh,
            ..AgentRequest::default()
        };

        assert_eq!(
            agent_settings_args(&request),
            [
                "--permission-mode",
                "acceptEdits",
                "--model",
                "sonnet",
                "--effort",
                "xhigh"
            ]
        );
    }
}
