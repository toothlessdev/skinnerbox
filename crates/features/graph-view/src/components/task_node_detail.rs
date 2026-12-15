use gpui::{App, ClickEvent, IntoElement, RenderOnce, SharedString, Window, div, prelude::*};
use skinnerbox_domain::graph::TaskNode;
use skinnerbox_ui::components::button::{Button, ButtonVariant};
use skinnerbox_ui::semantic::{h_flex, v_flex};
use skinnerbox_ui::theme;

type OpenHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The task part of the side drawer: description, dependencies and sub-graph progress.
#[derive(IntoElement)]
pub struct TaskNodeDetail {
    node: TaskNode,
    dependency_titles: Vec<String>,
    on_open_subgraph: Option<OpenHandler>,
}

impl TaskNodeDetail {
    pub fn new(node: TaskNode, dependency_titles: Vec<String>) -> Self {
        Self {
            node,
            dependency_titles,
            on_open_subgraph: None,
        }
    }

    pub fn on_open_subgraph(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_subgraph = Some(Box::new(handler));
        self
    }

    fn render_dependencies(&self) -> impl IntoElement {
        let rows = self.dependency_titles.iter().map(|title| {
            h_flex()
                .gap_2()
                .text_sm()
                .text_color(theme::text())
                .child(div().size_1p5().rounded_full().bg(theme::edge()))
                .child(title.clone())
        });
        Section::new("의존")
            .when_empty(
                self.dependency_titles.is_empty(),
                "의존하는 작업이 없습니다",
            )
            .child(v_flex().gap_1p5().children(rows))
    }
}

impl RenderOnce for TaskNodeDetail {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let progress = self.node.progress();
        let dependencies = self.render_dependencies();
        let description = if self.node.description.is_empty() {
            "설명이 없습니다".to_owned()
        } else {
            self.node.description.clone()
        };

        v_flex()
            .gap_4()
            .child(
                div()
                    .text_sm()
                    .text_color(theme::text_muted())
                    .child(description),
            )
            .child(dependencies)
            .when_some(
                progress.zip(self.on_open_subgraph),
                |this, (progress, on_open)| {
                    this.child(
                        Section::new("하위 작업").child(
                            h_flex()
                                .justify_between()
                                .text_sm()
                                .text_color(theme::text())
                                .child(format!("{}/{} 완료", progress.done, progress.total))
                                .child(
                                    Button::new("open-subgraph", "하위 그래프 열기")
                                        .variant(ButtonVariant::Secondary)
                                        .on_click(on_open),
                                ),
                        ),
                    )
                },
            )
    }
}

/// A titled block of the drawer.
#[derive(IntoElement)]
struct Section {
    title: SharedString,
    empty_label: Option<SharedString>,
    children: Vec<gpui::AnyElement>,
}

impl Section {
    fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            empty_label: None,
            children: Vec::new(),
        }
    }

    fn when_empty(mut self, is_empty: bool, label: impl Into<SharedString>) -> Self {
        if is_empty {
            self.empty_label = Some(label.into());
        }
        self
    }
}

impl ParentElement for Section {
    fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Section {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        v_flex()
            .gap_2()
            .child(
                div()
                    .font_family(theme::MONO)
                    .text_xs()
                    .text_color(theme::text_subtle())
                    .child(self.title.to_uppercase()),
            )
            .map(|this| match self.empty_label {
                Some(label) => this.child(
                    div()
                        .text_sm()
                        .text_color(theme::text_subtle())
                        .child(label),
                ),
                None => this.children(self.children),
            })
    }
}
