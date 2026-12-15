use gpui::{
    App, ClickEvent, ElementId, IntoElement, RenderOnce, SharedString, Window, prelude::*, rems,
};

use super::icon::{Icon, IconName};
use crate::semantic::h_flex;
use crate::theme;

/// A label button is a rounded rectangle; an icon button can be a circle instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonShape {
    Rounded,
    Circle,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
}

/// A text or icon button. Primary is the blue action, secondary the gray one beside it.
/// An icon button still takes a label: screen readers announce it.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    leading_icon: Option<IconName>,
    variant: ButtonVariant,
    shape: ButtonShape,
    is_disabled: bool,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            leading_icon: None,
            variant: ButtonVariant::Secondary,
            shape: ButtonShape::Rounded,
            is_disabled: false,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.shape = shape;
        self
    }

    /// Shows `icon` in a square button instead of the label.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Shows `icon` before the label, in a full-width row like a sidebar item.
    pub fn icon_label(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    pub fn disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (background, text_color) = match self.variant {
            ButtonVariant::Primary => (theme::accent(), theme::surface()),
            ButtonVariant::Secondary => (theme::ring(), theme::text()),
            ButtonVariant::Ghost => (gpui::transparent_black().into(), theme::text_muted()),
        };
        let handler = self.on_click.filter(|_| !self.is_disabled);

        let content = match self.icon {
            Some(icon) => Icon::new(icon)
                .size(rems(1.))
                .color(text_color)
                .into_any_element(),
            None => h_flex()
                .gap_2()
                .children(
                    self.leading_icon
                        .map(|icon| Icon::new(icon).size(rems(1.)).color(text_color)),
                )
                .child(self.label.clone())
                .into_any_element(),
        };
        let is_row = self.leading_icon.is_some();

        h_flex()
            .id(self.id)
            .role(gpui::Role::Button)
            .aria_label(self.label)
            .flex_shrink_0()
            .h_8()
            .map(|this| match (self.icon, is_row) {
                (Some(_), _) => this.justify_center().w_8(),
                (None, true) => this.justify_start().w_full().px_3(),
                (None, false) => this.justify_center().px_3(),
            })
            .map(|this| match self.shape {
                ButtonShape::Rounded => this.rounded_lg(),
                ButtonShape::Circle => this.rounded_full(),
            })
            .bg(background)
            .text_sm()
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(text_color)
            .when(self.is_disabled, |this| this.opacity(0.5))
            .when(!self.is_disabled, |this| {
                this.cursor_pointer().hover(|style| match self.variant {
                    ButtonVariant::Ghost => style.bg(theme::ring()),
                    ButtonVariant::Primary | ButtonVariant::Secondary => style.opacity(0.85),
                })
            })
            .when_some(handler, |this, handler| this.on_click(handler))
            .child(content)
    }
}
