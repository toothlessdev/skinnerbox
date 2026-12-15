/// How long the model may think. `Default` leaves it to the agent's own settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentEffort {
    #[default]
    Default,
    Low,
    Medium,
    High,
    ExtraHigh,
    Max,
}

impl AgentEffort {
    pub const ALL: [Self; 6] = [
        Self::Default,
        Self::Low,
        Self::Medium,
        Self::High,
        Self::ExtraHigh,
        Self::Max,
    ];

    /// The value of `claude --effort`.
    pub fn cli_value(self) -> Option<&'static str> {
        match self {
            Self::Default => None,
            Self::Low => Some("low"),
            Self::Medium => Some("medium"),
            Self::High => Some("high"),
            Self::ExtraHigh => Some("xhigh"),
            Self::Max => Some("max"),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "기본",
            Self::Low => "낮음",
            Self::Medium => "중간",
            Self::High => "높음",
            Self::ExtraHigh => "매우 높음",
            Self::Max => "최대",
        }
    }
}
