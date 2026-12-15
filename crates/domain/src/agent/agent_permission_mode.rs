/// How much the agent may do without asking. Print mode has no one to ask, so whatever
/// needs approval under the chosen mode is refused.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentPermissionMode {
    /// Asks before every tool that changes something.
    #[default]
    Manual,
    /// Edits files without asking; still asks for other tools.
    AcceptEdits,
    /// A classifier approves safe actions in the user's place.
    Auto,
    /// Runs every tool without asking.
    BypassPermissions,
}

impl AgentPermissionMode {
    pub const ALL: [Self; 4] = [
        Self::Manual,
        Self::AcceptEdits,
        Self::Auto,
        Self::BypassPermissions,
    ];

    /// The value of `claude --permission-mode`.
    pub fn cli_value(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::AcceptEdits => "acceptEdits",
            Self::Auto => "auto",
            Self::BypassPermissions => "bypassPermissions",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Manual => "승인 요청",
            Self::AcceptEdits => "편집 허용",
            Self::Auto => "대신 승인",
            Self::BypassPermissions => "전체 액세스",
        }
    }

    /// What the mode means for a turn sent from here, where no one can answer a prompt.
    pub fn description(self) -> &'static str {
        match self {
            Self::Manual => "승인이 필요한 도구는 실행하지 않습니다",
            Self::AcceptEdits => "파일 편집은 실행하고, 다른 도구는 실행하지 않습니다",
            Self::Auto => "안전하다고 판단한 도구만 대신 승인해서 실행합니다",
            Self::BypassPermissions => "모든 도구를 묻지 않고 실행합니다",
        }
    }

    /// Whether the mode runs tools nobody reviewed, so the UI should warn.
    pub fn is_unguarded(self) -> bool {
        match self {
            Self::BypassPermissions => true,
            Self::Manual | Self::AcceptEdits | Self::Auto => false,
        }
    }
}
