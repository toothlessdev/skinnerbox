use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::Context as _;
use skinnerbox_domain::graph::TaskGraph;
use skinnerbox_domain::project::ProjectList;

/// The project list lives with the user, not in any project: `~/.skinnerbox/projects.json`.
pub fn locate_project_list_file() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".skinnerbox/projects.json"))
}

/// The saved list, or an empty one before the first project is added.
pub fn read_project_list(path: &Path) -> anyhow::Result<ProjectList> {
    if !path.exists() {
        return Ok(ProjectList::default());
    }
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("{} 를 읽지 못했습니다", path.display()))?;
    serde_json::from_str(&text)
        .with_context(|| format!("{} 의 형식이 올바르지 않습니다", path.display()))
}

/// Writes through a temporary file, so a reader never sees half of the list.
pub fn write_project_list(path: &Path, list: &ProjectList) -> anyhow::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("{} 를 만들지 못했습니다", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(list)?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, text)
        .with_context(|| format!("{} 에 쓰지 못했습니다", temporary.display()))?;
    std::fs::rename(&temporary, path)
        .with_context(|| format!("{} 를 바꾸지 못했습니다", path.display()))
}

/// Each listed project's graph, by project path. A project without a readable graph is
/// left out; the sidebar shows it without progress.
pub fn read_project_graphs(list: &ProjectList) -> HashMap<String, TaskGraph> {
    list.projects
        .iter()
        .filter_map(|project| {
            let file = Path::new(&project.path).join(".skinnerbox/graph.json");
            let text = std::fs::read_to_string(file).ok()?;
            let graph = serde_json::from_str(&text).ok()?;
            Some((project.path.clone(), graph))
        })
        .collect()
}
