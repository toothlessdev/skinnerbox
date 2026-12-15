use std::path::{Path, PathBuf};

use anyhow::Context as _;
use skinnerbox_domain::graph::TaskGraph;

/// Where a project keeps its graph, relative to the project root.
pub const GRAPH_FILE: &str = ".skinnerbox/graph.json";

/// The nearest graph file at or above `start_dir`.
pub fn find_graph_file(start_dir: &Path) -> Option<PathBuf> {
    start_dir
        .ancestors()
        .map(|dir| dir.join(GRAPH_FILE))
        .find(|candidate| candidate.is_file())
}

pub fn read_graph_file(path: &Path) -> anyhow::Result<TaskGraph> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("{} 를 읽지 못했습니다", path.display()))?;
    serde_json::from_str(&text)
        .with_context(|| format!("{} 의 형식이 올바르지 않습니다", path.display()))
}

/// Reads the graph (an empty one if the file does not exist yet), applies `edit` and writes
/// it back. The write goes to a temporary file first and is renamed into place, so the
/// canvas, which reads the file every few seconds, never sees half of it.
pub fn update_graph_file<T>(
    path: &Path,
    edit: impl FnOnce(&mut TaskGraph) -> anyhow::Result<T>,
) -> anyhow::Result<T> {
    let mut graph = if path.exists() {
        read_graph_file(path)?
    } else {
        TaskGraph::default()
    };
    let result = edit(&mut graph)?;

    let text = serde_json::to_string_pretty(&graph)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("{} 를 만들지 못했습니다", dir.display()))?;
    }
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, text + "\n")
        .with_context(|| format!("{} 를 쓰지 못했습니다", temporary.display()))?;
    std::fs::rename(&temporary, path)
        .with_context(|| format!("{} 를 바꾸지 못했습니다", path.display()))?;
    Ok(result)
}
