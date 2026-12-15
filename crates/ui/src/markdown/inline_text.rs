use std::ops::Range;

use gpui::{
    FontStyle, FontWeight, HighlightStyle, StrikethroughStyle, StyledText, UnderlineStyle, px,
};

use crate::theme;

/// A mark that applies to a run of inline text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mark {
    Strong,
    Emphasis,
    Strikethrough,
    Code,
    Link(String),
}

/// One line-wrapped run of text with its marks, ready for GPUI's `StyledText`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InlineText {
    text: String,
    spans: Vec<(Range<usize>, Vec<Mark>)>,
}

impl InlineText {
    pub fn push(&mut self, text: &str, marks: &[Mark]) {
        let start = self.text.len();
        self.text.push_str(text);
        if !marks.is_empty() {
            self.spans.push((start..self.text.len(), marks.to_vec()));
        }
    }

    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }

    #[cfg(test)]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn styled_text(&self) -> StyledText {
        let highlights = self
            .spans
            .iter()
            .map(|(range, marks)| (range.clone(), highlight_for(marks)))
            .collect::<Vec<_>>();
        StyledText::new(self.text.clone()).with_highlights(highlights)
    }
}

fn highlight_for(marks: &[Mark]) -> HighlightStyle {
    let mut style = HighlightStyle::default();
    for mark in marks {
        match mark {
            Mark::Strong => style.font_weight = Some(FontWeight::SEMIBOLD),
            Mark::Emphasis => style.font_style = Some(FontStyle::Italic),
            Mark::Strikethrough => {
                style.strikethrough = Some(StrikethroughStyle {
                    thickness: px(1.),
                    color: None,
                });
            }
            Mark::Code => style.background_color = Some(theme::ring().into()),
            Mark::Link(_) => {
                style.color = Some(theme::accent().into());
                style.underline = Some(UnderlineStyle {
                    thickness: px(1.),
                    color: None,
                    wavy: false,
                });
            }
        }
    }
    style
}
