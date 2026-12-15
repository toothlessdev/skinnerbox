use serde::{Deserialize, Serialize};

/// A folder whose `.skinnerbox/graph.json` the app shows as one project.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectEntry {
    pub name: String,
    /// The project folder, absolute.
    pub path: String,
}

impl ProjectEntry {
    /// Names the project after the last part of its folder path.
    pub fn from_path(path: &str) -> Self {
        let trimmed = path.trim_end_matches('/');
        let name = trimmed
            .rsplit('/')
            .next()
            .filter(|name| !name.is_empty())
            .unwrap_or(trimmed);
        Self {
            name: name.to_owned(),
            path: trimmed.to_owned(),
        }
    }
}
