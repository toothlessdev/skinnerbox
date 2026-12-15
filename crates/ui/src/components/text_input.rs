//! Multi-line text input that wraps to its width.
//!
//! Adapted from GPUI's `examples/input.rs` (Copyright Zed Industries, Apache-2.0):
//! the platform input handler, IME marking and selection logic come from there.
//! This version wraps lines, adds the macOS editing keys, Enter to submit, Shift-Enter
//! for a new line, a placeholder and the app's theme.

use std::ops::Range;

use gpui::{
    App, AvailableSpace, Bounds, ClipboardItem, Context, CursorStyle, ElementId,
    ElementInputHandler, Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable,
    GlobalElementId, KeyBinding, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PaintQuad, Pixels, Point, SharedString, Size, Style, TextRun, UTF16Selection,
    UnderlineStyle, Window, actions, div, fill, point, prelude::*, px, size,
};
use unicode_segmentation::UnicodeSegmentation;

use super::text_input_layout::TextInputLayout;
use crate::theme;

const KEY_CONTEXT: &str = "TextInput";
/// Past this many rows the input scrolls instead of growing.
const MAX_HEIGHT: Pixels = px(200.);

actions!(
    text_input,
    [
        Backspace,
        Delete,
        DeleteWordLeft,
        DeleteWordRight,
        DeleteToRowStart,
        Left,
        Right,
        Up,
        Down,
        WordLeft,
        WordRight,
        RowStart,
        RowEnd,
        TextStart,
        TextEnd,
        SelectLeft,
        SelectRight,
        SelectUp,
        SelectDown,
        SelectWordLeft,
        SelectWordRight,
        SelectRowStart,
        SelectRowEnd,
        SelectTextStart,
        SelectTextEnd,
        SelectAll,
        ShowCharacterPalette,
        Paste,
        Cut,
        Copy,
        Submit,
        Newline,
    ]
);

/// Key bindings for every `TextInput`, the way macOS text fields take them. Bind them once
/// when the app starts.
pub fn key_bindings() -> Vec<KeyBinding> {
    let context = Some(KEY_CONTEXT);
    vec![
        KeyBinding::new("backspace", Backspace, context),
        KeyBinding::new("delete", Delete, context),
        KeyBinding::new("alt-backspace", DeleteWordLeft, context),
        KeyBinding::new("alt-delete", DeleteWordRight, context),
        KeyBinding::new("cmd-backspace", DeleteToRowStart, context),
        KeyBinding::new("left", Left, context),
        KeyBinding::new("right", Right, context),
        KeyBinding::new("up", Up, context),
        KeyBinding::new("down", Down, context),
        KeyBinding::new("alt-left", WordLeft, context),
        KeyBinding::new("alt-right", WordRight, context),
        KeyBinding::new("cmd-left", RowStart, context),
        KeyBinding::new("cmd-right", RowEnd, context),
        KeyBinding::new("ctrl-a", RowStart, context),
        KeyBinding::new("ctrl-e", RowEnd, context),
        KeyBinding::new("cmd-up", TextStart, context),
        KeyBinding::new("cmd-down", TextEnd, context),
        KeyBinding::new("home", TextStart, context),
        KeyBinding::new("end", TextEnd, context),
        KeyBinding::new("shift-left", SelectLeft, context),
        KeyBinding::new("shift-right", SelectRight, context),
        KeyBinding::new("shift-up", SelectUp, context),
        KeyBinding::new("shift-down", SelectDown, context),
        KeyBinding::new("shift-alt-left", SelectWordLeft, context),
        KeyBinding::new("shift-alt-right", SelectWordRight, context),
        KeyBinding::new("shift-cmd-left", SelectRowStart, context),
        KeyBinding::new("shift-cmd-right", SelectRowEnd, context),
        KeyBinding::new("shift-cmd-up", SelectTextStart, context),
        KeyBinding::new("shift-cmd-down", SelectTextEnd, context),
        KeyBinding::new("shift-home", SelectTextStart, context),
        KeyBinding::new("shift-end", SelectTextEnd, context),
        KeyBinding::new("cmd-a", SelectAll, context),
        KeyBinding::new("cmd-v", Paste, context),
        KeyBinding::new("cmd-c", Copy, context),
        KeyBinding::new("cmd-x", Cut, context),
        KeyBinding::new("ctrl-cmd-space", ShowCharacterPalette, context),
        KeyBinding::new("enter", Submit, context),
        KeyBinding::new("shift-enter", Newline, context),
    ]
}

/// Where a caret motion goes, from the caret.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Motion {
    Left,
    Right,
    Up,
    Down,
    WordLeft,
    WordRight,
    RowStart,
    RowEnd,
    TextStart,
    TextEnd,
}

pub enum TextInputEvent {
    Submitted(SharedString),
}

/// Whether the input draws its own box or sits inside one its parent draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputFrame {
    Boxed,
    Bare,
}

pub struct TextInput {
    frame: InputFrame,
    focus_handle: FocusHandle,
    content: SharedString,
    placeholder: SharedString,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_layout: Option<TextInputLayout>,
    last_bounds: Option<Bounds<Pixels>>,
    is_selecting: bool,
}

impl EventEmitter<TextInputEvent> for TextInput {}

impl TextInput {
    pub fn new(placeholder: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        Self {
            frame: InputFrame::Boxed,
            focus_handle: cx.focus_handle(),
            content: SharedString::default(),
            placeholder: placeholder.into(),
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_layout: None,
            last_bounds: None,
            is_selecting: false,
        }
    }

    pub fn frame(mut self, frame: InputFrame) -> Self {
        self.frame = frame;
        self
    }

    pub fn text(&self) -> SharedString {
        self.content.clone()
    }

    pub fn clear(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.content = SharedString::default();
        self.selected_range = 0..0;
        self.selection_reversed = false;
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn submit(&mut self, _: &Submit, _window: &mut Window, cx: &mut Context<Self>) {
        let text = self.content.trim();
        if text.is_empty() {
            return;
        }
        cx.emit(TextInputEvent::Submitted(text.to_owned().into()));
    }

    /// Where `motion` takes the caret.
    fn motion_target(&self, motion: Motion) -> usize {
        let cursor = self.cursor_offset();
        let layout = self
            .last_layout
            .as_ref()
            .filter(|layout| layout.text == self.content);
        match (motion, layout) {
            (Motion::Left, _) => self.previous_boundary(cursor),
            (Motion::Right, _) => self.next_boundary(cursor),
            (Motion::WordLeft, _) => self.previous_word_start(cursor),
            (Motion::WordRight, _) => self.next_word_end(cursor),
            (Motion::Up, Some(layout)) => layout.offset_rows_away(cursor, -1),
            (Motion::Down, Some(layout)) => layout.offset_rows_away(cursor, 1),
            (Motion::RowStart, Some(layout)) => layout.row_start(cursor),
            (Motion::RowEnd, Some(layout)) => layout.row_end(cursor),
            (Motion::Up | Motion::RowStart | Motion::TextStart, _) => 0,
            (Motion::Down | Motion::RowEnd | Motion::TextEnd, _) => self.content.len(),
        }
    }

    /// Moves the caret. Left and Right with a selection collapse it to that side instead.
    fn move_by(&mut self, motion: Motion, window: &mut Window, cx: &mut Context<Self>) {
        let has_selection = !self.selected_range.is_empty();
        let target = match motion {
            Motion::Left if has_selection => self.selected_range.start,
            Motion::Right if has_selection => self.selected_range.end,
            Motion::Left
            | Motion::Right
            | Motion::Up
            | Motion::Down
            | Motion::WordLeft
            | Motion::WordRight
            | Motion::RowStart
            | Motion::RowEnd
            | Motion::TextStart
            | Motion::TextEnd => self.motion_target(motion),
        };
        self.move_to(target, window, cx);
    }

    fn select_by(&mut self, motion: Motion, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.motion_target(motion), window, cx);
    }

    /// Deletes the selection, or from the caret to where `motion` goes.
    fn delete_by(&mut self, motion: Motion, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.select_by(motion, window, cx);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        self.move_by(Motion::Left, window, cx);
    }

    fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        self.move_by(Motion::Right, window, cx);
    }

    fn up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        self.move_by(Motion::Up, window, cx);
    }

    fn down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        self.move_by(Motion::Down, window, cx);
    }

    fn word_left(&mut self, _: &WordLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.move_by(Motion::WordLeft, window, cx);
    }

    fn word_right(&mut self, _: &WordRight, window: &mut Window, cx: &mut Context<Self>) {
        self.move_by(Motion::WordRight, window, cx);
    }

    fn row_start(&mut self, _: &RowStart, window: &mut Window, cx: &mut Context<Self>) {
        self.move_by(Motion::RowStart, window, cx);
    }

    fn row_end(&mut self, _: &RowEnd, window: &mut Window, cx: &mut Context<Self>) {
        self.move_by(Motion::RowEnd, window, cx);
    }

    fn text_start(&mut self, _: &TextStart, window: &mut Window, cx: &mut Context<Self>) {
        self.move_by(Motion::TextStart, window, cx);
    }

    fn text_end(&mut self, _: &TextEnd, window: &mut Window, cx: &mut Context<Self>) {
        self.move_by(Motion::TextEnd, window, cx);
    }

    fn select_left(&mut self, _: &SelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.select_by(Motion::Left, window, cx);
    }

    fn select_right(&mut self, _: &SelectRight, window: &mut Window, cx: &mut Context<Self>) {
        self.select_by(Motion::Right, window, cx);
    }

    fn select_up(&mut self, _: &SelectUp, window: &mut Window, cx: &mut Context<Self>) {
        self.select_by(Motion::Up, window, cx);
    }

    fn select_down(&mut self, _: &SelectDown, window: &mut Window, cx: &mut Context<Self>) {
        self.select_by(Motion::Down, window, cx);
    }

    fn select_word_left(
        &mut self,
        _: &SelectWordLeft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_by(Motion::WordLeft, window, cx);
    }

    fn select_word_right(
        &mut self,
        _: &SelectWordRight,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_by(Motion::WordRight, window, cx);
    }

    fn select_row_start(
        &mut self,
        _: &SelectRowStart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_by(Motion::RowStart, window, cx);
    }

    fn select_row_end(&mut self, _: &SelectRowEnd, window: &mut Window, cx: &mut Context<Self>) {
        self.select_by(Motion::RowEnd, window, cx);
    }

    fn select_text_start(
        &mut self,
        _: &SelectTextStart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_by(Motion::TextStart, window, cx);
    }

    fn select_text_end(&mut self, _: &SelectTextEnd, window: &mut Window, cx: &mut Context<Self>) {
        self.select_by(Motion::TextEnd, window, cx);
    }

    fn select_all(&mut self, _: &SelectAll, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, window, cx);
        self.select_to(self.content.len(), window, cx);
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        self.delete_by(Motion::Left, window, cx);
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        self.delete_by(Motion::Right, window, cx);
    }

    fn delete_word_left(
        &mut self,
        _: &DeleteWordLeft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.delete_by(Motion::WordLeft, window, cx);
    }

    fn delete_word_right(
        &mut self,
        _: &DeleteWordRight,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.delete_by(Motion::WordRight, window, cx);
    }

    fn delete_to_row_start(
        &mut self,
        _: &DeleteToRowStart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.delete_by(Motion::RowStart, window, cx);
    }

    fn newline(&mut self, _: &Newline, window: &mut Window, cx: &mut Context<Self>) {
        self.replace_text_in_range(None, "\n", window, cx);
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_selecting = true;
        let offset = self.index_for_mouse_position(event.position);
        if event.modifiers.shift {
            self.select_to(offset, window, cx);
            return;
        }
        self.move_to(offset, window, cx);
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _window: &mut Window, _: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            self.select_to(self.index_for_mouse_position(event.position), window, cx);
        }
    }

    fn show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        window.show_character_palette();
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.replace_text_in_range(None, &text, window, cx);
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            return;
        }
        let selected = self.content[self.selected_range.clone()].to_string();
        cx.write_to_clipboard(ClipboardItem::new_string(selected));
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            return;
        }
        let selected = self.content[self.selected_range.clone()].to_string();
        cx.write_to_clipboard(ClipboardItem::new_string(selected));
        self.replace_text_in_range(None, "", window, cx);
    }

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset;
        } else {
            self.selected_range.end = offset;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            return self.selected_range.start;
        }
        self.selected_range.end
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        let (Some(bounds), Some(layout)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return 0;
        };
        if self.content.is_empty() {
            return 0;
        }
        layout.offset_for_position(position - bounds.origin)
    }

    /// The start of the word before `offset`, skipping spaces and punctuation first.
    fn previous_word_start(&self, offset: usize) -> usize {
        self.content
            .split_word_bound_indices()
            .rev()
            .find(|(index, word)| *index < offset && is_word(word))
            .map_or(0, |(index, _)| index)
    }

    /// The end of the word after `offset`, skipping spaces and punctuation first.
    fn next_word_end(&self, offset: usize) -> usize {
        self.content
            .split_word_bound_indices()
            .map(|(index, word)| (index + word.len(), word))
            .find(|(end, word)| *end > offset && is_word(word))
            .map_or(self.content.len(), |(end, _)| end)
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;
        for character in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += character.len_utf16();
            utf8_offset += character.len_utf8();
        }
        utf8_offset
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;
        for character in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += character.len_utf8();
            utf16_offset += character.len_utf16();
        }
        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        let is_extended = true;
        self.content
            .grapheme_indices(is_extended)
            .rev()
            .find_map(|(index, _)| (index < offset).then_some(index))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        let is_extended = true;
        self.content
            .grapheme_indices(is_extended)
            .find_map(|(index, _)| (index > offset).then_some(index))
            .unwrap_or(self.content.len())
    }

    fn replace_range(&mut self, range: Range<usize>, new_text: &str) {
        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
    }

    fn target_range(&self, range_utf16: Option<&Range<usize>>) -> Range<usize> {
        range_utf16
            .map(|range| self.range_from_utf16(range))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone())
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_range = self.range_from_utf16(&range_utf16);
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.content.encode_utf16().count())
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.target_range(range_utf16.as_ref());
        self.replace_range(range.clone(), new_text);
        let cursor = range.start + new_text.len();
        self.selected_range = cursor..cursor;
        self.selection_reversed = false;
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.target_range(range_utf16.as_ref());
        self.replace_range(range.clone(), new_text);
        self.marked_range =
            (!new_text.is_empty()).then(|| range.start..range.start + new_text.len());

        let insertion_start_utf16 = self.offset_to_utf16(range.start);
        let inserted_length_utf16 = new_text.encode_utf16().count();
        let cursor = range.start + new_text.len();
        self.selected_range = new_selected_range_utf16.map_or(cursor..cursor, |selected| {
            self.range_from_utf16(
                &(insertion_start_utf16 + selected.start.min(inserted_length_utf16)
                    ..insertion_start_utf16 + selected.end.min(inserted_length_utf16)),
            )
        });
        self.selection_reversed = false;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.last_layout.as_ref()?;
        if layout.text != self.content {
            return None;
        }
        let range = self.range_from_utf16(&range_utf16);
        let (start, end) = (
            layout.position_for_offset(range.start),
            layout.position_for_offset(range.end),
        );
        Some(Bounds::from_corners(
            bounds.origin + start,
            bounds.origin + point(end.x, end.y + layout.line_height()),
        ))
    }

    fn selection_bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        self.bounds_for_range(range_utf16, bounds, window, cx)
            .into_iter()
            .collect()
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let local = self.last_bounds?.localize(&point)?;
        let layout = self.last_layout.as_ref()?;
        if layout.text != self.content {
            return None;
        }
        Some(self.offset_to_utf16(layout.offset_for_position(local)))
    }
}

/// Letters or digits: what a word motion stops at. Spaces and punctuation are skipped.
fn is_word(segment: &str) -> bool {
    segment.chars().any(char::is_alphanumeric)
}

struct TextElement {
    input: Entity<TextInput>,
}

struct PrepaintState {
    layout: Option<TextInputLayout>,
    cursor: Option<PaintQuad>,
    selections: Vec<PaintQuad>,
}

/// What to shape: the content, or the placeholder in the quiet color.
struct ShapeInput {
    text: SharedString,
    runs: Vec<TextRun>,
    font_size: Pixels,
    line_height: Pixels,
}

impl ShapeInput {
    fn new(input: &TextInput, window: &Window) -> Self {
        let style = window.text_style();
        let is_empty = input.content.is_empty();
        let text = if is_empty {
            input.placeholder.clone()
        } else {
            input.content.clone()
        };
        let run = TextRun {
            len: text.len(),
            font: style.font(),
            color: if is_empty {
                theme::text_subtle().into()
            } else {
                style.color
            },
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        Self {
            runs: TextElement::text_runs(input, &text, run),
            text,
            font_size: style.font_size.to_pixels(window.rem_size()),
            line_height: window.line_height(),
        }
    }

    fn shape(&self, wrap_width: Pixels, window: &Window) -> TextInputLayout {
        let lines = window
            .text_system()
            .shape_text(
                self.text.clone(),
                self.font_size,
                &self.runs,
                Some(wrap_width),
                None,
            )
            .unwrap_or_default();
        TextInputLayout::new(self.text.clone(), lines, self.line_height)
    }
}

impl TextElement {
    fn text_runs(input: &TextInput, display_text: &SharedString, run: TextRun) -> Vec<TextRun> {
        let Some(marked_range) = input.marked_range.as_ref() else {
            return vec![run];
        };
        let underline = Some(UnderlineStyle {
            color: Some(run.color),
            thickness: px(1.0),
            wavy: false,
        });
        [
            TextRun {
                len: marked_range.start,
                ..run.clone()
            },
            TextRun {
                len: marked_range.end - marked_range.start,
                underline,
                ..run.clone()
            },
            TextRun {
                len: display_text.len() - marked_range.end,
                ..run
            },
        ]
        .into_iter()
        .filter(|run| run.len > 0)
        .collect()
    }

    fn caret_quads(
        layout: &TextInputLayout,
        selected_range: &Range<usize>,
        cursor: usize,
        bounds: Bounds<Pixels>,
    ) -> (Vec<PaintQuad>, Option<PaintQuad>) {
        if selected_range.is_empty() {
            let position = layout.position_for_offset(cursor);
            let caret = Bounds::new(
                bounds.origin + position,
                size(px(1.5), layout.line_height()),
            );
            return (Vec::new(), Some(fill(caret, theme::accent())));
        }
        let selections = layout
            .selection_rects(selected_range.start, selected_range.end, bounds.size.width)
            .into_iter()
            .map(|rect| {
                let shifted = Bounds::new(bounds.origin + rect.origin, rect.size);
                fill(shifted, theme::selection())
            })
            .collect();
        (selections, None)
    }
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let shape_input = ShapeInput::new(self.input.read(cx), window);
        let mut style = Style::default();
        style.size.width = gpui::relative(1.).into();
        let layout_id = window.request_measured_layout(
            style,
            move |known: Size<Option<Pixels>>, available: Size<AvailableSpace>, window, _cx| {
                let width = known.width.unwrap_or(match available.width {
                    AvailableSpace::Definite(width) => width,
                    AvailableSpace::MinContent | AvailableSpace::MaxContent => px(1.0e4),
                });
                size(width, shape_input.shape(width, window).height())
            },
        );
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let input = self.input.read(cx);
        let layout = ShapeInput::new(input, window).shape(bounds.size.width, window);
        let cursor = if input.content.is_empty() {
            0
        } else {
            input.cursor_offset()
        };
        let (selections, cursor) =
            Self::caret_quads(&layout, &input.selected_range, cursor, bounds);
        PrepaintState {
            layout: Some(layout),
            cursor,
            selections,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        for selection in prepaint.selections.drain(..) {
            window.paint_quad(selection);
        }
        let Some(layout) = prepaint.layout.take() else {
            return;
        };
        layout.paint(bounds.origin, window, cx);
        if focus_handle.is_focused(window)
            && let Some(cursor) = prepaint.cursor.take()
        {
            window.paint_quad(cursor);
        }
        self.input.update(cx, |input, _cx| {
            input.last_layout = Some(layout);
            input.last_bounds = Some(bounds);
        });
    }
}

impl Render for TextInput {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("text-input")
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus_handle(cx))
            .w_full()
            .max_h(MAX_HEIGHT)
            .py_2()
            .overflow_y_scroll()
            .when(self.frame == InputFrame::Boxed, |this| {
                this.px_3()
                    .border_1()
                    .border_color(theme::border())
                    .rounded_lg()
                    .bg(theme::surface())
            })
            .text_sm()
            .text_color(theme::text())
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::delete_word_left))
            .on_action(cx.listener(Self::delete_word_right))
            .on_action(cx.listener(Self::delete_to_row_start))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::word_left))
            .on_action(cx.listener(Self::word_right))
            .on_action(cx.listener(Self::row_start))
            .on_action(cx.listener(Self::row_end))
            .on_action(cx.listener(Self::text_start))
            .on_action(cx.listener(Self::text_end))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_up))
            .on_action(cx.listener(Self::select_down))
            .on_action(cx.listener(Self::select_word_left))
            .on_action(cx.listener(Self::select_word_right))
            .on_action(cx.listener(Self::select_row_start))
            .on_action(cx.listener(Self::select_row_end))
            .on_action(cx.listener(Self::select_text_start))
            .on_action(cx.listener(Self::select_text_end))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::show_character_palette))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::submit))
            .on_action(cx.listener(Self::newline))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .child(TextElement { input: cx.entity() })
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}
