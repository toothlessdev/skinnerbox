/// Which model answers. `Default` leaves the choice to the agent's own settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentModel {
    #[default]
    Default,
    Opus,
    Fable,
    Sonnet,
    Haiku,
}

impl AgentModel {
    pub const ALL: [Self; 5] = [
        Self::Default,
        Self::Opus,
        Self::Fable,
        Self::Sonnet,
        Self::Haiku,
    ];

    /// The alias for `claude --model`, which resolves to the latest model of the family.
    pub fn cli_value(self) -> Option<&'static str> {
        match self {
            Self::Default => None,
            Self::Opus => Some("opus"),
            Self::Fable => Some("fable"),
            Self::Sonnet => Some("sonnet"),
            Self::Haiku => Some("haiku"),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "기본 모델",
            Self::Opus => "Opus",
            Self::Fable => "Fable",
            Self::Sonnet => "Sonnet",
            Self::Haiku => "Haiku",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Default => "Claude Code 설정에 정한 모델을 씁니다",
            Self::Opus => "복잡한 작업과 일상 작업",
            Self::Fable => "가장 어려운 문제",
            Self::Sonnet => "단순한 작업을 효율적으로",
            Self::Haiku => "가장 빠른 답",
        }
    }
}
