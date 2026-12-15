//! Light theme: off-white canvas, white cards inside a soft outer ring, one blue accent.

use gpui::{Rgba, rgb, rgba};

pub const SANS: &str = ".SystemUIFont";
pub const MONO: &str = "Menlo";

/// What a status means to the reader, independent of any domain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Running,
    Success,
    Warning,
    Danger,
}

pub fn tone_color(tone: Tone) -> Rgba {
    match tone {
        Tone::Neutral => text_subtle(),
        Tone::Running => accent(),
        Tone::Success => rgb(0x1f9d55),
        Tone::Warning => rgb(0xd97706),
        Tone::Danger => rgb(0xe5484d),
    }
}

pub fn tone_soft(tone: Tone) -> Rgba {
    match tone {
        Tone::Neutral => rgb(0xf1f1f1),
        Tone::Running => rgb(0xe8f4fe),
        Tone::Success => rgb(0xe7f6ec),
        Tone::Warning => rgb(0xfdf3e3),
        Tone::Danger => rgb(0xfdecec),
    }
}

pub fn canvas() -> Rgba {
    rgb(0xfafafa)
}

pub fn canvas_dot() -> Rgba {
    rgb(0xdedede)
}

pub fn surface() -> Rgba {
    rgb(0xffffff)
}

pub fn surface_muted() -> Rgba {
    rgb(0xf8f8f8)
}

pub fn ring() -> Rgba {
    rgb(0xf3f3f3)
}

pub fn ring_border() -> Rgba {
    rgb(0xe9e9e9)
}

pub fn border() -> Rgba {
    rgb(0xe4e4e4)
}

pub fn edge() -> Rgba {
    rgb(0xd4d4d4)
}

pub fn text() -> Rgba {
    rgb(0x1a1a1a)
}

pub fn text_muted() -> Rgba {
    rgb(0x666666)
}

/// Secondary labels. 4.5:1 on white, the floor for small text.
pub fn text_subtle() -> Rgba {
    rgb(0x767676)
}

pub fn accent() -> Rgba {
    rgb(0x38aef5)
}

pub fn accent_ring() -> Rgba {
    rgba(0x38aef533)
}

pub fn selection() -> Rgba {
    rgba(0x38aef540)
}

/// Dims the screen under a dialog.
pub fn scrim() -> Rgba {
    rgba(0x00000040)
}

pub fn shadow() -> Rgba {
    rgba(0x0000000f)
}

/// Kept for screens that have not moved to the light palette.
pub fn background() -> Rgba {
    canvas()
}

/// Kept for screens that have not moved to the light palette.
pub fn foreground() -> Rgba {
    text()
}
