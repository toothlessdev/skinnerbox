use serde::{Deserialize, Serialize};

use super::project_entry::ProjectEntry;

/// The projects in the sidebar, in the order they were added, and the one opened last.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectList {
    #[serde(default)]
    pub projects: Vec<ProjectEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_opened: Option<String>,
}

impl ProjectList {
    pub fn contains(&self, path: &str) -> bool {
        self.projects.iter().any(|project| project.path == path)
    }

    /// Adds the folder at `path` unless it is already listed.
    pub fn add(&mut self, project: ProjectEntry) {
        if !self.contains(&project.path) {
            self.projects.push(project);
        }
    }

    /// Removes the folder at `path`, and forgets it as the last opened one.
    pub fn remove(&mut self, path: &str) {
        self.projects.retain(|project| project.path != path);
        if self.last_opened.as_deref() == Some(path) {
            self.last_opened = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ProjectEntry, ProjectList};

    #[test]
    fn names_a_project_after_its_folder() {
        let project = ProjectEntry::from_path("/Users/me/code/skinnerbox/");

        assert_eq!(project.name, "skinnerbox");
        assert_eq!(project.path, "/Users/me/code/skinnerbox");
    }

    #[test]
    fn adding_the_same_folder_twice_keeps_one_entry() {
        let mut list = ProjectList::default();
        list.add(ProjectEntry::from_path("/a/one"));
        list.add(ProjectEntry::from_path("/a/one"));

        assert_eq!(list.projects.len(), 1);
    }

    #[test]
    fn removing_the_last_opened_project_forgets_it() {
        let mut list = ProjectList::default();
        list.add(ProjectEntry::from_path("/a/one"));
        list.last_opened = Some("/a/one".to_owned());

        list.remove("/a/one");

        assert!(list.projects.is_empty());
        assert_eq!(list.last_opened, None);
    }
}
