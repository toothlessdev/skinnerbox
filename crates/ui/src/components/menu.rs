use gpui::{
    Anchor, AnyElement, App, ElementId, IntoElement, MouseDownEvent, RenderOnce, SharedString,
    Window, anchored, deferred, div, point, prelude::*, px,
};

use super::menu_item::MenuItem;
use crate::semantic::v_flex;
use crate::theme;

type DismissHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;

/// Which way a menu grows from the corner it hangs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAlign {
    /// The menu's left edge lines up with the trigger's left edge.
    Start,
    /// The menu's right edge lines up with the trigger's right edge.
    End,
}

/// Whether the menu opens above its anchor (a composer at the bottom) or below it (a
/// field in a dialog).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuDirection {
    Up,
    Down,
}

/// A list of choices that opens above its trigger and closes on a press outside it.
///
/// Put it in a zero-size absolute box at the trigger's top-left (`Start`) or top-right
/// (`End`) corner. It is painted after everything else, so a scrolling or clipped parent
/// does not cut it off.
#[derive(IntoElement)]
pub struct Menu {
    id: ElementId,
    label: SharedString,
    align: MenuAlign,
    direction: MenuDirection,
    items: Vec<MenuItem>,
    footer: Option<AnyElement>,
    on_dismiss: Option<DismissHandler>,
}

impl Menu {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            align: MenuAlign::Start,
            direction: MenuDirection::Up,
            items: Vec::new(),
            footer: None,
            on_dismiss: None,
        }
    }

    pub fn align(mut self, align: MenuAlign) -> Self {
        self.align = align;
        self
    }

    /// Opens below the anchor instead: put it at the bottom-left of the field.
    pub fn drop_down(mut self) -> Self {
        self.direction = MenuDirection::Down;
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// A row under the items, separated by a rule, for a setting that goes with them.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Called on a mouse press anywhere outside the menu.
    pub fn on_dismiss(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_dismiss = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Menu {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (anchor, offset_y) = match (self.direction, self.align) {
            (MenuDirection::Up, MenuAlign::Start) => (Anchor::BottomLeft, px(-8.)),
            (MenuDirection::Up, MenuAlign::End) => (Anchor::BottomRight, px(-8.)),
            (MenuDirection::Down, MenuAlign::Start) => (Anchor::TopLeft, px(6.)),
            (MenuDirection::Down, MenuAlign::End) => (Anchor::TopRight, px(6.)),
        };
        let panel = v_flex()
            .id(self.id)
            .role(gpui::Role::Menu)
            .aria_label(self.label)
            .occlude()
            .w(px(320.))
            .p_1p5()
            .gap_0p5()
            .border_1()
            .border_color(theme::border())
            .rounded_xl()
            .bg(theme::surface())
            .shadow_lg()
            .font_family(theme::SANS)
            .when_some(self.on_dismiss, |this, handler| {
                this.on_mouse_down_out(handler)
            })
            .children(self.items)
            .when_some(self.footer, |this, footer| {
                this.child(div().h(px(1.)).my_1().bg(theme::border()))
                    .child(footer)
            });

        deferred(
            anchored()
                .anchor(anchor)
                .offset(point(px(0.), offset_y))
                .snap_to_window_with_margin(px(8.))
                .child(panel),
        )
        .with_priority(1)
    }
}
