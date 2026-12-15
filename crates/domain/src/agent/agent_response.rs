/// How a turn ended: the final text, and what it took.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentResponse {
    pub session_id: Option<String>,
    pub is_error: bool,
    pub result_text: String,
    pub duration_ms: Option<u64>,
    pub cost_usd: Option<f64>,
}
