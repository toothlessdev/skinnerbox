//! Edits addressed by node path: ids from the top graph down, written `a/b/c`.

use std::fmt;

use super::{TaskGraph, TaskNode};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphEditError {
    EmptyPath,
    NodeNotFound(String),
    DuplicateId(String),
    UnknownDependency(String),
}

impl fmt::Display for GraphEditError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPath => write!(formatter, "노드 경로가 비어 있습니다"),
            Self::NodeNotFound(path) => write!(formatter, "노드 {path} 가 없습니다"),
            Self::DuplicateId(id) => write!(formatter, "같은 그래프에 {id} 가 이미 있습니다"),
            Self::UnknownDependency(id) => {
                write!(formatter, "의존 대상 {id} 가 같은 그래프에 없습니다")
            }
        }
    }
}

impl std::error::Error for GraphEditError {}

/// `graph-view/persist` → `["graph-view", "persist"]`.
pub fn parse_node_path(text: &str) -> Vec<String> {
    text.split('/')
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

impl TaskGraph {
    pub fn node_at(&self, path: &[String]) -> Option<&TaskNode> {
        let (id, parents) = path.split_last()?;
        self.subgraph(parents)?.node(id)
    }

    pub fn node_at_mut(&mut self, path: &[String]) -> Result<&mut TaskNode, GraphEditError> {
        let (id, parents) = path.split_last().ok_or(GraphEditError::EmptyPath)?;
        self.subgraph_mut(parents)
            .and_then(|graph| graph.nodes.iter_mut().find(|node| node.id == *id))
            .ok_or_else(|| GraphEditError::NodeNotFound(path.join("/")))
    }

    fn subgraph_mut(&mut self, path: &[String]) -> Option<&mut TaskGraph> {
        let Some((first, rest)) = path.split_first() else {
            return Some(self);
        };
        let node = self.nodes.iter_mut().find(|node| node.id == *first)?;
        node.children.as_mut()?.subgraph_mut(rest)
    }

    /// An id for a new top-level task named `title`: the title's ASCII letters and digits
    /// in kebab-case (`task` when there are none), with `-2`, `-3`, … until no task has it.
    pub fn new_node_id(&self, title: &str) -> String {
        let words: Vec<String> = title
            .split(|letter: char| !letter.is_ascii_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_ascii_lowercase)
            .collect();
        let base = if words.is_empty() {
            "task".to_owned()
        } else {
            words.join("-")
        };
        (1..)
            .map(|number| match number {
                1 => base.clone(),
                _ => format!("{base}-{number}"),
            })
            .find(|id| self.node(id).is_none())
            .unwrap_or(base)
    }

    /// Adds `node` to the top graph, or to the sub-graph of the node at `parent_path`
    /// (which gets one if it had none).
    pub fn add_node(
        &mut self,
        parent_path: &[String],
        node: TaskNode,
    ) -> Result<(), GraphEditError> {
        let graph = if parent_path.is_empty() {
            self
        } else {
            self.node_at_mut(parent_path)?
                .children
                .get_or_insert_with(TaskGraph::default)
        };
        if graph.node(&node.id).is_some() {
            return Err(GraphEditError::DuplicateId(node.id));
        }
        if let Some(missing) = node.depends_on.iter().find(|id| graph.node(id).is_none()) {
            return Err(GraphEditError::UnknownDependency(missing.clone()));
        }
        graph.nodes.push(node);
        Ok(())
    }

    /// Removes the node at `path` and every dependency on it in the same graph.
    pub fn remove_node(&mut self, path: &[String]) -> Result<TaskNode, GraphEditError> {
        let (id, parents) = path.split_last().ok_or(GraphEditError::EmptyPath)?;
        let not_found = || GraphEditError::NodeNotFound(path.join("/"));
        let graph = self.subgraph_mut(parents).ok_or_else(not_found)?;
        let index = graph
            .nodes
            .iter()
            .position(|node| node.id == *id)
            .ok_or_else(not_found)?;

        let removed = graph.nodes.remove(index);
        for node in &mut graph.nodes {
            node.depends_on.retain(|dependency| dependency != id);
        }
        Ok(removed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> TaskGraph {
        let mut graph = TaskGraph::default();
        graph
            .add_node(&[], TaskNode::new("a", "A"))
            .expect("a is new");
        let mut b = TaskNode::new("b", "B");
        b.depends_on = vec!["a".to_owned()];
        graph.add_node(&[], b).expect("b depends on a");
        graph
    }

    #[test]
    fn adds_into_a_new_subgraph() {
        let mut graph = sample();
        graph
            .add_node(&parse_node_path("a"), TaskNode::new("a1", "A1"))
            .expect("a exists");
        assert!(graph.node_at(&parse_node_path("a/a1")).is_some());
    }

    #[test]
    fn rejects_duplicates_and_unknown_dependencies() {
        let mut graph = sample();
        let duplicate = graph.add_node(&[], TaskNode::new("a", "again"));
        assert_eq!(duplicate, Err(GraphEditError::DuplicateId("a".to_owned())));

        let mut orphan = TaskNode::new("c", "C");
        orphan.depends_on = vec!["missing".to_owned()];
        let unknown = graph.add_node(&[], orphan);
        assert_eq!(
            unknown,
            Err(GraphEditError::UnknownDependency("missing".to_owned()))
        );
    }

    #[test]
    fn removing_a_node_drops_dependencies_on_it() {
        let mut graph = sample();
        graph.remove_node(&parse_node_path("a")).expect("a exists");
        let b = graph.node("b").expect("b stays");
        assert!(b.depends_on.is_empty());
    }
}

#[cfg(test)]
mod new_node_id_tests {
    use super::super::{TaskGraph, TaskNode};

    #[test]
    fn kebab_cases_the_ascii_words_of_the_title() {
        let graph = TaskGraph::default();

        assert_eq!(
            graph.new_node_id("Login Form · API v2"),
            "login-form-api-v2"
        );
    }

    #[test]
    fn falls_back_to_task_and_counts_up_past_taken_ids() {
        let mut graph = TaskGraph::default();
        graph.nodes.push(TaskNode::new("task", "첫 작업"));

        assert_eq!(graph.new_node_id("로그인 화면"), "task-2");
    }
}
