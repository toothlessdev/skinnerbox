use skinnerbox_domain::graph::TaskStatus;
use skinnerbox_ui::theme::Tone;

pub fn status_tone(status: TaskStatus) -> Tone {
    match status {
        TaskStatus::Todo => Tone::Neutral,
        TaskStatus::InProgress => Tone::Running,
        TaskStatus::Blocked => Tone::Warning,
        TaskStatus::Done => Tone::Success,
        TaskStatus::Failed => Tone::Danger,
    }
}
