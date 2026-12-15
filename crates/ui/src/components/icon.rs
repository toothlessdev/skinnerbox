use gpui::{App, IntoElement, Rems, RenderOnce, Rgba, Window, prelude::*, rems, svg};

use crate::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconName {
    ArrowUp,
    Check,
    ChevronDown,
    ChevronRight,
    Close,
    Copy,
    FilePen,
    Hand,
    Layers,
    MessagePlus,
    Minus,
    Plus,
    Scan,
    ShieldAlert,
    ShieldCheck,
}

impl IconName {
    fn path(self) -> &'static str {
        match self {
            Self::ArrowUp => "icons/arrow-up.svg",
            Self::Check => "icons/check.svg",
            Self::ChevronDown => "icons/chevron-down.svg",
            Self::ChevronRight => "icons/chevron-right.svg",
            Self::Close => "icons/close.svg",
            Self::Copy => "icons/copy.svg",
            Self::FilePen => "icons/file-pen.svg",
            Self::Hand => "icons/hand.svg",
            Self::Layers => "icons/layers.svg",
            Self::MessagePlus => "icons/message-plus.svg",
            Self::Minus => "icons/minus.svg",
            Self::Plus => "icons/plus.svg",
            Self::Scan => "icons/scan.svg",
            Self::ShieldAlert => "icons/shield-alert.svg",
            Self::ShieldCheck => "icons/shield-check.svg",
        }
    }
}

/// A line icon from `ui/assets/icons`, tinted with the text color.
#[derive(IntoElement)]
pub struct Icon {
    name: IconName,
    size: Rems,
    color: Rgba,
}

impl Icon {
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            size: rems(1.),
            color: theme::text(),
        }
    }

    pub fn size(mut self, size: Rems) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Rgba) -> Self {
        self.color = color;
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        svg()
            .flex_shrink_0()
            .size(self.size)
            .text_color(self.color)
            .path(self.name.path())
    }
}
