use std::fmt::Write as _;

use skinnerbox_domain::graph::{TaskGraph, TaskNode, TaskStatus};

/// The graph as an indented tree, one task per line:
/// `◉ graph-view  graph-view  [in_progress] ← domain, ui  (session 080e2f1a)`.
pub fn print_tree(graph: &TaskGraph) -> String {
    let mut output = String::new();
    write_graph(&mut output, graph, 0);
    output
}

fn write_graph(output: &mut String, graph: &TaskGraph, depth: usize) {
    for node in &graph.nodes {
        write_node(output, node, depth);
        if let Some(children) = &node.children {
            write_graph(output, children, depth + 1);
        }
    }
}

fn write_node(output: &mut String, node: &TaskNode, depth: usize) {
    let indent = "  ".repeat(depth);
    let mark = status_mark(node.status);
    let _ = write!(
        output,
        "{indent}{mark} {}  {}  [{}]",
        node.id,
        node.title,
        node.status.key()
    );
    if !node.depends_on.is_empty() {
        let _ = write!(output, " ← {}", node.depends_on.join(", "));
    }
    if let Some(session_id) = &node.session_id {
        let short_id: String = session_id.chars().take(8).collect();
        let _ = write!(output, "  (session {short_id})");
    }
    output.push('\n');
}

fn status_mark(status: TaskStatus) -> &'static str {
    match status {
        TaskStatus::Todo => "○",
        TaskStatus::InProgress => "◉",
        TaskStatus::Blocked => "!",
        TaskStatus::Done => "✓",
        TaskStatus::Failed => "✕",
    }
}
