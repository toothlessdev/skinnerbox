use gpui::{
    App, Bounds, Pixels, Point, SharedString, TextAlign, Window, WrappedLine, point, px, size,
};

/// A text input's text, shaped and wrapped to the input's width: one paragraph per `\n`,
/// each wrapped onto as many rows as it needs. Positions are relative to the top-left of
/// the text.
pub struct TextInputLayout {
    /// The text that was shaped: the content, or the placeholder when there is none.
    pub text: SharedString,
    paragraphs: Vec<Paragraph>,
    line_height: Pixels,
}

struct Paragraph {
    /// Byte offset of the paragraph's first character in `text`.
    start: usize,
    top: Pixels,
    line: WrappedLine,
}

impl TextInputLayout {
    pub fn new(
        text: SharedString,
        lines: impl IntoIterator<Item = WrappedLine>,
        line_height: Pixels,
    ) -> Self {
        let mut paragraphs = Vec::new();
        let (mut start, mut top) = (0, px(0.));
        for line in lines {
            let (length, height) = (line.len(), line.size(line_height).height);
            paragraphs.push(Paragraph { start, top, line });
            start += length + 1;
            top += height;
        }
        Self {
            text,
            paragraphs,
            line_height,
        }
    }

    pub fn line_height(&self) -> Pixels {
        self.line_height
    }

    /// At least one row, so an empty input keeps its height.
    pub fn height(&self) -> Pixels {
        self.paragraphs
            .last()
            .map_or(self.line_height, |last| {
                last.top + last.line.size(self.line_height).height
            })
            .max(self.line_height)
    }

    /// Where the caret before `offset` sits: the top of its row. An offset where a soft
    /// wrap starts a new row belongs to that new row, not to the end of the one above.
    pub fn position_for_offset(&self, offset: usize) -> Point<Pixels> {
        let position = self.raw_position_for_offset(offset);
        let next_row = point(px(0.), position.y + self.line_height);
        let starts_next_row = position.x > px(0.)
            && next_row.y < self.height()
            && self.offset_for_position(point(px(0.), next_row.y + self.line_height / 2.))
                == offset;
        if starts_next_row {
            return next_row;
        }
        position
    }

    fn raw_position_for_offset(&self, offset: usize) -> Point<Pixels> {
        let Some(paragraph) = self
            .paragraphs
            .iter()
            .rev()
            .find(|paragraph| paragraph.start <= offset)
        else {
            return point(px(0.), px(0.));
        };
        let local = offset - paragraph.start;
        let position = paragraph
            .line
            .position_for_index(local, self.line_height)
            .unwrap_or_else(|| point(paragraph.line.width(), px(0.)));
        point(position.x, paragraph.top + position.y)
    }

    /// The offset closest to `position`; above the text is the start, below it the end.
    pub fn offset_for_position(&self, position: Point<Pixels>) -> usize {
        if position.y < px(0.) {
            return 0;
        }
        let Some(paragraph) = self
            .paragraphs
            .iter()
            .rev()
            .find(|paragraph| paragraph.top <= position.y)
        else {
            return 0;
        };
        let last_row_y = paragraph.line.size(self.line_height).height - self.line_height / 2.;
        let local = point(position.x, (position.y - paragraph.top).min(last_row_y));
        let index = paragraph
            .line
            .closest_index_for_position(local, self.line_height)
            .unwrap_or_else(|index| index);
        paragraph.start + index.min(paragraph.line.len())
    }

    /// The start of the row `offset` is on.
    pub fn row_start(&self, offset: usize) -> usize {
        let position = self.position_for_offset(offset);
        self.offset_for_position(point(px(0.), position.y + self.line_height / 2.))
    }

    /// The end of the row `offset` is on. A row that wrapped at a space ends before that
    /// space, so the caret stays on this row.
    pub fn row_end(&self, offset: usize) -> usize {
        let position = self.position_for_offset(offset);
        let end = self.offset_for_position(point(px(1.0e6), position.y + self.line_height / 2.));
        let wraps_here = self.position_for_offset(end).y > position.y;
        let trailing_space = self.text[..end]
            .chars()
            .next_back()
            .filter(|letter| letter.is_whitespace());
        match trailing_space {
            Some(space) if wraps_here => end - space.len_utf8(),
            Some(_) | None => end,
        }
    }

    /// The offset `rows` rows up (negative) or down, at the same x. Past the first row is
    /// the start of the text, past the last row its end.
    pub fn offset_rows_away(&self, offset: usize, rows: i32) -> usize {
        let position = self.position_for_offset(offset);
        let y = position.y + self.line_height * rows as f32;
        if y < px(0.) {
            return 0;
        }
        if y >= self.height() {
            return self.text.len();
        }
        self.offset_for_position(point(position.x, y + self.line_height / 2.))
    }

    /// One rectangle per row the selection covers.
    pub fn selection_rects(&self, start: usize, end: usize, width: Pixels) -> Vec<Bounds<Pixels>> {
        let (from, to) = (
            self.position_for_offset(start),
            self.position_for_offset(end),
        );
        let line_height = self.line_height;
        if from.y == to.y {
            return vec![Bounds::from_corners(from, point(to.x, to.y + line_height))];
        }
        let mut rects = vec![Bounds::from_corners(
            from,
            point(width, from.y + line_height),
        )];
        let middle_height = to.y - from.y - line_height;
        if middle_height > px(0.) {
            rects.push(Bounds::new(
                point(px(0.), from.y + line_height),
                size(width, middle_height),
            ));
        }
        rects.push(Bounds::from_corners(
            point(px(0.), to.y),
            point(to.x, to.y + line_height),
        ));
        rects
    }

    pub fn paint(&self, origin: Point<Pixels>, window: &mut Window, cx: &mut App) {
        for paragraph in &self.paragraphs {
            let paragraph_origin = point(origin.x, origin.y + paragraph.top);
            paragraph
                .line
                .paint(
                    paragraph_origin,
                    self.line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                )
                .ok();
        }
    }
}
