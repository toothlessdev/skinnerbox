use std::rc::Rc;

use gpui::{App, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, rems};
use skinnerbox_ui::components::icon::{Icon, IconName};
use skinnerbox_ui::semantic::toolbar;
use skinnerbox_ui::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoomCommand {
    In,
    Out,
    Reset,
}

pub type ZoomHandler = Rc<dyn Fn(ZoomCommand, &mut Window, &mut App)>;

/// The +, −, reset stack in the canvas corner, with the current zoom.
#[derive(IntoElement)]
pub struct ZoomControls {
    zoom: f32,
    on_command: ZoomHandler,
}

impl ZoomControls {
    pub fn new(zoom: f32, on_command: ZoomHandler) -> Self {
        Self { zoom, on_command }
    }
}

impl RenderOnce for ZoomControls {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let commands = [
            (ZoomCommand::In, IconName::Plus, "확대"),
            (ZoomCommand::Out, IconName::Minus, "축소"),
            (ZoomCommand::Reset, IconName::Scan, "처음 배율로"),
        ];
        let percent: SharedString = format!("{:.0}%", self.zoom * 100.).into();

        toolbar("zoom-controls", "확대 · 축소")
            .gap_1()
            .p_1()
            .border_1()
            .border_color(theme::border())
            .rounded_lg()
            .bg(theme::surface())
            .children(commands.into_iter().map(|(command, icon, label)| {
                let on_command = self.on_command.clone();
                div()
                    .id(label)
                    .role(gpui::Role::Button)
                    .aria_label(label)
                    .flex()
                    .items_center()
                    .justify_center()
                    .size_7()
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|style| style.bg(theme::ring()))
                    .on_click(move |_, window, cx| on_command(command, window, cx))
                    .child(Icon::new(icon).size(rems(1.)).color(theme::text_muted()))
            }))
            .child(
                div()
                    .w_10()
                    .font_family(theme::MONO)
                    .text_xs()
                    .text_color(theme::text_subtle())
                    .child(percent),
            )
    }
}
