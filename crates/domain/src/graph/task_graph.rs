use serde::{Deserialize, Serialize};

use super::{Progress, TaskNode, TaskStatus};

/// A set of tasks and the dependencies between them. A task may hold its own sub-graph.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct TaskGraph {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(default)]
    pub nodes: Vec<TaskNode>,
}

impl TaskGraph {
    pub fn node(&self, id: &str) -> Option<&TaskNode> {
        self.nodes.iter().find(|node| node.id == id)
    }

    /// Follows `path` (task ids from the top) down to the sub-graph it names.
    pub fn subgraph(&self, path: &[String]) -> Option<&TaskGraph> {
        let Some((first, rest)) = path.split_first() else {
            return Some(self);
        };
        self.node(first)?.children.as_ref()?.subgraph(rest)
    }

    /// Edges as `(dependency, dependent)` pairs. Dependencies that name no task are left out.
    pub fn edges(&self) -> Vec<(&TaskNode, &TaskNode)> {
        self.nodes
            .iter()
            .flat_map(|node| {
                node.depends_on
                    .iter()
                    .filter_map(|dependency_id| self.node(dependency_id))
                    .map(move |dependency| (dependency, node))
            })
            .collect()
    }

    pub fn progress(&self) -> Progress {
        let done = self
            .nodes
            .iter()
            .filter(|node| node.status == TaskStatus::Done)
            .count();
        Progress {
            done,
            total: self.nodes.len(),
        }
    }

    pub fn count_by_status(&self, status: TaskStatus) -> usize {
        self.nodes
            .iter()
            .filter(|node| node.status == status)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> TaskGraph {
        serde_json::from_str(
            r#"{
                "title": "root",
                "nodes": [
                    { "id": "a", "title": "A", "status": "done" },
                    { "id": "b", "title": "B", "depends_on": ["a", "missing"],
                      "children": { "nodes": [{ "id": "b1", "title": "B1", "status": "done" }, { "id": "b2", "title": "B2" }] } }
                ]
            }"#,
        )
        .expect("sample graph is valid JSON")
    }

    #[test]
    fn edges_skip_unknown_dependencies() {
        let graph = sample();
        let edges: Vec<_> = graph
            .edges()
            .iter()
            .map(|(from, to)| (from.id.as_str(), to.id.as_str()))
            .collect();
        assert_eq!(edges, vec![("a", "b")]);
    }

    #[test]
    fn subgraph_follows_path() {
        let graph = sample();
        let path = vec!["b".to_owned()];
        let child = graph.subgraph(&path).expect("b has children");
        assert_eq!(child.progress(), Progress { done: 1, total: 2 });
        assert!(graph.subgraph(&["a".to_owned()]).is_none());
    }
}
