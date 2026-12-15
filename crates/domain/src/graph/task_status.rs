use serde::{Deserialize, Serialize};

/// Progress of one task, in the order a task usually moves through.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    #[default]
    Todo,
    InProgress,
    Blocked,
    Done,
    Failed,
}

impl TaskStatus {
    pub const ALL: [Self; 5] = [
        Self::InProgress,
        Self::Blocked,
        Self::Failed,
        Self::Todo,
        Self::Done,
    ];

    /// The name used in the graph file and on the command line.
    pub fn key(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::InProgress => "in_progress",
            Self::Blocked => "blocked",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Todo => "대기",
            Self::InProgress => "진행 중",
            Self::Blocked => "막힘",
            Self::Done => "완료",
            Self::Failed => "실패",
        }
    }
}
