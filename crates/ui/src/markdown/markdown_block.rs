use super::inline_text::InlineText;

/// A block of a markdown document, as the renderer lays it out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkdownBlock {
    Heading {
        level: u8,
        text: InlineText,
    },
    Paragraph(InlineText),
    List {
        start: Option<u64>,
        items: Vec<ListItem>,
    },
    Code {
        language: Option<String>,
        code: String,
    },
    Quote(Vec<MarkdownBlock>),
    Rule,
    Table {
        header: Vec<InlineText>,
        rows: Vec<Vec<InlineText>>,
    },
}

/// One list entry: its blocks, and its checkbox state for `- [ ]` task items.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListItem {
    pub checked: Option<bool>,
    pub blocks: Vec<MarkdownBlock>,
}
