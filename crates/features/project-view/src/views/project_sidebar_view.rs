use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Context, EventEmitter, PathPromptOptions, SharedString, Task, Window, div, prelude::*, px,
};
use skinnerbox_domain::graph::TaskGraph;
use skinnerbox_domain::project::{ProjectEntry, ProjectList};
use skinnerbox_ui::components::button::{Button, ButtonVariant};
use skinnerbox_ui::components::icon::IconName;
use skinnerbox_ui::semantic::{aside, header, heading, list};
use skinnerbox_ui::theme;

use crate::components::project_row::{ProjectHandler, ProjectRow};
use crate::services::project_list_file::{
    locate_project_list_file, read_project_graphs, read_project_list, write_project_list,
};

pub const PROJECT_SIDEBAR_WIDTH: f32 = 248.;
/// Other sessions and agents change the list and the graphs; read them again on this beat.
const RELOAD_INTERVAL: Duration = Duration::from_secs(5);

pub enum ProjectSidebarEvent {
    /// Show this project folder's graph.
    ProjectOpened(PathBuf),
    /// The user wants to add a task; the screen opens the dialog.
    NewTaskRequested,
}

/// What one read of the disk found: the list and each project's graph.
struct ProjectSnapshot {
    list: ProjectList,
    graphs: HashMap<String, TaskGraph>,
}

/// The left sidebar: the projects the user keeps, which one is open, and a button to add
/// a folder.
pub struct ProjectSidebarView {
    list_file: Option<PathBuf>,
    list: ProjectList,
    graphs: HashMap<String, TaskGraph>,
    active: Option<String>,
    /// The project the app was started in, added to the list on the first read.
    started_in: Option<String>,
    failure: Option<SharedString>,
    _reload: Task<()>,
    _picker: Option<Task<()>>,
}

impl EventEmitter<ProjectSidebarEvent> for ProjectSidebarView {}

impl ProjectSidebarView {
    pub fn new(started_in: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
        let list_file = locate_project_list_file();
        let started_in = started_in.map(|path| path.to_string_lossy().into_owned());
        Self {
            _reload: spawn_reload(list_file.clone(), cx),
            list_file,
            list: ProjectList::default(),
            graphs: HashMap::new(),
            active: started_in.clone(),
            started_in,
            failure: None,
            _picker: None,
        }
    }

    pub fn projects(&self) -> &[ProjectEntry] {
        &self.list.projects
    }

    pub fn active_project(&self) -> Option<&str> {
        self.active.as_deref()
    }

    /// Lists the folder if it is new, and opens it.
    pub fn open_folder(&mut self, path: &str, cx: &mut Context<Self>) {
        self.list.add(ProjectEntry::from_path(path));
        self.open_project(path, cx);
    }

    fn apply_snapshot(&mut self, result: anyhow::Result<ProjectSnapshot>, cx: &mut Context<Self>) {
        let snapshot = match result {
            Ok(snapshot) => snapshot,
            Err(error) => {
                self.failure = Some(format!("{error:#}").into());
                cx.notify();
                return;
            }
        };
        self.failure = None;
        self.list = snapshot.list;
        self.graphs = snapshot.graphs;
        if let Some(started_in) = self.started_in.take()
            && !self.list.contains(&started_in)
        {
            self.list.add(ProjectEntry::from_path(&started_in));
            self.save(cx);
        }
        if self.active.is_none()
            && let Some(last_opened) = self.list.last_opened.clone()
        {
            self.open_project(&last_opened, cx);
        }
        cx.notify();
    }

    fn open_project(&mut self, path: &str, cx: &mut Context<Self>) {
        self.active = Some(path.to_owned());
        self.list.last_opened = Some(path.to_owned());
        self.save(cx);
        cx.emit(ProjectSidebarEvent::ProjectOpened(PathBuf::from(path)));
        cx.notify();
    }

    fn remove_project(&mut self, path: &str, cx: &mut Context<Self>) {
        self.list.remove(path);
        self.save(cx);
        cx.notify();
    }

    fn add_projects(&mut self, folders: Vec<PathBuf>, cx: &mut Context<Self>) {
        let Some(first) = folders
            .first()
            .map(|path| path.to_string_lossy().into_owned())
        else {
            return;
        };
        for folder in &folders {
            self.list
                .add(ProjectEntry::from_path(&folder.to_string_lossy()));
        }
        self.open_project(&first, cx);
    }

    fn pick_folder(&mut self, cx: &mut Context<Self>) {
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
            this.update(cx, |view, cx| view.add_projects(folders, cx))
                .ok();
        }));
    }

    /// Writes the list off the UI thread.
    fn save(&self, cx: &mut Context<Self>) {
        let Some(list_file) = self.list_file.clone() else {
            return;
        };
        let list = self.list.clone();
        cx.background_spawn(async move { write_project_list(&list_file, &list) })
            .detach_and_log_err(cx);
    }
}

/// Reads the list and the graphs now and again every `RELOAD_INTERVAL`.
fn spawn_reload(list_file: Option<PathBuf>, cx: &mut Context<ProjectSidebarView>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        let Some(list_file) = list_file else {
            return;
        };
        loop {
            let path = list_file.clone();
            let result = cx
                .background_spawn(async move {
                    let list = read_project_list(&path)?;
                    let graphs = read_project_graphs(&list);
                    Ok(ProjectSnapshot { list, graphs })
                })
                .await;
            let is_dropped = this
                .update(cx, |view, cx| view.apply_snapshot(result, cx))
                .is_err();
            if is_dropped {
                break;
            }
            cx.background_executor().timer(RELOAD_INTERVAL).await;
        }
    })
}

impl ProjectSidebarView {
    fn render_header(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        header("projects-header")
            .justify_between()
            .h_9()
            .pl_3()
            .child(
                heading("projects-title")
                    .text_xs()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(theme::text_muted())
                    .child("프로젝트"),
            )
            .child(
                Button::new("add-project", "프로젝트 추가")
                    .icon(IconName::Plus)
                    .variant(ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| this.pick_folder(cx))),
            )
    }

    fn render_rows(&self, cx: &mut Context<Self>) -> Vec<ProjectRow> {
        let view = cx.entity().downgrade();
        let on_open: ProjectHandler = Rc::new(move |path, _, cx| {
            view.update(cx, |view, cx| view.open_project(path, cx)).ok();
        });
        let view = cx.entity().downgrade();
        let on_remove: ProjectHandler = Rc::new(move |path, _, cx| {
            view.update(cx, |view, cx| view.remove_project(path, cx))
                .ok();
        });
        self.list
            .projects
            .iter()
            .enumerate()
            .map(|(index, project)| {
                ProjectRow::new(index, project.clone(), on_open.clone(), on_remove.clone())
                    .graph(self.graphs.get(&project.path).cloned())
                    .active(self.active.as_deref() == Some(project.path.as_str()))
            })
            .collect()
    }
}

impl Render for ProjectSidebarView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.render_rows(cx);
        let is_empty = rows.is_empty();
        let notice: Option<SharedString> = self.failure.clone().or_else(|| {
            is_empty.then(|| "프로젝트가 없습니다. + 를 눌러 폴더를 추가합니다.".into())
        });
        aside("project-sidebar", "프로젝트")
            .flex_shrink_0()
            .w(px(PROJECT_SIDEBAR_WIDTH))
            .h_full()
            .gap_1()
            .px_2()
            .pt_3()
            .border_r_1()
            .border_color(theme::border())
            .bg(theme::surface_muted())
            .font_family(theme::SANS)
            .child(
                Button::new("new-task", "새 작업")
                    .icon_label(IconName::MessagePlus)
                    .variant(ButtonVariant::Ghost)
                    .on_click(cx.listener(|_, _, _, cx| {
                        cx.emit(ProjectSidebarEvent::NewTaskRequested);
                    })),
            )
            .child(div().h(px(1.)).mx_1().my_2().bg(theme::border()))
            .child(self.render_header(cx))
            .child(list("project-list").gap_0p5().children(rows))
            .children(notice.map(|notice| {
                div()
                    .px_3()
                    .py_2()
                    .text_xs()
                    .text_color(theme::text_muted())
                    .child(notice)
            }))
    }
}
