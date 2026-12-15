use gpui::{
    App, ClickEvent, Div, IntoElement, MouseButton, RenderOnce, SharedString, Stateful, Window,
    div, prelude::*, px, rems,
};
use skinnerbox_domain::graph::{Progress, TaskNode};
use skinnerbox_ui::components::icon::{Icon, IconName};
use skinnerbox_ui::components::status_icon::StatusIcon;
use skinnerbox_ui::semantic::{article, footer, h_flex, heading, paragraph, v_flex};
use skinnerbox_ui::theme;

use super::status_tone::status_tone;

/// Card size at zoom 1, in rems. The canvas uses the same numbers to place edges.
pub const CARD_WIDTH_REMS: f32 = 17.5;
pub const CARD_HEIGHT_REMS: f32 = 10.25;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A task on the canvas: status and title, two lines of description, and a footer with
/// sub-task progress and a button that starts a new agent session for the task.
#[derive(IntoElement)]
pub struct TaskNodeCard {
    node: TaskNode,
    is_selected: bool,
    is_expanded: bool,
    on_new_session: Option<ClickHandler>,
    on_toggle_children: Option<ClickHandler>,
}

impl TaskNodeCard {
    pub fn new(node: TaskNode) -> Self {
        Self {
            node,
            is_selected: false,
            is_expanded: false,
            on_new_session: None,
            on_toggle_children: None,
        }
    }

    pub fn selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    /// Whether the sub-task list is unfolded under the card.
    pub fn expanded(mut self, is_expanded: bool) -> Self {
        self.is_expanded = is_expanded;
        self
    }

    pub fn on_toggle_children(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_children = Some(Box::new(handler));
        self
    }

    pub fn on_new_session(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_new_session = Some(Box::new(handler));
        self
    }

    fn render_title(&self) -> Stateful<Div> {
        let tone = status_tone(self.node.status);
        heading("card-title")
            .flex()
            .items_center()
            .gap_2()
            .min_w_0()
            .text_sm()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(theme::text())
            .child(StatusIcon::new(tone).size(rems(0.95)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(self.node.title.clone()),
            )
            .when(self.node.session_id.is_some(), |this| {
                this.child(SessionMark)
            })
    }

    fn render_body(&self) -> Div {
        v_flex()
            .flex_1()
            .gap(rems(0.5))
            .min_h_0()
            .px(rems(0.875))
            .pt(rems(0.875))
            .child(self.render_title())
            .child(
                paragraph("card-description")
                    .line_clamp(3)
                    .text_xs()
                    .line_height(rems(1.125))
                    .text_color(theme::text_muted())
                    .child(self.node.description.clone()),
            )
    }

    fn render_footer(self) -> Stateful<Div> {
        let progress = self.node.progress();
        footer("card-footer")
            .flex_shrink_0()
            .gap_3()
            .h(rems(2.25))
            .pl(rems(0.875))
            .pr(rems(0.375))
            .border_t_1()
            .border_color(theme::border())
            .bg(theme::surface_muted())
            .text_xs()
            .text_color(theme::text_muted())
            .child(self.node.status.label())
            .when_some(progress, |this, progress| {
                this.child(ProgressLabel { progress })
            })
            .child(div().flex_1())
            .when_some(
                self.on_toggle_children.filter(|_| self.node.has_children()),
                |this, handler| {
                    this.child(ChildrenToggle {
                        is_expanded: self.is_expanded,
                        on_click: handler,
                    })
                },
            )
            .when_some(self.on_new_session, |this, handler| {
                this.child(NewSessionButton { on_click: handler })
            })
    }
}

impl RenderOnce for TaskNodeCard {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (ring_background, ring_border) = if self.is_selected {
            (theme::accent_ring(), theme::accent())
        } else {
            (theme::ring(), theme::ring_border())
        };
        let body = self.render_body();
        let card = article("task-card", self.node.title.clone())
            .size_full()
            .border_1()
            .border_color(theme::border())
            .rounded(rems(0.7))
            .overflow_hidden()
            .bg(theme::surface())
            .child(body)
            .child(self.render_footer());

        // The outer ring is decoration: a second, softer border around the card.
        div()
            .w(rems(CARD_WIDTH_REMS))
            .h(rems(CARD_HEIGHT_REMS))
            .p(px(3.))
            .border_1()
            .border_color(ring_border)
            .rounded(rems(0.95))
            .bg(ring_background)
            .child(card)
    }
}

/// The dot beside the title that says an agent session is linked.
#[derive(IntoElement)]
struct SessionMark;

impl RenderOnce for SessionMark {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id("session-mark")
            .aria_label("세션 연결됨")
            .flex_shrink_0()
            .size(rems(0.5))
            .rounded_full()
            .bg(theme::accent())
    }
}

#[derive(IntoElement)]
struct ProgressLabel {
    progress: Progress,
}

impl RenderOnce for ProgressLabel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let label: SharedString = format!("{}/{}", self.progress.done, self.progress.total).into();
        h_flex()
            .gap_1()
            .child(
                Icon::new(IconName::Layers)
                    .size(rems(0.8))
                    .color(theme::text_subtle()),
            )
            .child(label)
    }
}

/// "하위 ⌄": unfolds the sub-tasks under the card. Double-clicking the card still opens
/// the sub-graph.
#[derive(IntoElement)]
struct ChildrenToggle {
    is_expanded: bool,
    on_click: ClickHandler,
}

impl RenderOnce for ChildrenToggle {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (chevron, label) = if self.is_expanded {
            (IconName::ChevronDown, "하위 작업 접기")
        } else {
            (IconName::ChevronRight, "하위 작업 펼치기")
        };
        h_flex()
            .id("children-toggle")
            .role(gpui::Role::Button)
            .aria_label(label)
            .gap_0p5()
            .h(rems(1.625))
            .px(rems(0.375))
            .rounded_md()
            .text_color(theme::text_muted())
            .cursor_pointer()
            .when(self.is_expanded, |this| this.bg(theme::ring()))
            .hover(|style| style.bg(theme::ring()))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(self.on_click)
            .child("하위")
            .child(
                Icon::new(chevron)
                    .size(rems(0.8))
                    .color(theme::text_muted()),
            )
    }
}

#[derive(IntoElement)]
struct NewSessionButton {
    on_click: ClickHandler,
}

impl RenderOnce for NewSessionButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        h_flex()
            .id("new-session")
            .role(gpui::Role::Button)
            .aria_label("새 세션 시작")
            .justify_center()
            .size(rems(1.625))
            .rounded_md()
            .cursor_pointer()
            .hover(|style| style.bg(theme::ring()))
            // The press belongs to the button, not to a drag of the card under it.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(self.on_click)
            .child(
                Icon::new(IconName::MessagePlus)
                    .size(rems(0.9))
                    .color(theme::text_muted()),
            )
    }
}
