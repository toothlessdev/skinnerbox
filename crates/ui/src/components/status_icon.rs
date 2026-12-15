use gpui::{
    Animation, AnimationExt as _, App, IntoElement, Rems, RenderOnce, Window, div, prelude::*,
    pulsating_between, rems,
};

use crate::motion::{LIVE_PULSE, LIVE_PULSE_FPS};
use crate::semantic::h_flex;
use crate::theme::{self, Tone};

/// A round status mark like a CI job's: check, ring, cross or dot.
#[derive(IntoElement)]
pub struct StatusIcon {
    tone: Tone,
    size: Rems,
}

impl StatusIcon {
    pub fn new(tone: Tone) -> Self {
        Self {
            tone,
            size: rems(1.),
        }
    }

    pub fn size(mut self, size: Rems) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for StatusIcon {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let color = theme::tone_color(self.tone);
        let glyph = match self.tone {
            Tone::Success => "✓",
            Tone::Danger => "✕",
            Tone::Warning => "!",
            Tone::Running | Tone::Neutral => "",
        };
        let is_filled = matches!(self.tone, Tone::Success | Tone::Danger | Tone::Warning);

        h_flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .size(self.size)
            .rounded_full()
            .border_2()
            .border_color(color)
            .when(is_filled, |this| this.bg(color))
            .when(self.tone == Tone::Neutral, |this| {
                this.border_dashed().border_color(theme::text_subtle())
            })
            .text_size(self.size * 0.62)
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme::surface())
            .child(glyph)
            .when(self.tone == Tone::Running, |this| {
                // The center breathes while the task runs, in step with every other one.
                this.child(
                    div()
                        .size(self.size * 0.32)
                        .rounded_full()
                        .bg(color)
                        .with_animation(
                            "running-pulse",
                            Animation::new(LIVE_PULSE)
                                .repeat_synced()
                                .with_max_fps(LIVE_PULSE_FPS)
                                .with_easing(pulsating_between(0.35, 1.)),
                            |dot, opacity| dot.opacity(opacity),
                        ),
                )
            })
    }
}
