use anyhow::{Context as _, bail};
use skinnerbox_domain::graph::{TaskNode, TaskStatus};

/// The `--name value` pairs after `add <path>`.
#[derive(Debug, Default)]
pub struct AddOptions {
    pub title: Option<String>,
    pub description: Option<String>,
    pub depends_on: Vec<String>,
    pub status: Option<String>,
}

impl AddOptions {
    pub fn parse(words: &[&str]) -> anyhow::Result<Self> {
        let mut options = Self::default();
        let mut remaining = words.iter();
        while let Some(name) = remaining.next() {
            let value = remaining
                .next()
                .with_context(|| format!("{name} 뒤에 값이 필요합니다"))?
                .to_string();
            match *name {
                "--title" => options.title = Some(value),
                "--description" => options.description = Some(value),
                "--depends-on" => options.depends_on = split_ids(&value),
                "--status" => options.status = Some(value),
                _ => bail!("알 수 없는 옵션 {name}"),
            }
        }
        Ok(options)
    }

    pub fn into_node(self, id: &str, status: Option<TaskStatus>) -> TaskNode {
        let mut node = TaskNode::new(id, self.title.unwrap_or_else(|| id.to_owned()));
        node.description = self.description.unwrap_or_default();
        node.depends_on = self.depends_on;
        node.status = status.unwrap_or_default();
        node
    }
}

fn split_ids(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pairs_and_dependency_lists() {
        let options = AddOptions::parse(&["--title", "Persist", "--depends-on", "canvas, layout"])
            .expect("valid options");
        assert_eq!(options.title.as_deref(), Some("Persist"));
        assert_eq!(options.depends_on, vec!["canvas", "layout"]);
    }

    #[test]
    fn rejects_a_name_without_value() {
        assert!(AddOptions::parse(&["--title"]).is_err());
    }
}
