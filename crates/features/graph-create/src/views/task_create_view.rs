use std::path::PathBuf;

use gpui::{
    Context, Div, Entity, EventEmitter, Focusable, MouseDownEvent, PathPromptOptions, Pixels,
    Point, SharedString, Stateful, Subscription, Task, Window, div, prelude::*, px, rems,
};
use skinnerbox_domain::agent::{AgentEffort, AgentModel};
use skinnerbox_domain::project::ProjectEntry;
use skinnerbox_ui::components::button::{Button, ButtonVariant};
use skinnerbox_ui::components::icon::{Icon, IconName};
use skinnerbox_ui::components::menu::Menu;
use skinnerbox_ui::components::menu_item::MenuItem;
use skinnerbox_ui::components::text_input::{TextInput, TextInputEvent};
use skinnerbox_ui::semantic::{footer, h_flex, header, heading, region, v_flex};
use skinnerbox_ui::theme::{self, Tone};

use super::task_draft::TaskDraft;

pub enum TaskCreateEvent {
    Submitted(TaskDraft),
    Dismissed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CreateMenu {
    Project,
    Model,
}

/// The dialog that adds a task to a project and opens a chat for it.
pub struct TaskCreateView {
    projects: Vec<ProjectEntry>,
    project_dir: Option<String>,
    title: Entity<TextInput>,
    description: Entity<TextInput>,
    model: AgentModel,
    effort: AgentEffort,
    open_menu: Option<CreateMenu>,
    /// The menu a press just closed, and where; see `ComposerView` for why.
    dismissed_by: Option<(CreateMenu, Point<Pixels>)>,
    failure: Option<SharedString>,
    _input_subscriptions: [Subscription; 2],
    _picker: Option<Task<()>>,
}

impl EventEmitter<TaskCreateEvent> for TaskCreateView {}

impl TaskCreateView {
    /// `project_dir` is chosen to start with: the project open on the canvas.
    pub fn new(
        projects: Vec<ProjectEntry>,
        project_dir: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let title = cx.new(|cx| TextInput::new("무엇을 할 작업인가요", cx));
        let description = cx.new(|cx| TextInput::new("설명 (선택)", cx));
        let submit_on_enter =
            |input: &Entity<TextInput>, window: &mut Window, cx: &mut Context<Self>| {
                cx.subscribe_in(input, window, |this, _, event, _, cx| {
                    let TextInputEvent::Submitted(_) = event;
                    this.submit(cx);
                })
            };
        let subscriptions = [
            submit_on_enter(&title, window, cx),
            submit_on_enter(&description, window, cx),
        ];
        window.focus(&title.read(cx).focus_handle(cx), cx);
        Self {
            projects,
            project_dir,
            title,
            description,
            model: AgentModel::default(),
            effort: AgentEffort::default(),
            open_menu: None,
            dismissed_by: None,
            failure: None,
            _input_subscriptions: subscriptions,
            _picker: None,
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        let title = self.title.read(cx).text().trim().to_owned();
        let Some(project_dir) = self.project_dir.clone() else {
            self.failure = Some("작업을 넣을 프로젝트를 고릅니다".into());
            cx.notify();
            return;
        };
        if title.is_empty() {
            self.failure = Some("작업 제목을 입력합니다".into());
            cx.notify();
            return;
        }
        cx.emit(TaskCreateEvent::Submitted(TaskDraft {
            project_dir: PathBuf::from(project_dir),
            title,
            description: self.description.read(cx).text().trim().to_owned(),
            model: self.model,
            effort: self.effort,
        }));
    }

    fn dismiss(&mut self, cx: &mut Context<Self>) {
        cx.emit(TaskCreateEvent::Dismissed);
    }

    fn toggle_menu(&mut self, menu: CreateMenu, event: &MouseDownEvent, cx: &mut Context<Self>) {
        cx.stop_propagation();
        let is_closing_press = self.dismissed_by.take() == Some((menu, event.position));
        self.open_menu = if is_closing_press { None } else { Some(menu) };
        cx.notify();
    }

    fn dismiss_menu(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        let Some(menu) = self.open_menu.take() else {
            return;
        };
        self.dismissed_by = Some((menu, event.position));
        cx.notify();
    }

    fn choose_project(&mut self, path: String, cx: &mut Context<Self>) {
        self.project_dir = Some(path);
        self.open_menu = None;
        self.failure = None;
        cx.notify();
    }

    fn pick_folder(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("프로젝트 추가".into()),
        });
        self._picker = Some(cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(folders))) = picked.await else {
                return;
            };
            let Some(folder) = folders.into_iter().next() else {
                return;
            };
            this.update(cx, |view, cx| {
                let path = folder.to_string_lossy().into_owned();
                view.projects.push(ProjectEntry::from_path(&path));
                view.choose_project(ProjectEntry::from_path(&path).path, cx);
            })
            .ok();
        }));
        cx.notify();
    }

    fn choose_model(&mut self, model: AgentModel, cx: &mut Context<Self>) {
        self.model = model;
        self.open_menu = None;
        cx.notify();
    }

    fn choose_effort(&mut self, effort: AgentEffort, cx: &mut Context<Self>) {
        self.effort = effort;
        cx.notify();
    }

    fn project_label(&self) -> String {
        self.project_dir.as_deref().map_or_else(
            || "프로젝트 고르기".to_owned(),
            |path| ProjectEntry::from_path(path).name,
        )
    }

    fn model_label(&self) -> String {
        match self.effort {
            AgentEffort::Default => format!("Claude · {}", self.model.label()),
            AgentEffort::Low
            | AgentEffort::Medium
            | AgentEffort::High
            | AgentEffort::ExtraHigh
            | AgentEffort::Max => {
                format!("Claude · {} · {}", self.model.label(), self.effort.label())
            }
        }
    }
}

impl TaskCreateView {
    fn render_project_field(&self, cx: &mut Context<Self>) -> Div {
        let is_open = self.open_menu == Some(CreateMenu::Project);
        let items = self.projects.iter().map(|project| {
            let path = project.path.clone();
            MenuItem::new(
                SharedString::from(project.path.clone()),
                project.name.clone(),
            )
            .description(project.path.clone())
            .selected(self.project_dir.as_deref() == Some(project.path.as_str()))
            .on_select(cx.listener(move |this, _, _, cx| this.choose_project(path.clone(), cx)))
        });
        let browse = MenuItem::new("browse-folder", "폴더 찾아보기…")
            .icon(IconName::Plus)
            .on_select(cx.listener(|this, _, _, cx| this.pick_folder(cx)));
        let menu = Menu::new("project-menu", "프로젝트")
            .items(items.chain([browse]))
            .on_dismiss(cx.listener(|this, event, _, cx| this.dismiss_menu(event, cx)));
        field("프로젝트").child(
            div()
                .relative()
                .child(
                    FieldSelect::new("project-trigger", self.project_label(), is_open).on_press(
                        cx.listener(|this, event, _, cx| {
                            this.toggle_menu(CreateMenu::Project, event, cx);
                        }),
                    ),
                )
                .when(is_open, |this| this.child(below(menu))),
        )
    }

    fn render_agent_field(&self, cx: &mut Context<Self>) -> Div {
        let is_open = self.open_menu == Some(CreateMenu::Model);
        let model = self.model;
        let items = AgentModel::ALL.map(|option| {
            MenuItem::new(SharedString::from(option.label()), option.label())
                .description(option.description())
                .selected(option == model)
                .on_select(cx.listener(move |this, _, _, cx| this.choose_model(option, cx)))
        });
        let menu = Menu::new("model-menu", "모델")
            .items(items)
            .footer(self.render_effort_row(cx))
            .on_dismiss(cx.listener(|this, event, _, cx| this.dismiss_menu(event, cx)));
        field("에이전트").child(
            div()
                .relative()
                .child(
                    FieldSelect::new("model-trigger", self.model_label(), is_open).on_press(
                        cx.listener(|this, event, _, cx| {
                            this.toggle_menu(CreateMenu::Model, event, cx);
                        }),
                    ),
                )
                .when(is_open, |this| this.child(below(menu))),
        )
    }

    fn render_effort_row(&self, cx: &mut Context<Self>) -> Div {
        let segments = AgentEffort::ALL.map(|effort| {
            let is_selected = effort == self.effort;
            div()
                .id(SharedString::from(format!("effort-{}", effort.label())))
                .flex()
                .flex_1()
                .items_center()
                .justify_center()
                .h_7()
                .rounded_md()
                .text_xs()
                .text_color(theme::text_muted())
                .cursor_pointer()
                .when(is_selected, |this| {
                    this.bg(theme::ring())
                        .text_color(theme::text())
                        .font_weight(gpui::FontWeight::MEDIUM)
                })
                .hover(|style| style.bg(theme::ring()))
                .on_click(cx.listener(move |this, _, _, cx| this.choose_effort(effort, cx)))
                .child(effort.label())
        });
        v_flex()
            .gap_1()
            .px_1()
            .pb_0p5()
            .child(
                div()
                    .px_1p5()
                    .text_xs()
                    .text_color(theme::text_muted())
                    .child("추론 수준"),
            )
            .child(h_flex().gap_0p5().children(segments))
    }

    fn render_header(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        header("task-create-header")
            .justify_between()
            .child(
                heading("task-create-title")
                    .text_base()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("새 작업"),
            )
            .child(
                Button::new("close-task-create", "닫기")
                    .icon(IconName::Close)
                    .variant(ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| this.dismiss(cx))),
            )
    }

    fn render_footer(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        footer("task-create-footer")
            .justify_between()
            .gap_3()
            .pt_2()
            .child(
                div()
                    .text_xs()
                    .text_color(theme::tone_color(Tone::Danger))
                    .children(self.failure.clone()),
            )
            .child(
                Button::new("open-in-chat", "채팅으로 열기 ⏎")
                    .variant(ButtonVariant::Primary)
                    .on_click(cx.listener(|this, _, _, cx| this.submit(cx))),
            )
    }
}

impl Render for TaskCreateView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        region("task-create", "새 작업")
            .occlude()
            .w(px(480.))
            .gap_4()
            .p_5()
            .border_1()
            .border_color(theme::border())
            .rounded_2xl()
            .bg(theme::surface())
            .shadow_xl()
            .font_family(theme::SANS)
            .text_color(theme::text())
            .child(self.render_header(cx))
            .child(self.render_project_field(cx))
            .child(field("제목").child(self.title.clone()))
            .child(field("설명").child(self.description.clone()))
            .child(self.render_agent_field(cx))
            .child(self.render_footer(cx))
    }
}

/// A label over its control.
fn field(label: &'static str) -> Div {
    v_flex().gap_1p5().child(
        div()
            .text_xs()
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(theme::text_muted())
            .child(label),
    )
}

/// Hangs a menu under a full-width select: a zero-size box at the select's bottom-left.
fn below(menu: Menu) -> Div {
    div().absolute().left_0().bottom_0().child(menu.drop_down())
}

type PressHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut gpui::App)>;

/// A full-width select box: the current value and a chevron.
#[derive(IntoElement)]
struct FieldSelect {
    id: &'static str,
    label: String,
    is_open: bool,
    on_press: Option<PressHandler>,
}

impl FieldSelect {
    fn new(id: &'static str, label: String, is_open: bool) -> Self {
        Self {
            id,
            label,
            is_open,
            on_press: None,
        }
    }

    fn on_press(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.on_press = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for FieldSelect {
    fn render(self, _window: &mut Window, _cx: &mut gpui::App) -> impl IntoElement {
        h_flex()
            .id(self.id)
            .role(gpui::Role::ComboBox)
            .aria_label(self.label.clone())
            .justify_between()
            .h_10()
            .px_3()
            .border_1()
            .border_color(if self.is_open {
                theme::accent()
            } else {
                theme::border()
            })
            .rounded_lg()
            .bg(theme::surface())
            .text_sm()
            .cursor_pointer()
            .when_some(self.on_press, |this, handler| {
                this.on_mouse_down(gpui::MouseButton::Left, handler)
            })
            .child(div().truncate().child(self.label))
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(rems(0.875))
                    .color(theme::text_muted()),
            )
    }
}
