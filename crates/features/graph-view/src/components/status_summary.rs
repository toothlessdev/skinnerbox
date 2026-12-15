use gpui::{App, IntoElement, RenderOnce, Window, div, prelude::*};
use skinnerbox_domain::graph::{TaskGraph, TaskStatus};
use skinnerbox_ui::components::pill::Pill;
use skinnerbox_ui::semantic::status;
use skinnerbox_ui::theme;

use super::status_tone::status_tone;

/// How many tasks of the current graph are in each status, plus overall progress.
#[derive(IntoElement)]
pub struct StatusSummary {
    counts: Vec<(TaskStatus, usize)>,
    done: usize,
    total: usize,
}

impl StatusSummary {
    pub fn new(graph: &TaskGraph) -> Self {
        let counts = TaskStatus::ALL
            .iter()
            .map(|status| (*status, graph.count_by_status(*status)))
            .filter(|(_, count)| *count > 0)
            .collect();
        let progress = graph.progress();
        Self {
            counts,
            done: progress.done,
            total: progress.total,
        }
    }
}

impl RenderOnce for StatusSummary {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        status("graph-status")
            .gap_2()
            .h_9()
            .px_3()
            .border_1()
            .border_color(theme::border())
            .rounded_lg()
            .bg(theme::surface())
            .child(
                div()
                    .pr_1()
                    .font_family(theme::MONO)
                    .text_xs()
                    .text_color(theme::text_muted())
                    .child(format!("{}/{} 완료", self.done, self.total)),
            )
            .children(self.counts.into_iter().map(|(status, count)| {
                Pill::new(format!("{} {count}", status.label()), status_tone(status))
            }))
    }
}
