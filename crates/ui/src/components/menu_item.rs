use gpui::{
    App, ClickEvent, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*,
    rems,
};

use super::icon::{Icon, IconName};
use crate::semantic::{h_flex, v_flex};
use crate::theme::{self, Tone};

type SelectHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One choice in a `Menu`: an optional icon, a label, an optional second line, and a check
/// when it is the current choice.
#[derive(IntoElement)]
pub struct MenuItem {
    id: ElementId,
    label: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
    tone: Tone,
    is_selected: bool,
    on_select: Option<SelectHandler>,
}

impl MenuItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            icon: None,
            tone: Tone::Neutral,
            is_selected: false,
            on_select: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `Tone::Warning` colors the label, for a choice that lowers a safeguard.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for MenuItem {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let label_color = match self.tone {
            Tone::Warning | Tone::Danger => theme::tone_color(self.tone),
            Tone::Neutral | Tone::Running | Tone::Success => theme::text(),
        };
        let text = v_flex()
            .flex_1()
            .min_w_0()
            .gap_0p5()
            .child(
                div()
                    .text_sm()
                    .text_color(label_color)
                    .child(self.label.clone()),
            )
            .children(self.description.map(|description| {
                div()
                    .text_xs()
                    .text_color(theme::text_muted())
                    .child(description)
            }));

        h_flex()
            .id(self.id)
            .role(gpui::Role::MenuItemRadio)
            .aria_label(self.label)
            .gap_2p5()
            .px_2p5()
            .py_2()
            .rounded_lg()
            .cursor_pointer()
            .when(self.is_selected, |this| this.bg(theme::ring()))
            .hover(|style| style.bg(theme::ring()))
            .when_some(self.on_select, |this, handler| this.on_click(handler))
            .children(
                self.icon
                    .map(|icon| Icon::new(icon).size(rems(1.)).color(label_color)),
            )
            .child(text)
            .when(self.is_selected, |this| {
                this.child(
                    Icon::new(IconName::Check)
                        .size(rems(1.))
                        .color(theme::text()),
                )
            })
    }
}
