use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{
    Animation, AnimationElement, AnimationExt as _, Context, CursorStyle, DragMoveEvent, Entity,
    Pixels, Stateful, Subscription, Window, div, prelude::*, px,
};
use skinnerbox_domain::agent::Agent;
use skinnerbox_domain::graph::{TaskGraph, TaskNode};
use skinnerbox_graph_create::{TaskCreateEvent, TaskCreateView, TaskDraft};
use skinnerbox_graph_update::{GRAPH_FILE, update_graph_file};
use skinnerbox_graph_view::{
    GraphCanvasEvent, GraphCanvasView, SelectedTask, TaskNodeDetail, status_tone,
};
use skinnerbox_project_view::{PROJECT_SIDEBAR_WIDTH, ProjectSidebarEvent, ProjectSidebarView};
use skinnerbox_session_run::{ChatTarget, SessionChatEvent, SessionChatView};
use skinnerbox_ui::components::button::{Button, ButtonVariant};
use skinnerbox_ui::components::icon::IconName;
use skinnerbox_ui::components::pill::Pill;
use skinnerbox_ui::motion::{self, PANEL_ENTER, PANEL_TRAVEL, SCRIM_ENTER};
use skinnerbox_ui::semantic::{aside, h_flex, header, heading, v_flex};
use skinnerbox_ui::theme;

const DRAWER_WIDTH: f32 = 460.;
const DRAWER_MIN_WIDTH: f32 = 340.;
/// The canvas keeps at least this much room when the drawer grows.
const CANVAS_MIN_WIDTH: f32 = 280.;

/// What the drawer's left edge carries while it is dragged.
struct DrawerResize;

/// The drag needs a view to follow the pointer; resizing shows nothing there.
struct DrawerResizeGhost;

impl Render for DrawerResizeGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        gpui::Empty
    }
}

/// The project list on the left, the open project's graph canvas, and a drawer on the
/// right for the selected task and its agent session.
pub struct WorkspaceScreen {
    agent: Arc<dyn Agent>,
    sidebar: Entity<ProjectSidebarView>,
    project: Option<OpenProject>,
    drawer: Option<TaskDrawer>,
    drawer_width: f32,
    task_create: Option<TaskCreateDialog>,
    _sidebar_subscription: Subscription,
}

/// A task just written to its project's graph, with what the dialog chose for it.
struct CreatedTask {
    draft: TaskDraft,
    node: TaskNode,
}

/// The open "새 작업" dialog.
struct TaskCreateDialog {
    view: Entity<TaskCreateView>,
    _subscription: Subscription,
}

/// The project whose graph the canvas shows.
struct OpenProject {
    graph_path: PathBuf,
    canvas: Entity<GraphCanvasView>,
    _canvas_subscription: Subscription,
}

/// A task to show in the drawer, and which of its conversations.
enum DrawerRequest {
    /// The session linked to the task, or a new one if none is linked.
    Linked(SelectedTask),
    /// A new session that replaces the linked one once it starts.
    NewSession(SelectedTask),
}

impl DrawerRequest {
    /// The task, the session to continue (`None` starts a new one), and the linked session
    /// a new one replaces.
    fn into_parts(self) -> (SelectedTask, Option<String>, Option<String>) {
        match self {
            Self::Linked(task) => {
                let session_id = task.node.session_id.clone();
                (task, session_id, None)
            }
            Self::NewSession(task) => {
                let replaced = task.node.session_id.clone();
                (task, None, replaced)
            }
        }
    }
}

struct TaskDrawer {
    task: SelectedTask,
    chat: Entity<SessionChatView>,
    _chat_subscription: Subscription,
}

impl WorkspaceScreen {
    /// Opens `project_dir` at once when the app was started in a project.
    pub fn new(
        project_dir: Option<PathBuf>,
        agent: Arc<dyn Agent>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let sidebar = cx.new(|cx| ProjectSidebarView::new(project_dir.clone(), cx));
        let sidebar_subscription =
            cx.subscribe_in(&sidebar, window, |this, _, event, window, cx| match event {
                ProjectSidebarEvent::ProjectOpened(dir) => this.open_project(dir, window, cx),
                ProjectSidebarEvent::NewTaskRequested => this.open_task_create(window, cx),
            });
        let mut screen = Self {
            agent,
            sidebar,
            project: None,
            drawer: None,
            drawer_width: DRAWER_WIDTH,
            task_create: None,
            _sidebar_subscription: sidebar_subscription,
        };
        if let Some(dir) = project_dir {
            screen.open_project(&dir, window, cx);
        }
        screen
    }

    fn open_project(&mut self, dir: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let graph_path = dir.join(GRAPH_FILE);
        let is_open = self
            .project
            .as_ref()
            .is_some_and(|project| project.graph_path == graph_path);
        if is_open {
            return;
        }
        let canvas = cx.new(|cx| GraphCanvasView::new(graph_path.clone(), cx));
        let canvas_subscription = cx.subscribe_in(&canvas, window, |this, _, event, window, cx| {
            this.on_canvas_event(event, window, cx);
        });
        self.drawer = None;
        self.project = Some(OpenProject {
            graph_path,
            canvas,
            _canvas_subscription: canvas_subscription,
        });
        cx.notify();
    }

    fn open_task_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let sidebar = self.sidebar.read(cx);
        let projects = sidebar.projects().to_vec();
        let active = sidebar.active_project().map(str::to_owned);
        let view = cx.new(|cx| TaskCreateView::new(projects, active, window, cx));
        let subscription =
            cx.subscribe_in(&view, window, |this, _, event, window, cx| match event {
                TaskCreateEvent::Submitted(draft) => this.create_task(draft.clone(), window, cx),
                TaskCreateEvent::Dismissed => this.close_task_create(cx),
            });
        self.task_create = Some(TaskCreateDialog {
            view,
            _subscription: subscription,
        });
        cx.notify();
    }

    fn close_task_create(&mut self, cx: &mut Context<Self>) {
        self.task_create = None;
        cx.notify();
    }

    /// Adds the task to the top of its project's graph, opens that project, and opens a new
    /// session for the task with the model and effort chosen in the dialog.
    fn create_task(&mut self, draft: TaskDraft, window: &mut Window, cx: &mut Context<Self>) {
        self.task_create = None;
        let graph_path = draft.project_dir.join(GRAPH_FILE);
        let (title, description) = (draft.title.clone(), draft.description.clone());
        let write = cx.background_spawn(async move {
            update_graph_file(&graph_path, move |graph| {
                let mut node = TaskNode::new(graph.new_node_id(&title), title);
                node.description = description;
                graph.add_node(&[], node.clone())?;
                Ok(node)
            })
        });
        cx.spawn_in(window, async move |this, cx| {
            let created = CreatedTask {
                draft,
                node: write.await?,
            };
            this.update_in(cx, |this, window, cx| {
                this.open_created_task(created, window, cx);
            })
        })
        .detach_and_log_err(cx);
        cx.notify();
    }

    fn open_created_task(
        &mut self,
        created: CreatedTask,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let CreatedTask { draft, node } = created;
        let project_dir = draft.project_dir.to_string_lossy().into_owned();
        self.sidebar
            .update(cx, |sidebar, cx| sidebar.open_folder(&project_dir, cx));
        self.open_project(&draft.project_dir, window, cx);
        if let Some(project) = self.project.as_ref() {
            project
                .canvas
                .update(cx, |canvas, cx| canvas.reload_now(cx));
        }
        let task = SelectedTask {
            path: vec![node.id.clone()],
            node,
            dependency_titles: Vec::new(),
        };
        self.open_drawer(DrawerRequest::NewSession(task), window, cx);
        if let Some(drawer) = self.drawer.as_ref() {
            let (model, effort) = (draft.model, draft.effort);
            drawer
                .chat
                .update(cx, |chat, cx| chat.use_agent(model, effort, cx));
        }
    }

    /// The open project's folder: `<project>/.skinnerbox/graph.json`.
    fn project_dir(&self) -> Option<String> {
        let graph_path = &self.project.as_ref()?.graph_path;
        let project = graph_path.parent()?.parent()?;
        Some(project.to_string_lossy().into_owned())
    }

    fn on_canvas_event(
        &mut self,
        event: &GraphCanvasEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            GraphCanvasEvent::TaskSelected(task) => {
                self.open_drawer(DrawerRequest::Linked(task.clone()), window, cx);
            }
            GraphCanvasEvent::NewSessionRequested(task) => {
                self.open_drawer(DrawerRequest::NewSession(task.clone()), window, cx);
            }
            GraphCanvasEvent::SelectionCleared => {
                self.drawer = None;
                cx.notify();
            }
            GraphCanvasEvent::NodeMoved { path, position } => {
                let (path, position) = (path.clone(), *position);
                self.save_graph(cx, move |graph| {
                    graph.node_at_mut(&path)?.position = Some(position);
                    Ok(())
                });
            }
        }
    }

    fn on_chat_event(&mut self, event: &SessionChatEvent, cx: &mut Context<Self>) {
        let SessionChatEvent::SessionStarted(session_id) = event;
        let Some(drawer) = self.drawer.as_mut() else {
            return;
        };
        drawer.task.node.session_id = Some(session_id.clone());
        let (path, session_id) = (drawer.task.path.clone(), session_id.clone());
        self.save_graph(cx, move |graph| {
            graph.node_at_mut(&path)?.session_id = Some(session_id);
            Ok(())
        });
    }

    /// Writes an edit to the graph file off the UI thread. The canvas picks it up on its
    /// next read of the file.
    fn save_graph(
        &self,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut TaskGraph) -> anyhow::Result<()> + Send + 'static,
    ) {
        let Some(graph_path) = self
            .project
            .as_ref()
            .map(|project| project.graph_path.clone())
        else {
            return;
        };
        cx.background_spawn(async move { update_graph_file(&graph_path, edit) })
            .detach_and_log_err(cx);
    }

    fn open_drawer(&mut self, request: DrawerRequest, window: &mut Window, cx: &mut Context<Self>) {
        let (task, linked_session, replaces_session) = request.into_parts();
        let reusable_chat = self.drawer.take().map(|drawer| drawer.chat).filter(|chat| {
            let open_session = chat.read(cx).session_id();
            open_session.is_some() && open_session == linked_session.as_deref()
        });
        let chat = reusable_chat.unwrap_or_else(|| {
            let target = ChatTarget {
                agent: self.agent.clone(),
                session_id: linked_session,
                cwd: self.project_dir(),
                replaces_session,
            };
            cx.new(|cx| SessionChatView::new(target, window, cx))
        });
        let chat_subscription =
            cx.subscribe(&chat, |this, _, event, cx| this.on_chat_event(event, cx));
        self.drawer = Some(TaskDrawer {
            task,
            chat,
            _chat_subscription: chat_subscription,
        });
        cx.notify();
    }

    fn resize_drawer(&mut self, pointer_x: Pixels, window: &Window, cx: &mut Context<Self>) {
        let window_width = f32::from(window.viewport_size().width);
        let max_width =
            (window_width - PROJECT_SIDEBAR_WIDTH - CANVAS_MIN_WIDTH).max(DRAWER_MIN_WIDTH);
        self.drawer_width =
            (window_width - f32::from(pointer_x)).clamp(DRAWER_MIN_WIDTH, max_width);
        cx.notify();
    }

    fn close_drawer(&mut self, cx: &mut Context<Self>) {
        let Some(project) = self.project.as_ref() else {
            return;
        };
        project
            .canvas
            .update(cx, |canvas, cx| canvas.clear_selection(cx));
    }

    fn render_drawer_header(
        &self,
        task: &SelectedTask,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let node = &task.node;
        header("drawer-header")
            .items_start()
            .justify_between()
            .gap_3()
            .child(
                v_flex()
                    .gap_1()
                    .min_w_0()
                    .child(
                        heading("drawer-title")
                            .text_lg()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child(node.title.clone()),
                    )
                    .child(render_task_status_row(task)),
            )
            .child(
                Button::new("close-drawer", "닫기")
                    .icon(IconName::Close)
                    .variant(ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| this.close_drawer(cx))),
            )
    }

    fn render_drawer(
        &self,
        drawer: &TaskDrawer,
        cx: &mut Context<Self>,
    ) -> AnimationElement<Stateful<gpui::Div>> {
        let canvas = self
            .project
            .as_ref()
            .map(|project| project.canvas.downgrade());
        let task_path = drawer.task.path.clone();
        let detail = TaskNodeDetail::new(
            drawer.task.node.clone(),
            drawer.task.dependency_titles.clone(),
        )
        .on_open_subgraph(move |_, _, cx| {
            if let Some(canvas) = canvas.as_ref() {
                canvas
                    .update(cx, |canvas, cx| canvas.enter_task(&task_path, cx))
                    .ok();
            }
        });

        aside("task-drawer", drawer.task.node.title.clone())
            .occlude()
            .absolute()
            .top_0()
            .right_0()
            .bottom_0()
            .flex()
            .flex_col()
            .w(px(self.drawer_width))
            .gap_5()
            .p_5()
            .border_l_1()
            .border_color(theme::border())
            .bg(theme::surface())
            .shadow_lg()
            .child(render_resize_handle())
            .child(self.render_drawer_header(&drawer.task, cx))
            .child(detail)
            .child(div().h(px(1.)).bg(theme::border()))
            .child(v_flex().flex_1().min_h_0().child(drawer.chat.clone()))
            // Slides in from the right edge it lives on.
            .with_animation(
                "drawer-enter",
                Animation::new(PANEL_ENTER).with_easing(motion::ease_out),
                |drawer, progress| {
                    drawer
                        .right(px(-PANEL_TRAVEL * (1. - progress)))
                        .opacity(progress)
                },
            )
    }
}

impl Render for WorkspaceScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let drawer = self
            .drawer
            .as_ref()
            .map(|drawer| self.render_drawer(drawer, cx));
        let canvas = self
            .project
            .as_ref()
            .map(|project| project.canvas.clone().into_any_element())
            .unwrap_or_else(|| render_no_project().into_any_element());
        h_flex()
            .size_full()
            .items_start()
            .font_family(theme::SANS)
            .text_color(theme::text())
            .on_drag_move(
                cx.listener(|this, event: &DragMoveEvent<DrawerResize>, window, cx| {
                    this.resize_drawer(event.event.position.x, window, cx);
                }),
            )
            .child(self.sidebar.clone())
            .child(
                div()
                    .relative()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .child(canvas)
                    .children(drawer),
            )
            .children(self.render_task_create(cx))
    }
}

impl WorkspaceScreen {
    /// The dialog over a dimmed screen. A press on the dim closes it.
    fn render_task_create(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<AnimationElement<Stateful<gpui::Div>>> {
        let dialog = self.task_create.as_ref()?;
        // A small rise and a fade; a centered dialog keeps its center, so no slide.
        let panel = div().child(dialog.view.clone()).with_animation(
            "task-create-enter",
            Animation::new(PANEL_ENTER).with_easing(motion::ease_out),
            |panel, progress| {
                panel
                    .mt(px(PANEL_TRAVEL / 2. * (1. - progress)))
                    .opacity(progress)
            },
        );
        Some(
            div()
                .id("task-create-scrim")
                .occlude()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(|this, _, _, cx| this.close_task_create(cx)))
                .child(panel)
                .with_animation(
                    "scrim-enter",
                    Animation::new(SCRIM_ENTER).with_easing(motion::ease_out),
                    |scrim, progress| {
                        let mut color = theme::scrim();
                        color.a *= progress;
                        scrim.bg(color)
                    },
                ),
        )
    }
}

/// What the canvas area says before any project is open.
fn render_no_project() -> gpui::Div {
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .bg(theme::canvas())
        .text_sm()
        .text_color(theme::text_muted())
        .child("왼쪽에서 프로젝트를 고르거나 + 로 폴더를 추가합니다")
}

/// The task's status, and its path for `skinnerbox-graph` commands.
fn render_task_status_row(task: &SelectedTask) -> gpui::Div {
    let node = &task.node;
    h_flex()
        .gap_2()
        .child(Pill::new(node.status.label(), status_tone(node.status)))
        .child(
            div()
                .truncate()
                .font_family(theme::MONO)
                .text_xs()
                .text_color(theme::text_subtle())
                .child(task.path.join("/")),
        )
}

/// The strip on the drawer's left edge that resizes it.
fn render_resize_handle() -> gpui::Stateful<gpui::Div> {
    div()
        .id("drawer-resize-handle")
        .occlude()
        .absolute()
        .top_0()
        .bottom_0()
        .left(px(-3.))
        .w(px(6.))
        .cursor(CursorStyle::ResizeLeftRight)
        .hover(|style| style.bg(theme::accent_ring()))
        .on_drag(DrawerResize, |_, _, _, cx| cx.new(|_| DrawerResizeGhost))
}
