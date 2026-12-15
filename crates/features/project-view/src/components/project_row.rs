use std::rc::Rc;

use gpui::{App, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, rems};
use skinnerbox_domain::graph::{TaskGraph, TaskStatus};
use skinnerbox_domain::project::ProjectEntry;
use skinnerbox_ui::components::icon::{Icon, IconName};
use skinnerbox_ui::semantic::{h_flex, list_item};
use skinnerbox_ui::theme::{self, Tone};

/// Called with the project's folder path.
pub type ProjectHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// One project in the sidebar: a status dot, the folder name, how many tasks are done,
/// and a remove button that shows on hover.
#[derive(IntoElement)]
pub struct ProjectRow {
    index: usize,
    project: ProjectEntry,
    graph: Option<TaskGraph>,
    is_active: bool,
    on_open: ProjectHandler,
    on_remove: ProjectHandler,
}

impl ProjectRow {
    pub fn new(
        index: usize,
        project: ProjectEntry,
        on_open: ProjectHandler,
        on_remove: ProjectHandler,
    ) -> Self {
        Self {
            index,
            project,
            graph: None,
            is_active: false,
            on_open,
            on_remove,
        }
    }

    pub fn graph(mut self, graph: Option<TaskGraph>) -> Self {
        self.graph = graph;
        self
    }

    pub fn active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

/// Blue while any task runs, green when every task is done, gray otherwise.
fn graph_tone(graph: Option<&TaskGraph>) -> Tone {
    let Some(graph) = graph else {
        return Tone::Neutral;
    };
    let progress = graph.progress();
    let is_running = graph.count_by_status(TaskStatus::InProgress) > 0;
    let is_finished = progress.total > 0 && progress.done == progress.total;
    if is_running {
        Tone::Running
    } else if is_finished {
        Tone::Success
    } else {
        Tone::Neutral
    }
}

impl RenderOnce for ProjectRow {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let tone = graph_tone(self.graph.as_ref());
        let progress: Option<SharedString> = self.graph.as_ref().map(|graph| {
            let progress = graph.progress();
            format!("{}/{}", progress.done, progress.total).into()
        });
        let group: SharedString = format!("project-row-{}", self.index).into();
        let (open_path, remove_path) = (self.project.path.clone(), self.project.path.clone());
        let (on_open, on_remove) = (self.on_open, self.on_remove);

        list_item(("project", self.index))
            .group(group.clone())
            .flex()
            .flex_row()
            .items_center()
            .gap_2p5()
            .h_9()
            .pl_3()
            .pr_1()
            .rounded_lg()
            .text_sm()
            .text_color(theme::text())
            .cursor_pointer()
            .when(self.is_active, |this| {
                this.bg(theme::ring()).font_weight(gpui::FontWeight::MEDIUM)
            })
            .hover(|style| style.bg(theme::ring()))
            .on_click(move |_, window, cx| on_open(&open_path, window, cx))
            .child(
                div()
                    .flex_shrink_0()
                    .size(rems(0.5))
                    .rounded_full()
                    .bg(theme::tone_color(tone)),
            )
            .child(div().flex_1().min_w_0().truncate().child(self.project.name))
            .children(progress.map(|progress| {
                div()
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(theme::text_subtle())
                    .child(progress)
            }))
            .child(
                h_flex()
                    .id(("remove-project", self.index))
                    .role(gpui::Role::Button)
                    .aria_label("목록에서 빼기")
                    .flex_shrink_0()
                    .justify_center()
                    .size_6()
                    .rounded_md()
                    .opacity(0.)
                    .group_hover(group, |style| style.opacity(1.))
                    .hover(|style| style.bg(theme::border()))
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        on_remove(&remove_path, window, cx);
                    })
                    .child(
                        Icon::new(IconName::Close)
                            .size(rems(0.8))
                            .color(theme::text_muted()),
                    ),
            )
    }
}
