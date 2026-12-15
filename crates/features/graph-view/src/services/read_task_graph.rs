use std::path::Path;

use anyhow::Context as _;
use skinnerbox_domain::graph::TaskGraph;

/// Reads the project's graph file (`.skinnerbox/graph.json`). `None` when the project
/// has no graph yet.
pub fn read_task_graph(path: &Path) -> anyhow::Result<Option<TaskGraph>> {
    if !path.exists() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("{} 를 읽지 못했습니다", path.display()))?;
    serde_json::from_str(&text)
        .map(Some)
        .with_context(|| format!("{} 의 형식이 올바르지 않습니다", path.display()))
}
