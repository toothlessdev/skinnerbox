use gpui::{
    AnyElement, App, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px, rems,
};

use super::inline_text::InlineText;
use super::markdown_block::{ListItem, MarkdownBlock};
use super::markdown_parser::parse_markdown;
use crate::semantic::{h_flex, v_flex};
use crate::theme;

/// Markdown rendered as GPUI elements: headings, paragraphs with bold, italic, strikethrough,
/// inline code and links, nested and task lists, fenced code, quotes, rules and tables.
/// Parsing is `pulldown-cmark`'s; raw HTML is shown as text, never run.
#[derive(IntoElement)]
pub struct MarkdownText {
    source: SharedString,
}

impl MarkdownText {
    pub fn new(source: impl Into<SharedString>) -> Self {
        Self {
            source: source.into(),
        }
    }
}

impl RenderOnce for MarkdownText {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        render_blocks(&parse_markdown(&self.source))
    }
}

fn render_blocks(blocks: &[MarkdownBlock]) -> gpui::Div {
    v_flex()
        .gap_2()
        .min_w_0()
        .text_sm()
        .text_color(theme::text())
        .children(blocks.iter().map(render_block))
}

fn render_block(block: &MarkdownBlock) -> AnyElement {
    match block {
        MarkdownBlock::Heading { level, text } => render_heading(*level, text),
        MarkdownBlock::Paragraph(text) => div().child(text.styled_text()).into_any_element(),
        MarkdownBlock::List { start, items } => render_list(*start, items),
        MarkdownBlock::Code { code, .. } => render_code(code),
        MarkdownBlock::Quote(blocks) => render_blocks(blocks)
            .pl_3()
            .border_l_2()
            .border_color(theme::border())
            .text_color(theme::text_muted())
            .into_any_element(),
        MarkdownBlock::Rule => div()
            .h(px(1.))
            .my_1()
            .bg(theme::border())
            .into_any_element(),
        MarkdownBlock::Table { header, rows } => render_table(header, rows),
    }
}

fn render_heading(level: u8, text: &InlineText) -> AnyElement {
    let size = match level {
        1 => rems(1.25),
        2 => rems(1.125),
        _ => rems(1.),
    };
    div()
        .pt_1()
        .text_size(size)
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(text.styled_text())
        .into_any_element()
}

fn render_list(start: Option<u64>, items: &[ListItem]) -> AnyElement {
    let rows = items.iter().enumerate().map(|(index, item)| {
        let marker = list_marker(start, index, item.checked);
        h_flex()
            .items_start()
            .gap_2()
            .child(
                div()
                    .flex_shrink_0()
                    .min_w(rems(1.))
                    .text_color(theme::text_subtle())
                    .child(marker),
            )
            .child(render_blocks(&item.blocks).flex_1())
    });
    v_flex().gap_1().children(rows).into_any_element()
}

fn list_marker(start: Option<u64>, index: usize, checked: Option<bool>) -> String {
    match (checked, start) {
        (Some(true), _) => "☑".to_owned(),
        (Some(false), _) => "☐".to_owned(),
        (None, Some(first)) => format!("{}.", first + index as u64),
        (None, None) => "•".to_owned(),
    }
}

fn render_code(code: &str) -> AnyElement {
    div()
        .p_3()
        .rounded_md()
        .bg(theme::surface_muted())
        .border_1()
        .border_color(theme::border())
        .font_family(theme::MONO)
        .text_xs()
        .child(code.to_owned())
        .into_any_element()
}

fn render_table(header: &[InlineText], rows: &[Vec<InlineText>]) -> AnyElement {
    v_flex()
        .border_1()
        .border_color(theme::border())
        .rounded_md()
        .overflow_hidden()
        .child(
            render_table_row(header)
                .bg(theme::surface_muted())
                .font_weight(gpui::FontWeight::SEMIBOLD),
        )
        .children(rows.iter().map(|row| {
            render_table_row(row)
                .border_t_1()
                .border_color(theme::border())
        }))
        .into_any_element()
}

fn render_table_row(cells: &[InlineText]) -> gpui::Div {
    h_flex().items_start().children(cells.iter().map(|cell| {
        div()
            .flex_1()
            .min_w_0()
            .px_2()
            .py_1()
            .child(cell.styled_text())
    }))
}
