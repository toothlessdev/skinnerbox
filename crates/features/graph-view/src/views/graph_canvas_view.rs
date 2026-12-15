use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use gpui::{Animation, AnimationExt as _};
use gpui::{
    Context, EventEmitter, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Point, ScrollEvent, SharedString, Task, Window, canvas, div, point, prelude::*, px,
};
use skinnerbox_domain::graph::{GraphLayout, GraphNodePosition, TaskGraph, TaskNode, TaskStatus};
use skinnerbox_ui::canvas::dot_grid::paint_dot_grid;
use skinnerbox_ui::canvas::edge_path::{Edge, paint_edge};
use skinnerbox_ui::canvas::zoom_scope::zoom_scope;
use skinnerbox_ui::motion::{self, LIST_ENTER, LIST_TRAVEL};
use skinnerbox_ui::semantic::{region, v_flex};
use skinnerbox_ui::theme;

use super::canvas_viewport::CanvasViewport;
use super::selected_task::SelectedTask;
use crate::components::graph_breadcrumb::GraphBreadcrumb;
use crate::components::status_summary::StatusSummary;
use crate::components::task_child_list::{ChildHandler, TaskChildList};
use crate::components::task_node_card::{CARD_HEIGHT_REMS, CARD_WIDTH_REMS, TaskNodeCard};
use crate::components::zoom_controls::{ZoomCommand, ZoomControls};
use crate::services::read_task_graph::read_task_graph;

/// Agents rewrite the graph file while they work, so the canvas reads it again on this beat.
const RELOAD_INTERVAL: Duration = Duration::from_secs(3);
const REM: f32 = 16.;
const COLUMN_GAP: f32 = 96.;
const ROW_GAP: f32 = 40.;
/// Below this many pixels of movement a press on a node is a click, not a drag.
const CLICK_SLOP: f32 = 4.;

pub enum GraphCanvasEvent {
    TaskSelected(SelectedTask),
    /// The user asked for a fresh agent session on this task, replacing any linked one.
    NewSessionRequested(SelectedTask),
    SelectionCleared,
    /// The user dropped a node somewhere new. `path` ends with the node's id.
    NodeMoved {
        path: Vec<String>,
        position: GraphNodePosition,
    },
}

enum GraphLoad {
    Loading,
    /// The project has no graph file yet.
    Missing,
    Ready(TaskGraph),
    Failed(SharedString),
}

enum DragState {
    Pan {
        last_position: Point<Pixels>,
    },
    Node {
        id: String,
        last_position: Point<Pixels>,
        distance: f32,
    },
}

pub struct GraphCanvasView {
    source: PathBuf,
    graph: GraphLoad,
    path: Vec<String>,
    viewport: CanvasViewport,
    /// Positions of nodes the user dragged, by `path/id`, in zoom-1 pixels.
    moved_positions: HashMap<String, Point<Pixels>>,
    selected: Option<String>,
    /// Cards whose sub-task list is unfolded, by `path/id`.
    expanded: HashSet<String>,
    drag: Option<DragState>,
    _reload: Task<()>,
}

impl EventEmitter<GraphCanvasEvent> for GraphCanvasView {}

impl GraphCanvasView {
    pub fn new(source: PathBuf, cx: &mut Context<Self>) -> Self {
        let reload = spawn_reload(source.clone(), cx);
        Self {
            source,
            graph: GraphLoad::Loading,
            path: Vec::new(),
            viewport: CanvasViewport::initial(),
            moved_positions: HashMap::new(),
            selected: None,
            expanded: HashSet::new(),
            drag: None,
            _reload: reload,
        }
    }

    /// Steps into a task's sub-graph, if it has one.
    pub fn enter_subgraph(&mut self, id: &str, cx: &mut Context<Self>) {
        let has_children = self
            .current_graph()
            .and_then(|graph| graph.node(id))
            .is_some_and(TaskNode::has_children);
        if !has_children {
            return;
        }
        self.path.push(id.to_owned());
        self.reset_view(cx);
    }

    /// Steps into the sub-graph of the task at `path`, counted from the top graph.
    pub fn enter_task(&mut self, path: &[String], cx: &mut Context<Self>) {
        let has_children = self
            .root_graph()
            .and_then(|root| root.node_at(path))
            .is_some_and(TaskNode::has_children);
        if !has_children {
            return;
        }
        self.path = path.to_vec();
        self.reset_view(cx);
    }

    /// Reads the graph file at once instead of on the next beat, after the app wrote it.
    pub fn reload_now(&mut self, cx: &mut Context<Self>) {
        self._reload = spawn_reload(self.source.clone(), cx);
    }

    pub fn go_to_depth(&mut self, depth: usize, cx: &mut Context<Self>) {
        self.path.truncate(depth);
        self.reset_view(cx);
    }

    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.selected = None;
        cx.emit(GraphCanvasEvent::SelectionCleared);
        cx.notify();
    }

    fn reset_view(&mut self, cx: &mut Context<Self>) {
        self.viewport = CanvasViewport::initial();
        self.clear_selection(cx);
    }

    fn apply_loaded(&mut self, result: anyhow::Result<Option<TaskGraph>>, cx: &mut Context<Self>) {
        match result {
            Ok(None) => self.graph = GraphLoad::Missing,
            Ok(Some(graph)) => {
                self.graph = GraphLoad::Ready(graph);
                let depth = self.valid_depth();
                self.path.truncate(depth);
            }
            Err(error) => {
                // A half-written file is common while an agent saves it; keep the last good graph.
                if !matches!(self.graph, GraphLoad::Ready(_)) {
                    self.graph = GraphLoad::Failed(format!("{error:#}").into());
                }
            }
        }
        cx.notify();
    }

    fn root_graph(&self) -> Option<&TaskGraph> {
        match &self.graph {
            GraphLoad::Ready(graph) => Some(graph),
            GraphLoad::Loading | GraphLoad::Missing | GraphLoad::Failed(_) => None,
        }
    }

    fn current_graph(&self) -> Option<&TaskGraph> {
        self.root_graph()?.subgraph(&self.path)
    }

    /// How deep the current path still reaches after the graph file changed.
    fn valid_depth(&self) -> usize {
        let Some(root) = self.root_graph() else {
            return 0;
        };
        (0..=self.path.len())
            .rev()
            .find(|depth| root.subgraph(&self.path[..*depth]).is_some())
            .unwrap_or(0)
    }

    fn position_key(&self, id: &str) -> String {
        format!("{}/{id}", self.path.join("/"))
    }

    /// Where a node sits in zoom-1 pixels: where the user dragged it, or its layout slot.
    fn node_position(&self, id: &str, layout: &GraphLayout) -> Point<Pixels> {
        if let Some(position) = self.moved_positions.get(&self.position_key(id)) {
            return *position;
        }
        let saved_position = self
            .current_graph()
            .and_then(|graph| graph.node(id))
            .and_then(|node| node.position);
        if let Some(position) = saved_position {
            return point(px(position.x), px(position.y));
        }
        let slot = layout
            .slot(id)
            .unwrap_or(skinnerbox_domain::graph::GraphLayoutSlot { rank: 0, row: 0 });
        let centering = (layout.tallest_rank() - layout.rows_in_rank(slot.rank)) as f32 / 2.;
        point(
            px(slot.rank as f32 * (CARD_WIDTH_REMS * REM + COLUMN_GAP)),
            px((slot.row as f32 + centering) * (CARD_HEIGHT_REMS * REM + ROW_GAP)),
        )
    }

    fn selected_task(&self, id: &str) -> Option<SelectedTask> {
        let graph = self.current_graph()?;
        let node = graph.node(id)?;
        let dependency_titles = node
            .depends_on
            .iter()
            .filter_map(|dependency_id| graph.node(dependency_id))
            .map(|dependency| dependency.title.clone())
            .collect();
        Some(SelectedTask {
            path: self.node_path(id),
            node: node.clone(),
            dependency_titles,
        })
    }

    fn select(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(selected) = self.selected_task(id) else {
            return;
        };
        self.selected = Some(id.to_owned());
        cx.emit(GraphCanvasEvent::TaskSelected(selected));
        cx.notify();
    }

    fn toggle_children(&mut self, id: &str, cx: &mut Context<Self>) {
        let key = self.position_key(id);
        if !self.expanded.remove(&key) {
            self.expanded.insert(key);
        }
        cx.notify();
    }

    /// The sub-task `child_id` of the card `parent_id`, ready for the drawer.
    fn child_task(&self, parent_id: &str, child_id: &str) -> Option<SelectedTask> {
        let parent = self.current_graph()?.node(parent_id)?;
        let siblings = parent.children.as_ref()?;
        let child = siblings.node(child_id)?;
        let dependency_titles = child
            .depends_on
            .iter()
            .filter_map(|dependency_id| siblings.node(dependency_id))
            .map(|dependency| dependency.title.clone())
            .collect();
        let mut path = self.node_path(parent_id);
        path.push(child_id.to_owned());
        Some(SelectedTask {
            path,
            node: child.clone(),
            dependency_titles,
        })
    }

    fn open_child(&mut self, parent_id: &str, child_id: &str, cx: &mut Context<Self>) {
        let Some(task) = self.child_task(parent_id, child_id) else {
            return;
        };
        self.selected = Some(parent_id.to_owned());
        cx.emit(GraphCanvasEvent::TaskSelected(task));
        cx.notify();
    }

    fn open_child_new_session(&mut self, parent_id: &str, child_id: &str, cx: &mut Context<Self>) {
        let Some(task) = self.child_task(parent_id, child_id) else {
            return;
        };
        self.selected = Some(parent_id.to_owned());
        cx.emit(GraphCanvasEvent::NewSessionRequested(task));
        cx.notify();
    }

    fn request_new_session(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(selected) = self.selected_task(id) else {
            return;
        };
        self.drag = None;
        self.selected = Some(id.to_owned());
        cx.emit(GraphCanvasEvent::NewSessionRequested(selected));
        cx.notify();
    }

    fn on_canvas_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.drag = Some(DragState::Pan {
            last_position: event.position,
        });
        cx.notify();
    }

    fn on_node_mouse_down(&mut self, id: &str, event: &MouseDownEvent, cx: &mut Context<Self>) {
        cx.stop_propagation();
        if event.click_count == 2 {
            self.drag = None;
            self.enter_subgraph(id, cx);
            return;
        }
        self.drag = Some(DragState::Node {
            id: id.to_owned(),
            last_position: event.position,
            distance: 0.,
        });
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Another element's GPUI drag (the drawer resize handle) owns the pointer.
        if cx.has_active_drag() {
            return;
        }
        let zoom = self.viewport.zoom;
        match self.drag.as_mut() {
            None => return,
            Some(DragState::Pan { last_position }) => {
                let delta = event.position - *last_position;
                *last_position = event.position;
                self.viewport.pan(delta);
            }
            Some(DragState::Node {
                id,
                last_position,
                distance,
            }) => {
                let delta = event.position - *last_position;
                *last_position = event.position;
                *distance += f32::from(delta.x).abs() + f32::from(delta.y).abs();
                let id = id.clone();
                self.move_node(&id, point(delta.x / zoom, delta.y / zoom));
            }
        }
        cx.notify();
    }

    fn move_node(&mut self, id: &str, delta: Point<Pixels>) {
        let Some(graph) = self.current_graph() else {
            return;
        };
        let layout = GraphLayout::new(graph);
        let position = self.node_position(id, &layout);
        self.moved_positions
            .insert(self.position_key(id), position + delta);
    }

    fn on_mouse_up(&mut self, _event: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        match drag {
            DragState::Node { id, distance, .. } if distance < CLICK_SLOP => self.select(&id, cx),
            DragState::Node { id, .. } => self.finish_node_drag(&id, cx),
            DragState::Pan { .. } => cx.notify(),
        }
    }

    fn node_path(&self, id: &str) -> Vec<String> {
        let mut path = self.path.clone();
        path.push(id.to_owned());
        path
    }

    fn finish_node_drag(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(position) = self.moved_positions.get(&self.position_key(id)) {
            cx.emit(GraphCanvasEvent::NodeMoved {
                path: self.node_path(id),
                position: GraphNodePosition {
                    x: f32::from(position.x).round(),
                    y: f32::from(position.y).round(),
                },
            });
        }
        cx.notify();
    }

    fn on_scroll(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        let delta = event.delta.pixel_delta(window.line_height());
        let is_zoom_gesture = event.modifiers.platform || event.modifiers.control;
        if is_zoom_gesture {
            let factor = (1. - f32::from(delta.y) * 0.01).clamp(0.5, 1.5);
            self.viewport.zoom_around(event.position, factor);
        } else {
            self.viewport.pan(delta);
        }
        cx.notify();
    }

    fn apply_zoom_command(
        &mut self,
        command: ZoomCommand,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let viewport_size = window.viewport_size();
        let center = point(viewport_size.width / 2., viewport_size.height / 2.);
        match command {
            ZoomCommand::In => self.viewport.zoom_around(center, CanvasViewport::ZOOM_STEP),
            ZoomCommand::Out => self
                .viewport
                .zoom_around(center, 1. / CanvasViewport::ZOOM_STEP),
            ZoomCommand::Reset => self.viewport = CanvasViewport::initial(),
        }
        cx.notify();
    }
}

/// Fades the sub-task list in as it drops a little from the card that opened it.
fn unfold_from_card(list: TaskChildList) -> impl IntoElement {
    div().child(list).with_animation(
        "child-list-enter",
        Animation::new(LIST_ENTER).with_easing(motion::ease_out),
        |list, progress| {
            list.mt(px(-LIST_TRAVEL * (1. - progress)))
                .opacity(progress)
        },
    )
}

/// Reads the graph file now and again every `RELOAD_INTERVAL` until the view is dropped.
fn spawn_reload(source: PathBuf, cx: &mut Context<GraphCanvasView>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            let path = source.clone();
            let result = cx
                .background_spawn(async move { read_task_graph(&path) })
                .await;
            let is_dropped = this
                .update(cx, |view, cx| view.apply_loaded(result, cx))
                .is_err();
            if is_dropped {
                break;
            }
            cx.background_executor().timer(RELOAD_INTERVAL).await;
        }
    })
}

/// Drawing: one paint pass for dots and edges, then the cards on top as elements.
impl GraphCanvasView {
    fn edges(&self, graph: &TaskGraph, layout: &GraphLayout) -> Vec<Edge> {
        let card_width = px(CARD_WIDTH_REMS * REM);
        let half_height = px(CARD_HEIGHT_REMS * REM / 2.);
        graph
            .edges()
            .into_iter()
            .map(|(from, to)| {
                let from_position = self.node_position(&from.id, layout);
                let to_position = self.node_position(&to.id, layout);
                let touches_selection = [&from.id, &to.id]
                    .into_iter()
                    .any(|id| self.selected.as_ref() == Some(id));
                Edge {
                    from: self.viewport.to_screen(point(
                        from_position.x + card_width,
                        from_position.y + half_height,
                    )),
                    to: self
                        .viewport
                        .to_screen(point(to_position.x, to_position.y + half_height)),
                    is_highlighted: touches_selection || to.status == TaskStatus::InProgress,
                }
            })
            .collect()
    }

    fn render_paint_layer(&self, edges: Vec<Edge>) -> gpui::Canvas<()> {
        let viewport = self.viewport;
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _cx| {
                paint_dot_grid(bounds, viewport.offset, viewport.zoom, window);
                for edge in edges {
                    let shifted = Edge {
                        from: bounds.origin + edge.from,
                        to: bounds.origin + edge.to,
                        ..edge
                    };
                    paint_edge(shifted, viewport.zoom, window);
                }
            },
        )
        .absolute()
        .size_full()
    }

    fn render_node(
        &self,
        node: &TaskNode,
        layout: &GraphLayout,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let origin = self
            .viewport
            .to_screen(self.node_position(&node.id, layout));
        let id = node.id.clone();
        let new_session_id = node.id.clone();
        let toggle_id = node.id.clone();
        let is_selected = self.selected.as_ref() == Some(&node.id);
        let is_expanded = self.is_expanded(&node.id);
        let card = TaskNodeCard::new(node.clone())
            .selected(is_selected)
            .expanded(is_expanded)
            .on_toggle_children(cx.listener(move |this, _, _, cx| {
                this.toggle_children(&toggle_id, cx);
            }))
            .on_new_session(cx.listener(move |this, _, _, cx| {
                this.request_new_session(&new_session_id, cx);
            }));
        let child_list = is_expanded.then(|| self.render_child_list(node, cx));
        div()
            .id(SharedString::from(format!("node-{}", node.id)))
            .absolute()
            .left(origin.x)
            .top(origin.y)
            .cursor_grab()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event, _, cx| this.on_node_mouse_down(&id, event, cx)),
            )
            .child(zoom_scope(
                self.viewport.zoom,
                v_flex()
                    .gap(px(6.))
                    .child(card)
                    .children(child_list.map(unfold_from_card)),
            ))
    }

    fn is_expanded(&self, id: &str) -> bool {
        self.expanded.contains(&self.position_key(id))
    }

    fn render_child_list(&self, node: &TaskNode, cx: &mut Context<Self>) -> TaskChildList {
        let view = cx.entity().downgrade();
        let parent_id = node.id.clone();
        let on_open: ChildHandler = Rc::new(move |child_id, _, cx| {
            view.update(cx, |view, cx| view.open_child(&parent_id, child_id, cx))
                .ok();
        });
        let view = cx.entity().downgrade();
        let parent_id = node.id.clone();
        let on_new_session: ChildHandler = Rc::new(move |child_id, _, cx| {
            view.update(cx, |view, cx| {
                view.open_child_new_session(&parent_id, child_id, cx);
            })
            .ok();
        });
        let children = node
            .children
            .as_ref()
            .map(|graph| graph.nodes.clone())
            .unwrap_or_default();
        TaskChildList::new(children, on_open, on_new_session)
    }

    /// `<project>/.skinnerbox/graph.json` → `<project>`, for a graph without a title.
    fn project_name(&self) -> String {
        self.source
            .parent()
            .and_then(|dir| dir.parent())
            .and_then(|project| project.file_name())
            .map_or_else(
                || "graph".to_owned(),
                |name| name.to_string_lossy().into_owned(),
            )
    }

    fn render_breadcrumb(&self, cx: &mut Context<Self>) -> GraphBreadcrumb {
        let root_title = self
            .root_graph()
            .map(|graph| graph.title.clone())
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| self.project_name());
        let mut segments = vec![SharedString::from(root_title)];
        segments.extend(self.path.iter().map(|id| SharedString::from(id.clone())));
        let view = cx.entity().downgrade();
        GraphBreadcrumb::new(
            segments,
            Rc::new(move |depth, _, cx| {
                view.update(cx, |view, cx| view.go_to_depth(depth, cx)).ok();
            }),
        )
    }

    fn render_zoom_controls(&self, cx: &mut Context<Self>) -> ZoomControls {
        let view = cx.entity().downgrade();
        ZoomControls::new(
            self.viewport.zoom,
            Rc::new(move |command, window, cx| {
                view.update(cx, |view, cx| view.apply_zoom_command(command, window, cx))
                    .ok();
            }),
        )
    }

    fn render_message(&self) -> Option<gpui::Div> {
        let message: SharedString = match &self.graph {
            GraphLoad::Ready(_) => return None,
            GraphLoad::Loading => "그래프를 불러오는 중입니다".into(),
            GraphLoad::Missing => "이 프로젝트에는 아직 작업 그래프가 없습니다.\n\n프로젝트 폴더에서 skinnerbox-graph add <id> --title \"제목\" 으로 첫 작업을 추가하면 여기에 나타납니다.".into(),
            GraphLoad::Failed(error) => {
                format!("{error}\n\n그래프 파일 위치: {}", self.source.display()).into()
            }
        };
        Some(
            div()
                .absolute()
                .top_1_2()
                .left_1_2()
                .w(px(420.))
                .ml(px(-210.))
                .p_4()
                .border_1()
                .border_color(theme::border())
                .rounded_xl()
                .bg(theme::surface())
                .text_sm()
                .text_color(theme::text_muted())
                .child(message),
        )
    }
}

impl Render for GraphCanvasView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let graph = self.current_graph().cloned().unwrap_or_default();
        let layout = GraphLayout::new(&graph);
        let edges = self.edges(&graph, &layout);
        // Unfolded cards paint last, so their sub-task lists lie over the cards below.
        let (unfolded, folded): (Vec<&TaskNode>, Vec<&TaskNode>) = graph
            .nodes
            .iter()
            .partition(|node| self.is_expanded(&node.id));
        let nodes: Vec<_> = folded
            .into_iter()
            .chain(unfolded)
            .map(|node| self.render_node(node, &layout, cx))
            .collect();

        region("graph-canvas", "작업 그래프")
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(theme::canvas())
            .font_family(theme::SANS)
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_canvas_mouse_down))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_scroll(cx.listener(Self::on_scroll))
            .child(self.render_paint_layer(edges))
            .children(nodes)
            .child(
                div()
                    .absolute()
                    .top_4()
                    .left_4()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(self.render_breadcrumb(cx))
                    .when(!graph.nodes.is_empty(), |this| {
                        this.child(StatusSummary::new(&graph))
                    }),
            )
            .child(
                div()
                    .absolute()
                    .bottom_4()
                    .left_4()
                    .child(self.render_zoom_controls(cx)),
            )
            .child(
                div()
                    .absolute()
                    .bottom_5()
                    .right_5()
                    .font_family(theme::MONO)
                    .text_xs()
                    .text_color(theme::text_subtle())
                    .child("드래그: 이동 · ⌘+스크롤: 확대 · 더블클릭: 하위 그래프"),
            )
            .children(self.render_message())
    }
}
