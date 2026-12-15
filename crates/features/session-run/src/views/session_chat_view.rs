use std::sync::Arc;
use std::time::Duration;

use futures::StreamExt as _;
use futures::channel::mpsc;
use gpui::{
    Context, Entity, EventEmitter, ScrollHandle, SharedString, Subscription, Task, Window, div,
    prelude::*,
};
use skinnerbox_domain::agent::{
    Agent, AgentEffort, AgentError, AgentEvent, AgentModel, AgentRequest, AgentResponse,
};
use skinnerbox_domain::session::{
    MessageBody, MessageRole, SessionActivity, SessionTranscript, TranscriptEntry,
};
use skinnerbox_ui::components::pill::Pill;
use skinnerbox_ui::semantic::{h_flex, header, log, v_flex};
use skinnerbox_ui::theme::{self, Tone};

use super::chat_target::ChatTarget;
use super::composer_view::{ComposerEvent, ComposerView};
use super::live_turn::LiveTurn;
use crate::components::message_row::MessageRow;
use crate::services::read_session_transcript::{TranscriptSnapshot, read_session_transcript};

const RELOAD_INTERVAL: Duration = Duration::from_secs(2);
const VISIBLE_ENTRIES: usize = 60;

pub enum SessionChatEvent {
    /// A new session was started from this view. The caller links it to its task.
    SessionStarted(String),
}

enum TranscriptLoad {
    Empty,
    Loading,
    Ready {
        transcript: SessionTranscript,
        activity: SessionActivity,
    },
    Failed(SharedString),
}

/// One task's conversation with an agent: the session record read live, the running turn
/// streamed as it happens, and a box to send the next prompt.
pub struct SessionChatView {
    agent: Arc<dyn Agent>,
    session_id: Option<String>,
    cwd: Option<String>,
    replaces_session: Option<String>,
    transcript: TranscriptLoad,
    live_turn: Option<LiveTurn>,
    last_response: Option<AgentResponse>,
    failure: Option<SharedString>,
    composer: Entity<ComposerView>,
    scroll_handle: ScrollHandle,
    _reload: Option<Task<()>>,
    _run: Option<Task<()>>,
    _composer_subscription: Subscription,
}

impl EventEmitter<SessionChatEvent> for SessionChatView {}

impl SessionChatView {
    pub fn new(target: ChatTarget, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let ChatTarget {
            agent,
            session_id,
            cwd,
            replaces_session,
        } = target;
        let placeholder = if session_id.is_some() {
            "세션에 이어서 보낼 메시지 (Enter)"
        } else {
            "새 세션을 시작할 메시지 (Enter)"
        };
        let composer = cx.new(|cx| ComposerView::new(placeholder.into(), window, cx));
        let composer_subscription = cx.subscribe(&composer, |this, _, event, cx| {
            let ComposerEvent::Submitted(request) = event;
            this.send(request.clone(), cx);
        });
        let reload = session_id.clone().map(|id| spawn_reload(id, cx));
        Self {
            agent,
            transcript: if session_id.is_some() {
                TranscriptLoad::Loading
            } else {
                TranscriptLoad::Empty
            },
            session_id,
            cwd,
            replaces_session,
            live_turn: None,
            last_response: None,
            failure: None,
            composer,
            scroll_handle: ScrollHandle::new(),
            _reload: reload,
            _run: None,
            _composer_subscription: composer_subscription,
        }
    }

    /// Sends the next turn with this model and effort unless the user changes them.
    pub fn use_agent(&self, model: AgentModel, effort: AgentEffort, cx: &mut Context<Self>) {
        self.composer
            .update(cx, |composer, cx| composer.use_agent(model, effort, cx));
    }

    pub fn session_id(&self) -> Option<&str> {
        self.session_id.as_deref()
    }

    fn apply_snapshot(
        &mut self,
        result: anyhow::Result<TranscriptSnapshot>,
        cx: &mut Context<Self>,
    ) {
        let previous_count = self.message_count();
        self.transcript = match result {
            Ok(snapshot) => {
                if self.cwd.is_none() {
                    self.cwd.clone_from(&snapshot.transcript.cwd);
                }
                TranscriptLoad::Ready {
                    activity: SessionActivity::from_seconds_since_write(
                        snapshot.seconds_since_write,
                    ),
                    transcript: snapshot.transcript,
                }
            }
            Err(error) => TranscriptLoad::Failed(format!("{error:#}").into()),
        };
        if self.message_count() > previous_count {
            self.scroll_handle.scroll_to_bottom();
        }
        cx.notify();
    }

    fn message_count(&self) -> usize {
        match &self.transcript {
            TranscriptLoad::Ready { transcript, .. } => transcript.messages.len(),
            TranscriptLoad::Empty | TranscriptLoad::Loading | TranscriptLoad::Failed(_) => 0,
        }
    }

    fn send(&mut self, request: AgentRequest, cx: &mut Context<Self>) {
        if self.live_turn.is_some() {
            return;
        }
        self.failure = None;
        self.last_response = None;
        self.live_turn = Some(LiveTurn::new(request.prompt.clone()));
        self.sync_composer(cx);
        self.scroll_handle.scroll_to_bottom();

        let request = AgentRequest {
            session_id: self.session_id.clone(),
            cwd: self.cwd.clone(),
            ..request
        };
        let agent = self.agent.clone();
        let (sender, receiver) = mpsc::unbounded();
        let run = cx.background_spawn(async move {
            agent.run(&request, &mut |event| {
                sender.unbounded_send(event).ok();
            })
        });
        self._run = Some(spawn_event_pump(receiver, run, cx));
        cx.notify();
    }

    fn apply_event(&mut self, event: AgentEvent, cx: &mut Context<Self>) {
        if let AgentEvent::Started { session_id } = &event
            && self.session_id.is_none()
        {
            self.session_id = Some(session_id.clone());
            self.transcript = TranscriptLoad::Loading;
            self._reload = Some(spawn_reload(session_id.clone(), cx));
            cx.emit(SessionChatEvent::SessionStarted(session_id.clone()));
        }
        if let Some(turn) = self.live_turn.as_mut() {
            turn.apply(&event);
        }
        self.scroll_handle.scroll_to_bottom();
        cx.notify();
    }

    fn finish_run(&mut self, result: Result<AgentResponse, AgentError>, cx: &mut Context<Self>) {
        match result {
            Ok(response) if response.is_error => {
                self.failure = Some(response.result_text.clone().into());
                self.last_response = Some(response);
            }
            Ok(response) => self.last_response = Some(response),
            Err(error) => self.failure = Some(error.to_string().into()),
        }
        // The record now holds the turn; read it at once so the live copy can go.
        self.live_turn = None;
        self.sync_composer(cx);
        if let Some(session_id) = self.session_id.clone() {
            self._reload = Some(spawn_reload(session_id, cx));
        }
        cx.notify();
    }
}

impl SessionChatView {
    fn new_session_notice(&self) -> SharedString {
        match &self.replaces_session {
            Some(old) => format!(
                "메시지를 보내면 새 Claude 세션을 시작하고, 이 작업에 연결된 세션 {}을 새 세션으로 바꿉니다. 이전 세션의 기록은 그대로 남습니다.",
                old.chars().take(8).collect::<String>()
            )
            .into(),
            None => "이 작업에 연결된 세션이 없습니다. 메시지를 보내면 새 Claude 세션을 시작하고 이 작업에 연결합니다.".into(),
        }
    }

    fn sync_composer(&self, cx: &mut Context<Self>) {
        let is_running = self.live_turn.is_some();
        self.composer
            .update(cx, |composer, cx| composer.set_running(is_running, cx));
    }
}

/// Reads the record now and again every `RELOAD_INTERVAL` until the view is dropped.
fn spawn_reload(session_id: String, cx: &mut Context<SessionChatView>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            let id = session_id.clone();
            let result = cx
                .background_spawn(async move { read_session_transcript(&id) })
                .await;
            let is_dropped = this
                .update(cx, |view, cx| view.apply_snapshot(result, cx))
                .is_err();
            if is_dropped {
                break;
            }
            cx.background_executor().timer(RELOAD_INTERVAL).await;
        }
    })
}

/// Hands each agent event to the view as it arrives, then the turn's result.
fn spawn_event_pump(
    mut receiver: mpsc::UnboundedReceiver<AgentEvent>,
    run: Task<Result<AgentResponse, AgentError>>,
    cx: &mut Context<SessionChatView>,
) -> Task<()> {
    cx.spawn(async move |this, cx| {
        while let Some(event) = receiver.next().await {
            if this
                .update(cx, |view, cx| view.apply_event(event, cx))
                .is_err()
            {
                return;
            }
        }
        let result = run.await;
        this.update(cx, |view, cx| view.finish_run(result, cx)).ok();
    })
}

impl SessionChatView {
    fn render_header(&self) -> gpui::Stateful<gpui::Div> {
        let label = match &self.session_id {
            Some(id) => format!("SESSION · {}", id.chars().take(8).collect::<String>()),
            None => "NEW SESSION".to_owned(),
        };
        let (title, cwd, activity) = match &self.transcript {
            TranscriptLoad::Ready {
                transcript,
                activity,
            } => (
                transcript_title(transcript),
                transcript.cwd.clone().unwrap_or_default(),
                Some(*activity),
            ),
            TranscriptLoad::Empty | TranscriptLoad::Loading | TranscriptLoad::Failed(_) => {
                (String::new(), self.cwd.clone().unwrap_or_default(), None)
            }
        };
        let running = self.live_turn.is_some().then_some(SessionActivity::Active);
        header("session-header")
            .flex_col()
            .items_start()
            .gap_1()
            .child(
                h_flex()
                    .justify_between()
                    .font_family(theme::MONO)
                    .text_xs()
                    .text_color(theme::text_subtle())
                    .child(label)
                    .when_some(running.or(activity), |this, activity| {
                        this.child(activity_pill(activity))
                    }),
            )
            .when(!title.is_empty(), |this| {
                this.child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme::text())
                        .line_clamp(2)
                        .child(title),
                )
            })
            .child(
                div()
                    .truncate()
                    .font_family(theme::MONO)
                    .text_xs()
                    .text_color(theme::text_subtle())
                    .child(cwd),
            )
    }

    fn render_messages(&self) -> gpui::Stateful<gpui::Div> {
        let recorded: Vec<TranscriptEntry> = match &self.transcript {
            TranscriptLoad::Ready { transcript, .. } => transcript.recent_entries(VISIBLE_ENTRIES),
            TranscriptLoad::Empty | TranscriptLoad::Loading | TranscriptLoad::Failed(_) => {
                Vec::new()
            }
        };
        let notice: Option<SharedString> = match &self.transcript {
            TranscriptLoad::Empty => Some(self.new_session_notice()),
            TranscriptLoad::Loading => Some("세션 기록을 불러오는 중입니다".into()),
            TranscriptLoad::Failed(error) => Some(error.clone()),
            TranscriptLoad::Ready { .. } => None,
        };
        let live = self
            .live_turn
            .as_ref()
            .map(LiveTurn::visible_entries)
            .unwrap_or_default();
        log("session-messages", "세션 대화")
            .flex_1()
            .min_h_0()
            .gap_4()
            .py_4()
            .overflow_y_scroll()
            .track_scroll(&self.scroll_handle)
            .children(notice.map(|notice| {
                div()
                    .text_sm()
                    .text_color(theme::text_subtle())
                    .child(notice)
            }))
            .children(
                recorded
                    .into_iter()
                    .enumerate()
                    .map(|(index, entry)| MessageRow::recorded(index, entry)),
            )
            .children(live.into_iter().map(MessageRow::live))
            .when(self.live_turn.is_some(), |this| {
                this.child(h_flex().child(Pill::new("Claude 가 답하는 중", Tone::Running).live()))
            })
            .children(self.last_response.as_ref().map(response_line))
    }

    fn render_composer(&self) -> gpui::Div {
        v_flex()
            .gap_2()
            .pt_3()
            .children(self.failure.clone().map(|error| {
                div()
                    .text_xs()
                    .text_color(theme::tone_color(Tone::Danger))
                    .child(error)
            }))
            .child(self.composer.clone())
    }
}

impl Render for SessionChatView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .min_h_0()
            .child(self.render_header())
            .child(self.render_messages())
            .child(self.render_composer())
    }
}

fn transcript_title(transcript: &SessionTranscript) -> String {
    if let Some(title) = transcript.title.as_ref().filter(|title| !title.is_empty()) {
        return title.clone();
    }
    let first_user_text =
        transcript
            .messages
            .iter()
            .find_map(|message| match (&message.role, &message.body) {
                (MessageRole::User, MessageBody::Text(text)) => {
                    Some(text.chars().take(60).collect())
                }
                _ => None,
            });
    first_user_text.unwrap_or_else(|| "제목 없는 세션".to_owned())
}

fn activity_pill(activity: SessionActivity) -> Pill {
    match activity {
        SessionActivity::Active => Pill::new(activity.label(), Tone::Running).live(),
        SessionActivity::Idle => Pill::new(activity.label(), Tone::Neutral),
    }
}

/// `완료 · 4.2s · $0.0120` under the last turn.
fn response_line(response: &AgentResponse) -> gpui::Div {
    let mut parts = vec![
        if response.is_error {
            "실패"
        } else {
            "완료"
        }
        .to_owned(),
    ];
    if let Some(duration_ms) = response.duration_ms {
        parts.push(format!("{:.1}s", duration_ms as f64 / 1000.));
    }
    if let Some(cost_usd) = response.cost_usd {
        parts.push(format!("${cost_usd:.4}"));
    }
    div()
        .font_family(theme::MONO)
        .text_xs()
        .text_color(theme::text_subtle())
        .child(parts.join(" · "))
}
