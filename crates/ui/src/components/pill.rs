use gpui::{
    Animation, AnimationExt as _, App, IntoElement, RenderOnce, SharedString, Window, div,
    prelude::*, pulsating_between,
};

use crate::motion::{LIVE_PULSE, LIVE_PULSE_FPS};
use crate::semantic::h_flex;
use crate::theme::{self, Tone};

/// A small rounded label with a colored dot, like "● Connected".
#[derive(IntoElement)]
pub struct Pill {
    label: SharedString,
    tone: Tone,
    is_live: bool,
}

impl Pill {
    pub fn new(label: impl Into<SharedString>, tone: Tone) -> Self {
        Self {
            label: label.into(),
            tone,
            is_live: false,
        }
    }

    /// Breathes the dot, for something happening right now (a session writing, a reply
    /// streaming). A status that only says "in progress" stays still.
    pub fn live(mut self) -> Self {
        self.is_live = true;
        self
    }
}

impl Pill {
    fn render_dot(&self) -> gpui::AnyElement {
        let dot = div()
            .size_1p5()
            .rounded_full()
            .bg(theme::tone_color(self.tone));
        if !self.is_live {
            return dot.into_any_element();
        }
        dot.with_animation(
            "live-pulse",
            Animation::new(LIVE_PULSE)
                .repeat_synced()
                .with_max_fps(LIVE_PULSE_FPS)
                .with_easing(pulsating_between(0.35, 1.)),
            |dot, opacity| dot.opacity(opacity),
        )
        .into_any_element()
    }
}

impl RenderOnce for Pill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        h_flex()
            .flex_shrink_0()
            .items_center()
            .gap_1p5()
            .px_2()
            .py_0p5()
            .rounded_full()
            .bg(theme::tone_soft(self.tone))
            .text_xs()
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(theme::tone_color(self.tone))
            .child(self.render_dot())
            .child(self.label)
    }
}
