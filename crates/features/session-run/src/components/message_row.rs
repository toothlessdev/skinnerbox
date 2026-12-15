use gpui::{
    App, ClipboardItem, Div, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
    relative, rems,
};
use skinnerbox_domain::session::{MessageRole, TranscriptEntry};
use skinnerbox_ui::components::icon::{Icon, IconName};
use skinnerbox_ui::markdown::MarkdownText;
use skinnerbox_ui::semantic::{h_flex, v_flex};
use skinnerbox_ui::theme;

/// One part of the conversation: the user's words in a bubble on the right, a run of tool
/// calls as a quiet ruled line, and Claude's words as plain text with a copy button.
#[derive(IntoElement)]
pub struct MessageRow {
    entry: TranscriptEntry,
    /// The row's place in the recorded conversation. Live rows are still being written and
    /// get no copy button.
    recorded_index: Option<usize>,
}

impl MessageRow {
    pub fn recorded(index: usize, entry: TranscriptEntry) -> Self {
        Self {
            entry,
            recorded_index: Some(index),
        }
    }

    pub fn live(entry: TranscriptEntry) -> Self {
        Self {
            entry,
            recorded_index: None,
        }
    }
}

impl RenderOnce for MessageRow {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        match self.entry {
            TranscriptEntry::ToolRun { counts } => render_tool_run(&counts),
            TranscriptEntry::Text {
                role: MessageRole::User,
                text,
            } => render_user_text(text),
            TranscriptEntry::Text {
                role: MessageRole::Assistant,
                text,
            } => render_assistant_text(text, self.recorded_index),
        }
    }
}

fn render_user_text(text: String) -> Div {
    h_flex().justify_end().pt_2().child(
        div()
            .max_w(relative(0.85))
            .px_4()
            .py_2p5()
            .border_1()
            .border_color(theme::border())
            .rounded(px(18.))
            .bg(theme::surface_muted())
            .text_sm()
            .text_color(theme::text())
            .child(text),
    )
}

fn render_tool_run(counts: &[(String, usize)]) -> Div {
    h_flex()
        .gap_1p5()
        .pb_2()
        .border_b_1()
        .border_color(theme::border())
        .text_sm()
        .text_color(theme::text_muted())
        .child("도구 사용")
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(theme::text_subtle())
                .child(tool_run_label(counts)),
        )
}

fn render_assistant_text(text: String, recorded_index: Option<usize>) -> Div {
    let copied = SharedString::from(text.clone());
    v_flex()
        .min_w_0()
        .gap_1()
        .child(MarkdownText::new(text))
        .children(recorded_index.map(|index| CopyButton {
            index,
            text: copied,
        }))
}

/// Copies one reply as markdown.
#[derive(IntoElement)]
struct CopyButton {
    index: usize,
    text: SharedString,
}

impl RenderOnce for CopyButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let copied = self.text;
        h_flex()
            .id(("copy-message", self.index))
            .role(gpui::Role::Button)
            .aria_label("복사")
            .justify_center()
            .size_7()
            .rounded_md()
            .cursor_pointer()
            .hover(|style| style.bg(theme::ring()))
            .on_click(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(copied.to_string()));
            })
            .child(
                Icon::new(IconName::Copy)
                    .size(rems(0.95))
                    .color(theme::text_subtle()),
            )
    }
}

fn tool_run_label(counts: &[(String, usize)]) -> String {
    let tools: Vec<String> = counts
        .iter()
        .map(|(name, count)| match count {
            1 => name.clone(),
            _ => format!("{name} ×{count}"),
        })
        .collect();
    tools.join(" · ")
}
