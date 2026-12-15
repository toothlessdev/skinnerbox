use gpui::{
    App, ElementId, IntoElement, MouseDownEvent, RenderOnce, SharedString, Window, prelude::*, rems,
};

use super::icon::{Icon, IconName};
use crate::semantic::h_flex;
use crate::theme::{self, Tone};

type PressHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;

/// The quiet button that opens a `Menu`: icon, current value, chevron.
///
/// It reacts on mouse down, the same event the open menu closes on, so the parent can tell
/// "pressed the trigger of the menu that just closed" from "pressed it to open".
#[derive(IntoElement)]
pub struct MenuTrigger {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    tone: Tone,
    is_open: bool,
    on_press: Option<PressHandler>,
}

impl MenuTrigger {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            tone: Tone::Neutral,
            is_open: false,
            on_press: None,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn on_press(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_press = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for MenuTrigger {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let color = match self.tone {
            Tone::Warning | Tone::Danger => theme::tone_color(self.tone),
            Tone::Neutral | Tone::Running | Tone::Success => theme::text_muted(),
        };
        h_flex()
            .id(self.id)
            .role(gpui::Role::Button)
            .aria_label(self.label.clone())
            .flex_shrink_0()
            .gap_1()
            .h_8()
            .px_2()
            .rounded_lg()
            .text_sm()
            .text_color(color)
            .cursor_pointer()
            .when(self.is_open, |this| this.bg(theme::ring()))
            .hover(|style| style.bg(theme::ring()))
            .when_some(self.on_press, |this, handler| {
                this.on_mouse_down(gpui::MouseButton::Left, handler)
            })
            .children(
                self.icon
                    .map(|icon| Icon::new(icon).size(rems(1.)).color(color)),
            )
            .child(self.label)
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(rems(0.875))
                    .color(color),
            )
    }
}
