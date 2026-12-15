//! Layout and landmark elements.
//!
//! GPUI has no HTML tags: every box is a `div`. These helpers name what a box is, the way
//! `<header>` or `<nav>` would. The landmark ones also give it an accessibility role, so a
//! screen reader (and the accessibility inspector) can tell the parts of a screen apart.
//! A role needs an element id, so those helpers take one.

use gpui::{Div, ElementId, Role, SharedString, Stateful, div, prelude::*};

/// Children side by side, centered on the cross axis.
pub fn h_flex() -> Div {
    div().flex().flex_row().items_center()
}

/// Children stacked top to bottom.
pub fn v_flex() -> Div {
    div().flex().flex_col()
}

fn landmark(base: Div, id: impl Into<ElementId>, role: Role) -> Stateful<Div> {
    base.id(id).role(role)
}

/// A named part of a screen, like `<section aria-label>`.
pub fn region(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    landmark(v_flex(), id, Role::Region).aria_label(label)
}

/// The top row of a region: title, status, close button.
pub fn header(id: impl Into<ElementId>) -> Stateful<Div> {
    landmark(h_flex(), id, Role::Header)
}

/// The bottom row of a region.
pub fn footer(id: impl Into<ElementId>) -> Stateful<Div> {
    landmark(h_flex(), id, Role::Footer)
}

pub fn heading(id: impl Into<ElementId>) -> Stateful<Div> {
    landmark(div(), id, Role::Heading)
}

pub fn paragraph(id: impl Into<ElementId>) -> Stateful<Div> {
    landmark(div(), id, Role::Paragraph)
}

/// Links that move between places, like a breadcrumb.
pub fn nav(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    landmark(h_flex(), id, Role::Navigation).aria_label(label)
}

/// A row of controls that act on what is beside it.
pub fn toolbar(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    landmark(h_flex(), id, Role::Toolbar).aria_label(label)
}

/// A side panel about the main content, like `<aside>`.
pub fn aside(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    landmark(v_flex(), id, Role::Complementary).aria_label(label)
}

/// A self-contained item, like one card on a board.
pub fn article(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    landmark(v_flex(), id, Role::Article).aria_label(label)
}

pub fn list(id: impl Into<ElementId>) -> Stateful<Div> {
    landmark(v_flex(), id, Role::List)
}

pub fn list_item(id: impl Into<ElementId>) -> Stateful<Div> {
    landmark(div(), id, Role::ListItem)
}

/// Messages that arrive over time, like a chat.
pub fn log(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    landmark(v_flex(), id, Role::Log).aria_label(label)
}

/// A short live summary, like counts or progress.
pub fn status(id: impl Into<ElementId>) -> Stateful<Div> {
    landmark(h_flex(), id, Role::Status)
}
