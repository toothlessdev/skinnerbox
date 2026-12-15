use std::collections::{HashMap, HashSet};

use super::{GraphLayoutSlot, TaskGraph};

/// Columns by dependency depth, like a CI workflow: a task sits one column right of its
/// deepest dependency. Rows keep the order of the tasks in the graph.
#[derive(Clone, Debug, Default)]
pub struct GraphLayout {
    slots: HashMap<String, GraphLayoutSlot>,
    rank_sizes: Vec<usize>,
}

impl GraphLayout {
    pub fn new(graph: &TaskGraph) -> Self {
        let mut ranks = HashMap::new();
        for node in &graph.nodes {
            rank_of(graph, &node.id, &mut ranks, &mut HashSet::new());
        }

        let mut layout = Self::default();
        for node in &graph.nodes {
            let rank = ranks.get(&node.id).copied().unwrap_or_default();
            if layout.rank_sizes.len() <= rank {
                layout.rank_sizes.resize(rank + 1, 0);
            }
            let row = layout.rank_sizes[rank];
            layout.rank_sizes[rank] += 1;
            layout
                .slots
                .insert(node.id.clone(), GraphLayoutSlot { rank, row });
        }
        layout
    }

    pub fn slot(&self, id: &str) -> Option<GraphLayoutSlot> {
        self.slots.get(id).copied()
    }

    pub fn rows_in_rank(&self, rank: usize) -> usize {
        self.rank_sizes.get(rank).copied().unwrap_or_default()
    }

    pub fn tallest_rank(&self) -> usize {
        self.rank_sizes.iter().copied().max().unwrap_or_default()
    }
}

/// Longest dependency chain below `id`. A cycle counts as depth 0 where it closes.
fn rank_of(
    graph: &TaskGraph,
    id: &str,
    ranks: &mut HashMap<String, usize>,
    visiting: &mut HashSet<String>,
) -> usize {
    if let Some(rank) = ranks.get(id) {
        return *rank;
    }
    let Some(node) = graph.node(id) else {
        return 0;
    };
    if !visiting.insert(id.to_owned()) {
        return 0;
    }

    let mut rank = 0;
    for dependency_id in &node.depends_on {
        if graph.node(dependency_id).is_some() {
            rank = rank.max(rank_of(graph, dependency_id, ranks, visiting) + 1);
        }
    }

    visiting.remove(id);
    ranks.insert(id.to_owned(), rank);
    rank
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph(json: &str) -> TaskGraph {
        serde_json::from_str(json).expect("valid JSON")
    }

    #[test]
    fn ranks_follow_the_deepest_dependency() {
        let graph = graph(
            r#"{ "nodes": [
                { "id": "a", "title": "A" },
                { "id": "b", "title": "B", "depends_on": ["a"] },
                { "id": "c", "title": "C", "depends_on": ["a", "b"] },
                { "id": "d", "title": "D" }
            ] }"#,
        );
        let layout = GraphLayout::new(&graph);
        assert_eq!(layout.slot("a"), Some(GraphLayoutSlot { rank: 0, row: 0 }));
        assert_eq!(layout.slot("d"), Some(GraphLayoutSlot { rank: 0, row: 1 }));
        assert_eq!(layout.slot("c"), Some(GraphLayoutSlot { rank: 2, row: 0 }));
        assert_eq!(layout.tallest_rank(), 2);
    }

    #[test]
    fn cycles_do_not_loop_forever() {
        let graph = graph(
            r#"{ "nodes": [
                { "id": "a", "title": "A", "depends_on": ["b"] },
                { "id": "b", "title": "B", "depends_on": ["a"] }
            ] }"#,
        );
        let layout = GraphLayout::new(&graph);
        assert!(layout.slot("a").is_some());
        assert!(layout.slot("b").is_some());
    }
}
