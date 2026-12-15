use skinnerbox_domain::graph::TaskNode;

/// A task the user picked, with what the drawer needs to show about it.
#[derive(Clone, Debug)]
pub struct SelectedTask {
    /// Ids from the top graph down to this task, the task included.
    pub path: Vec<String>,
    pub node: TaskNode,
    pub dependency_titles: Vec<String>,
}
