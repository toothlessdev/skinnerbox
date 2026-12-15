//! Turns `pulldown-cmark` events into `MarkdownBlock`s. The parser does the CommonMark work;
//! this only groups its event stream into the blocks the renderer lays out.

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

use super::inline_text::{InlineText, Mark};
use super::markdown_block::{ListItem, MarkdownBlock};

pub fn parse_markdown(source: &str) -> Vec<MarkdownBlock> {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut builder = BlockBuilder::default();
    for event in Parser::new_ext(source, options) {
        builder.apply(event);
    }
    builder.finish()
}

/// A block that is still open and collecting what is inside it.
enum Container {
    Quote(Vec<MarkdownBlock>),
    List {
        start: Option<u64>,
        items: Vec<ListItem>,
    },
    Item(ListItem),
    Table {
        header: Vec<InlineText>,
        rows: Vec<Vec<InlineText>>,
        row: Vec<InlineText>,
    },
}

#[derive(Clone, Copy)]
enum RowKind {
    Header,
    Body,
}

#[derive(Default)]
struct BlockBuilder {
    blocks: Vec<MarkdownBlock>,
    open: Vec<Container>,
    inline: Option<InlineText>,
    heading_level: Option<u8>,
    marks: Vec<Mark>,
    code: Option<(Option<String>, String)>,
}

impl BlockBuilder {
    // pulldown-cmark has many events this renderer does not draw (math, footnotes, images…);
    // the wildcard arms skip them on purpose, including ones a later version adds.
    #[allow(clippy::wildcard_enum_match_arm)]
    fn apply(&mut self, event: Event<'_>) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) | Event::Html(text) | Event::InlineHtml(text) => self.text(&text),
            Event::Code(code) => self.inline_code(&code),
            Event::SoftBreak => self.text(" "),
            Event::HardBreak => self.text("\n"),
            Event::Rule => self.push_block(MarkdownBlock::Rule),
            Event::TaskListMarker(checked) => self.mark_task(checked),
            _ => {}
        }
    }

    #[allow(clippy::wildcard_enum_match_arm)]
    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Paragraph | Tag::TableCell => self.inline = Some(InlineText::default()),
            Tag::Heading { level, .. } => {
                self.heading_level = Some(level as u8);
                self.inline = Some(InlineText::default());
            }
            Tag::BlockQuote(_) => self.open_container(Container::Quote(Vec::new())),
            Tag::List(start) => self.open_container(Container::List {
                start,
                items: Vec::new(),
            }),
            Tag::Item => self.open_container(Container::Item(ListItem::default())),
            Tag::Table(_) => {
                self.open_container(Container::Table {
                    header: Vec::new(),
                    rows: Vec::new(),
                    row: Vec::new(),
                });
            }
            Tag::CodeBlock(kind) => self.start_code(kind),
            Tag::Strong => self.marks.push(Mark::Strong),
            Tag::Emphasis => self.marks.push(Mark::Emphasis),
            Tag::Strikethrough => self.marks.push(Mark::Strikethrough),
            Tag::Link { dest_url, .. } => self.marks.push(Mark::Link(dest_url.to_string())),
            _ => {}
        }
    }

    #[allow(clippy::wildcard_enum_match_arm)]
    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph => self.finish_paragraph(),
            TagEnd::Heading(_) => self.finish_heading(),
            TagEnd::CodeBlock => self.finish_code(),
            TagEnd::TableCell => self.finish_cell(),
            TagEnd::TableHead => self.finish_row(RowKind::Header),
            TagEnd::TableRow => self.finish_row(RowKind::Body),
            TagEnd::BlockQuote(_) | TagEnd::List(_) | TagEnd::Item | TagEnd::Table => {
                self.close_container()
            }
            TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough | TagEnd::Link => {
                self.marks.pop();
            }
            _ => {}
        }
    }

    fn text(&mut self, text: &str) {
        if let Some((_, code)) = self.code.as_mut() {
            code.push_str(text);
            return;
        }
        // A tight list item has text without a paragraph around it.
        let marks = self.marks.clone();
        self.inline
            .get_or_insert_with(InlineText::default)
            .push(text, &marks);
    }

    fn inline_code(&mut self, code: &str) {
        let mut marks = self.marks.clone();
        marks.push(Mark::Code);
        self.inline
            .get_or_insert_with(InlineText::default)
            .push(code, &marks);
    }

    fn mark_task(&mut self, checked: bool) {
        if let Some(Container::Item(item)) = self.open.last_mut() {
            item.checked = Some(checked);
        }
    }

    fn start_code(&mut self, kind: CodeBlockKind<'_>) {
        self.flush_loose_text();
        let language = match kind {
            CodeBlockKind::Fenced(language) if !language.is_empty() => Some(language.to_string()),
            CodeBlockKind::Fenced(_) | CodeBlockKind::Indented => None,
        };
        self.code = Some((language, String::new()));
    }

    fn finish_code(&mut self) {
        if let Some((language, code)) = self.code.take() {
            let code = code.trim_end_matches('\n').to_owned();
            self.push_block(MarkdownBlock::Code { language, code });
        }
    }

    fn finish_paragraph(&mut self) {
        if let Some(text) = self.inline.take() {
            self.push_block(MarkdownBlock::Paragraph(text));
        }
    }

    fn finish_heading(&mut self) {
        let level = self.heading_level.take().unwrap_or(1);
        let text = self.inline.take().unwrap_or_default();
        self.push_block(MarkdownBlock::Heading { level, text });
    }

    fn finish_cell(&mut self) {
        let cell = self.inline.take().unwrap_or_default();
        if let Some(Container::Table { row, .. }) = self.open.last_mut() {
            row.push(cell);
        }
    }

    fn finish_row(&mut self, kind: RowKind) {
        if let Some(Container::Table { header, rows, row }) = self.open.last_mut() {
            let cells = std::mem::take(row);
            match kind {
                RowKind::Header => *header = cells,
                RowKind::Body => rows.push(cells),
            }
        }
    }

    /// Text a tight list item collected before a nested block starts becomes its paragraph.
    fn flush_loose_text(&mut self) {
        if let Some(text) = self.inline.take().filter(|text| !text.is_empty()) {
            self.push_block(MarkdownBlock::Paragraph(text));
        }
    }

    fn open_container(&mut self, container: Container) {
        self.flush_loose_text();
        self.open.push(container);
    }

    fn close_container(&mut self) {
        self.flush_loose_text();
        let Some(container) = self.open.pop() else {
            return;
        };
        match container {
            Container::Quote(blocks) => self.push_block(MarkdownBlock::Quote(blocks)),
            Container::List { start, items } => {
                self.push_block(MarkdownBlock::List { start, items })
            }
            Container::Table { header, rows, .. } => {
                self.push_block(MarkdownBlock::Table { header, rows })
            }
            Container::Item(item) => {
                if let Some(Container::List { items, .. }) = self.open.last_mut() {
                    items.push(item);
                }
            }
        }
    }

    fn push_block(&mut self, block: MarkdownBlock) {
        match self.open.last_mut() {
            Some(Container::Quote(blocks)) => blocks.push(block),
            Some(Container::Item(item)) => item.blocks.push(block),
            Some(Container::List { .. } | Container::Table { .. }) | None => {
                self.blocks.push(block)
            }
        }
    }

    fn finish(mut self) -> Vec<MarkdownBlock> {
        self.flush_loose_text();
        while !self.open.is_empty() {
            self.close_container();
        }
        self.blocks
    }
}

#[cfg(test)]
#[allow(clippy::wildcard_enum_match_arm)]
mod tests {
    use super::*;

    fn paragraph_text(block: &MarkdownBlock) -> &str {
        match block {
            MarkdownBlock::Paragraph(text) => text.as_str(),
            other => panic!("expected a paragraph, got {other:?}"),
        }
    }

    #[test]
    fn reads_headings_paragraphs_and_code() {
        let blocks =
            parse_markdown("# Title\n\nSome **bold** and `code`.\n\n```rust\nfn main() {}\n```\n");
        assert!(
            matches!(&blocks[0], MarkdownBlock::Heading { level: 1, text } if text.as_str() == "Title")
        );
        assert_eq!(paragraph_text(&blocks[1]), "Some bold and code.");
        assert_eq!(
            blocks[2],
            MarkdownBlock::Code {
                language: Some("rust".to_owned()),
                code: "fn main() {}".to_owned()
            }
        );
    }

    #[test]
    fn nests_tight_lists_and_tasks() {
        let blocks = parse_markdown("- [x] done\n- todo\n  1. inner\n");
        let MarkdownBlock::List { start: None, items } = &blocks[0] else {
            panic!("expected a bullet list, got {:?}", blocks[0]);
        };
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].checked, Some(true));
        assert_eq!(paragraph_text(&items[1].blocks[0]), "todo");
        assert!(matches!(
            &items[1].blocks[1],
            MarkdownBlock::List { start: Some(1), .. }
        ));
    }

    #[test]
    fn reads_tables() {
        let blocks = parse_markdown("| a | b |\n|---|---|\n| 1 | 2 |\n");
        let MarkdownBlock::Table { header, rows } = &blocks[0] else {
            panic!("expected a table, got {:?}", blocks[0]);
        };
        assert_eq!(
            header.iter().map(InlineText::as_str).collect::<Vec<_>>(),
            vec!["a", "b"]
        );
        assert_eq!(rows[0][1].as_str(), "2");
    }
}
