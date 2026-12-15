use std::rc::Rc;

use gpui::{
    App, Div, IntoElement, MouseButton, RenderOnce, SharedString, Stateful, Window, div,
    prelude::*, px, rems,
};
use skinnerbox_domain::graph::TaskNode;
use skinnerbox_ui::components::icon::{Icon, IconName};
use skinnerbox_ui::components::status_icon::StatusIcon;
use skinnerbox_ui::semantic::{h_flex, list, list_item};
use skinnerbox_ui::theme;

use super::status_tone::status_tone;
use super::task_node_card::CARD_WIDTH_REMS;

/// Called with the id of the sub-task the user picked.
pub type ChildHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// A card's sub-tasks, unfolded under it: pick a row to open that task's session in the
/// drawer, or start a new session for it.
#[derive(IntoElement)]
pub struct TaskChildList {
    children: Vec<TaskNode>,
    on_open: ChildHandler,
    on_new_session: ChildHandler,
}

impl TaskChildList {
    pub fn new(
        children: Vec<TaskNode>,
        on_open: ChildHandler,
        on_new_session: ChildHandler,
    ) -> Self {
        Self {
            children,
            on_open,
            on_new_session,
        }
    }
}

impl RenderOnce for TaskChildList {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let rows = self.children.into_iter().map(|child| ChildRow {
            child,
            on_open: self.on_open.clone(),
            on_new_session: self.on_new_session.clone(),
        });
        list("child-tasks")
            .aria_label("하위 작업")
            .w(rems(CARD_WIDTH_REMS))
            .p(px(4.))
            .gap(px(2.))
            .border_1()
            .border_color(theme::border())
            .rounded(rems(0.8))
            .bg(theme::surface())
            .shadow_md()
            .cursor_default()
            // Presses here pick a row; they must not start a drag of the card above.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(rows)
    }
}

#[derive(IntoElement)]
struct ChildRow {
    child: TaskNode,
    on_open: ChildHandler,
    on_new_session: ChildHandler,
}

impl ChildRow {
    fn render_trailing(&self) -> Div {
        let has_session = self.child.session_id.is_some();
        h_flex()
            .flex_shrink_0()
            .gap_1()
            .text_xs()
            .text_color(theme::text_subtle())
            .when(has_session, |this| {
                this.child(div().size(rems(0.4)).rounded_full().bg(theme::accent()))
                    .child("세션")
            })
            .child(
                Icon::new(IconName::ChevronRight)
                    .size(rems(0.8))
                    .color(theme::text_subtle()),
            )
    }

    fn render_new_session(&self) -> Stateful<Div> {
        let id = self.child.id.clone();
        let on_new_session = self.on_new_session.clone();
        h_flex()
            .id("child-new-session")
            .role(gpui::Role::Button)
            .aria_label("새 세션 시작")
            .flex_shrink_0()
            .justify_center()
            .size(rems(1.5))
            .rounded_md()
            .cursor_pointer()
            .hover(|style| style.bg(theme::ring()))
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                on_new_session(&id, window, cx);
            })
            .child(
                Icon::new(IconName::MessagePlus)
                    .size(rems(0.85))
                    .color(theme::text_muted()),
            )
    }
}

impl RenderOnce for ChildRow {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let tone = status_tone(self.child.status);
        let trailing = self.render_trailing();
        let new_session = self.render_new_session();
        let id = self.child.id.clone();
        let on_open = self.on_open.clone();
        list_item(SharedString::from(format!("child-{}", self.child.id)))
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .h(rems(2.25))
            .pl(rems(0.625))
            .pr(rems(0.25))
            .rounded(rems(0.55))
            .cursor_pointer()
            .hover(|style| style.bg(theme::ring()))
            .on_click(move |_, window, cx| on_open(&id, window, cx))
            .child(StatusIcon::new(tone).size(rems(0.8)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .text_color(theme::text())
                    .child(self.child.title.clone()),
            )
            .child(trailing)
            .child(new_session)
    }
}
