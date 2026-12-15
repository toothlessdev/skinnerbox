use std::rc::Rc;

use gpui::{App, IntoElement, RenderOnce, SharedString, Window, div, prelude::*};
use skinnerbox_ui::semantic::nav;
use skinnerbox_ui::theme;

pub type DepthHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// The path into the graph, written like a slash command: `/SKINNERBOX / GRAPH-VIEW`.
/// Clicking a segment goes back up to that depth.
#[derive(IntoElement)]
pub struct GraphBreadcrumb {
    segments: Vec<SharedString>,
    on_select: DepthHandler,
}

impl GraphBreadcrumb {
    pub fn new(segments: Vec<SharedString>, on_select: DepthHandler) -> Self {
        Self {
            segments,
            on_select,
        }
    }
}

impl RenderOnce for GraphBreadcrumb {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let last_depth = self.segments.len().saturating_sub(1);
        let segments = self.segments.into_iter().enumerate().map(|(depth, label)| {
            let on_select = self.on_select.clone();
            let is_current = depth == last_depth;
            div()
                .id(("breadcrumb", depth))
                .flex()
                .items_center()
                .gap_2()
                .text_color(if is_current {
                    theme::text()
                } else {
                    theme::text_subtle()
                })
                .when(!is_current, |this| {
                    this.cursor_pointer()
                        .hover(|style| style.text_color(theme::text()))
                        .on_click(move |_, window, cx| on_select(depth, window, cx))
                })
                .child("/")
                .child(label.to_uppercase())
        });

        div()
            .p(gpui::px(3.))
            .border_1()
            .border_color(theme::ring_border())
            .rounded_xl()
            .bg(theme::ring())
            .child(
                nav("graph-path", "그래프 경로")
                    .gap_2()
                    .h_9()
                    .px_4()
                    .border_1()
                    .border_color(theme::border())
                    .rounded_lg()
                    .bg(theme::surface())
                    .font_family(theme::MONO)
                    .text_sm()
                    .children(segments),
            )
    }
}
