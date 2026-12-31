//! Reads one Markdown document into structure: frontmatter, sections, tables, links, tags and anchors.
//!
//! The source text is never changed. Everything here is derived and can be rebuilt from the file.
use crate::error::Diagnostic;
use crate::meta::{self, DocumentMeta, MetaMode, SectionMeta};
use crate::paths;
use pulldown_cmark::{CowStr, Event, LinkType, Options, Parser, Tag, TagEnd};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::LazyLock;

/// Frontmatter larger than this is reported and not parsed.
const MAX_FRONTMATTER: usize = 64 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    pub title: String,
    /// "metadata", "heading" or "file name". Anything but metadata is derived.
    pub title_from: String,
    pub meta: DocumentMeta,
    pub has_frontmatter: bool,
    /// Section 0 is whatever comes before the first heading.
    pub sections: Vec<Section>,
    pub tables: Vec<Table>,
    pub links: Vec<Link>,
    pub tags: Vec<String>,
    /// Link targets that are not headings: `<a id="x">` and Obsidian block ids (as "^x").
    pub anchors: Vec<Anchor>,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    /// GitHub-style anchor, unique in the document. Empty for section 0.
    pub slug: String,
    pub title: String,
    /// 1 to 6; 0 for section 0.
    pub level: u8,
    /// First line, counted from 1.
    pub line: usize,
    /// Index of the section this one is inside.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub parent: Option<usize>,
    #[serde(skip_serializing_if = "SectionMeta::is_empty", default)]
    pub meta: SectionMeta,
    pub blocks: Vec<Block>,
}

/// One paragraph, list item, code block or table row, as plain text for search.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Block {
    #[serde(rename = "l")]
    pub line: usize,
    #[serde(rename = "t")]
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Table {
    pub section: usize,
    pub line: usize,
    pub headers: Vec<String>,
    pub rows: Vec<Row>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub line: usize,
    pub cells: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LinkKind {
    /// `[text](target)`
    Markdown,
    /// `[[target]]`
    Wiki,
    /// `![[target]]`
    Embed,
    /// `![alt](target)`
    Image,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Link {
    pub kind: LinkKind,
    /// Exactly as written.
    pub target: String,
    pub text: String,
    pub section: usize,
    pub line: usize,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Anchor {
    pub id: String,
    pub section: usize,
    pub line: usize,
}

pub fn options() -> Options {
    Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_FOOTNOTES | Options::ENABLE_WIKILINKS
}

pub fn link_kind(image: bool, t: LinkType) -> LinkKind {
    match (image, matches!(t, LinkType::WikiLink { .. })) {
        (false, false) => LinkKind::Markdown,
        (false, true) => LinkKind::Wiki,
        (true, true) => LinkKind::Embed,
        (true, false) => LinkKind::Image,
    }
}

static HTML_ANCHOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)<[a-z][a-z0-9]*\b[^>]*?\s(?:id|name)\s*=\s*(?:"([^"]+)"|'([^']+)')"#).unwrap());
static HTML_HREF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)<a\b[^>]*?\shref\s*=\s*(?:"([^"]+)"|'([^']+)')"#).unwrap());
static SECTION_COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)^\s*<!--\s*cindrix:(.*?)-->\s*$").unwrap());
static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:^|\s)#([\p{L}_][\p{L}\p{N}_/-]*)").unwrap());
static BLOCK_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:^|\s)\^([A-Za-z0-9-]+)\s*$").unwrap());

/// Where the frontmatter text is, and where the body starts. A leading byte order mark is skipped.
pub fn split_frontmatter(source: &str) -> (Option<Range<usize>>, usize) {
    let start = if source.starts_with('\u{FEFF}') { 3 } else { 0 };
    let text = &source[start..];
    let first = text.split_inclusive('\n').next().unwrap_or("");
    if first.trim_end() != "---" || !first.ends_with('\n') {
        return (None, start);
    }
    let mut at = start + first.len();
    let yaml = at;
    for line in source[at..].split_inclusive('\n') {
        if matches!(line.trim_end(), "---" | "...") {
            return (Some(yaml..at), at + line.len());
        }
        at += line.len();
    }
    // No closing line: it is a horizontal rule, not frontmatter.
    (None, start)
}

/// Gives headings the same anchors GitHub gives them, which is what the Foundation's links use.
#[derive(Default)]
pub struct Slugger {
    seen: HashMap<String, usize>,
}
impl Slugger {
    pub fn slug(&mut self, heading: &str) -> String {
        let base = slugify(heading);
        let mut slug = base.clone();
        while self.seen.contains_key(&slug) {
            let n = self.seen.get_mut(&base).unwrap();
            *n += 1;
            slug = format!("{base}-{n}");
        }
        self.seen.insert(slug.clone(), 0);
        slug
    }
}
pub fn slugify(heading: &str) -> String {
    heading.trim().to_lowercase().chars().filter_map(|c| if c == ' ' { Some('-') } else { (c.is_alphanumeric() || c == '-' || c == '_').then_some(c) }).collect()
}

struct Lines(Vec<usize>);
impl Lines {
    fn new(s: &str) -> Self {
        Self(std::iter::once(0).chain(s.bytes().enumerate().filter(|(_, b)| *b == b'\n').map(|(i, _)| i + 1)).collect())
    }
    fn of(&self, offset: usize) -> usize {
        self.0.partition_point(|&s| s <= offset)
    }
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Project documents keep their identity in a nested `catalyst` (once `lithomark`) mapping. It is the same stable id.
fn project_identity(raw: &mut Value) {
    let Value::Object(o) = raw else { return };
    let id = ["catalyst", "lithomark"].iter().find_map(|k| o.get(*k)?.get("id")?.as_str()).filter(|id| meta::valid_id(id)).map(str::to_string);
    if let (Some(id), None) = (id, o.get("id")) {
        o.insert("id".into(), Value::String(id));
    }
}

pub fn parse(path: &str, source: &str, mode: MetaMode) -> Document {
    let mut doc = Document { sections: vec![Section { line: 1, ..Default::default() }], ..Default::default() };
    let (front, body) = split_frontmatter(source);
    let mut raw = Value::Null;
    if let Some(range) = &front {
        doc.has_frontmatter = true;
        if range.len() > MAX_FRONTMATTER {
            doc.diagnostics.push(Diagnostic::error("meta.too-large", "The frontmatter is too large and was not read.").line(1));
        } else {
            match serde_yaml_ng::from_str::<serde_yaml_ng::Value>(&source[range.clone()]).map_err(|e| (e.location().map(|l| l.line()), e.to_string())).and_then(|v| serde_json::to_value(v).map_err(|e| (None, e.to_string()))) {
                Ok(v) => raw = v,
                Err((line, e)) => doc.diagnostics.push(Diagnostic::error("meta.invalid-yaml", format!("The frontmatter is not valid YAML: {e}")).line(1 + line.unwrap_or(1))),
            }
        }
    }
    project_identity(&mut raw);
    let (m, d) = meta::validate(&raw, mode);
    doc.meta = m;
    if doc.has_frontmatter || mode == MetaMode::Published {
        doc.diagnostics.extend(d.into_iter().map(|d| d.line(1)));
    } else {
        // Plain Markdown without frontmatter is normal in a working vault: say it once.
        doc.diagnostics.push(Diagnostic::info("meta.none", "The document has no metadata. Its approval status is Unclassified.").line(1));
    }

    let lines = Lines::new(source);
    let mut slugs = Slugger::default();
    let mut tags: Vec<String> = doc.meta.tags.clone();
    // Text being collected, the same text without code (for tags), and the line it started on.
    let (mut buf, mut prose, mut buf_line) = (String::new(), String::new(), 0usize);
    let mut heading: Option<(u8, usize, SectionMeta)> = None;
    let mut just_after_heading = false;
    let mut open_links: Vec<(LinkKind, String, usize, usize)> = Vec::new();
    let mut table: Option<Table> = None;
    let mut cells: Vec<String> = Vec::new();

    macro_rules! flush {
        () => {{
            let text = squash(&buf);
            let section = doc.sections.len() - 1;
            if !text.is_empty() {
                tags.extend(TAG.captures_iter(&prose).map(|c| c[1].to_string()));
                if let Some(c) = BLOCK_ID.captures(&prose) {
                    doc.anchors.push(Anchor { id: format!("^{}", &c[1]), section, line: buf_line });
                }
                doc.sections[section].blocks.push(Block { line: buf_line, text });
            }
            buf.clear();
            prose.clear();
        }};
    }

    for (event, range) in Parser::new_ext(&source[body..], options()).into_offset_iter() {
        let line = lines.of(body + range.start);
        let section = doc.sections.len() - 1;
        let was_after_heading = std::mem::take(&mut just_after_heading);
        match event {
            Event::Start(tag) => match tag {
                Tag::Heading { level, .. } => {
                    flush!();
                    heading = Some((level as u8, line, SectionMeta::default()));
                }
                Tag::Paragraph | Tag::Item | Tag::CodeBlock(_) | Tag::FootnoteDefinition(_) => {
                    flush!();
                    buf_line = line;
                }
                Tag::Table(_) => {
                    flush!();
                    table = Some(Table { section, line, headers: vec![], rows: vec![] });
                }
                Tag::TableHead | Tag::TableRow => {
                    cells.clear();
                    buf_line = line;
                }
                Tag::Link { link_type, dest_url, .. } => open_links.push((link_kind(false, link_type), dest_url.to_string(), buf.len(), line)),
                Tag::Image { link_type, dest_url, .. } => open_links.push((link_kind(true, link_type), dest_url.to_string(), buf.len(), line)),
                Tag::HtmlBlock => just_after_heading = was_after_heading,
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Heading(_) => {
                    if let Some((level, line, meta)) = heading.take() {
                        let title = squash(&buf);
                        tags.extend(TAG.captures_iter(&prose).map(|c| c[1].to_string()));
                        buf.clear();
                        prose.clear();
                        let parent = (0..doc.sections.len()).rev().find(|&i| doc.sections[i].level > 0 && doc.sections[i].level < level);
                        doc.sections.push(Section { slug: slugs.slug(&title), title, level, line, parent, meta, blocks: vec![] });
                        just_after_heading = true;
                    }
                }
                TagEnd::Paragraph | TagEnd::Item | TagEnd::CodeBlock | TagEnd::FootnoteDefinition => flush!(),
                TagEnd::TableCell => {
                    cells.push(squash(&buf));
                    buf.clear();
                }
                TagEnd::TableHead => {
                    if let Some(t) = &mut table {
                        t.headers = std::mem::take(&mut cells);
                        doc.sections[section].blocks.push(Block { line: buf_line, text: t.headers.join(" | ") });
                    }
                }
                TagEnd::TableRow => {
                    if let Some(t) = &mut table {
                        // Each cell keeps its column heading, so a hit in a table still says what it means.
                        let text = t.headers.iter().map(Some).chain(std::iter::repeat(None)).zip(&cells).filter(|(_, c)| !c.is_empty()).map(|(h, c)| match h {
                            Some(h) if !h.is_empty() => format!("{h}: {c}"),
                            _ => c.clone(),
                        });
                        doc.sections[section].blocks.push(Block { line: buf_line, text: text.collect::<Vec<_>>().join(" | ") });
                        t.rows.push(Row { line: buf_line, cells: std::mem::take(&mut cells) });
                    }
                    prose.clear();
                }
                TagEnd::Table => doc.tables.extend(table.take()),
                TagEnd::Link | TagEnd::Image => {
                    if let Some((kind, target, from, line)) = open_links.pop() {
                        let text = squash(buf.get(from..).unwrap_or(""));
                        // A link inside a heading belongs to the section that heading opens.
                        let section = if heading.is_some() { section + 1 } else { section };
                        doc.links.push(Link { kind, target, text, section, line });
                    }
                }
                _ => {}
            },
            Event::Text(t) => {
                if buf.is_empty() && table.is_none() {
                    buf_line = line;
                }
                buf.push_str(&t);
                prose.push_str(&t);
            }
            Event::Code(t) => {
                if buf.is_empty() && table.is_none() {
                    buf_line = line;
                }
                buf.push_str(&t);
                prose.push('`');
            }
            Event::SoftBreak | Event::HardBreak => {
                buf.push(' ');
                prose.push('\n');
            }
            Event::Html(h) | Event::InlineHtml(h) => {
                if let Some(c) = SECTION_COMMENT.captures(&h) {
                    let (m, d) = meta::parse_section(&c[1]);
                    doc.diagnostics.extend(d.into_iter().map(|d| d.line(line)));
                    if let Some((_, _, meta)) = &mut heading {
                        *meta = m;
                    } else if was_after_heading {
                        doc.sections[section].meta = m;
                    } else {
                        doc.diagnostics.push(Diagnostic::warn("meta.misplaced-section-comment", "A cindrix comment counts only on, or directly after, a heading.").line(line));
                    }
                } else if !h.trim_start().starts_with("<!--") {
                    let group = |c: &regex::Captures| c.get(1).or(c.get(2)).map(|m| m.as_str().to_string()).unwrap_or_default();
                    doc.anchors.extend(HTML_ANCHOR.captures_iter(&h).map(|c| Anchor { id: group(&c), section, line }));
                    doc.links.extend(HTML_HREF.captures_iter(&h).map(|c| Link { kind: LinkKind::Markdown, target: html_unescape(&group(&c)), text: String::new(), section, line }));
                }
            }
            _ => {}
        }
    }
    flush!();

    let mut seen = HashSet::new();
    doc.tags = tags.into_iter().filter(|t| seen.insert(t.to_lowercase())).collect();
    let first = doc.sections.iter().filter(|s| s.level > 0);
    let h1 = first.clone().find(|s| s.level == 1).or(first.clone().next()).map(|s| s.title.clone()).filter(|t| !t.is_empty());
    (doc.title, doc.title_from) = match (&doc.meta.title, h1) {
        (Some(t), _) => (t.clone(), "metadata".into()),
        (None, Some(t)) => (t, "heading".into()),
        _ => (paths::stem(path).to_string(), "file name".into()),
    };
    doc
}

fn html_unescape(s: &str) -> String {
    s.replace("&amp;", "&").replace("&quot;", "\"").replace("&#39;", "'").replace("&lt;", "<").replace("&gt;", ">")
}

/// The source text of a section and everything inside it, or the block that carries a block id.
pub fn section_source<'a>(source: &'a str, doc: &Document, section: usize) -> &'a str {
    let lines = Lines::new(source);
    let s = &doc.sections[section];
    let start = if section == 0 { split_frontmatter(source).1 } else { lines.0[s.line - 1] };
    let end = doc.sections[section + 1..].iter().find(|n| section == 0 || n.level <= s.level).map_or(source.len(), |n| lines.0[n.line - 1]);
    &source[start..end]
}

/// Text of events up to the end of the current heading or cell, used for table labels.
pub fn plain(events: &[Event<'_>]) -> String {
    let mut s = String::new();
    for e in events {
        match e {
            Event::Text(t) | Event::Code(t) => s.push_str(t),
            Event::SoftBreak | Event::HardBreak => s.push(' '),
            _ => {}
        }
    }
    squash(&s)
}
pub type Cow<'a> = CowStr<'a>;

#[cfg(test)]
mod tests {
    use super::*;
    fn doc(s: &str) -> Document {
        parse("Folder/File.md", s, MetaMode::Working)
    }

    #[test]
    fn sections_lines_and_github_anchors() {
        let d = doc("intro\n\n# One & Two\n\ntext\n\n## U17 — Agriculture: full (owner-approved) `F22` provisions\n### Same\n### Same\n# Same\n");
        let got: Vec<_> = d.sections.iter().map(|s| (s.slug.as_str(), s.level, s.line, s.parent)).collect();
        assert_eq!(got, [("", 0, 1, None), ("one--two", 1, 3, None), ("u17--agriculture-full-owner-approved-f22-provisions", 2, 7, Some(1)), ("same", 3, 8, Some(2)), ("same-1", 3, 9, Some(2)), ("same-2", 1, 10, None)]);
        assert_eq!((d.title.as_str(), d.title_from.as_str()), ("One & Two", "heading"));
        assert_eq!(d.sections[0].blocks[0].text, "intro");
    }

    #[test]
    fn a_repeated_slug_never_collides_with_a_real_one() {
        let d = doc("# a\n# a\n# a-1\n# a\n");
        let s: HashSet<_> = d.sections.iter().map(|s| &s.slug).collect();
        assert_eq!(s.len(), 5);
    }

    #[test]
    fn tables_keep_headers_with_cells() {
        let d = doc("# T\n\n| Cost | Effect |\n|---|---|\n| 5 | **Shock** \\| stun |\n| | none |\n");
        assert_eq!(d.tables[0].headers, ["Cost", "Effect"]);
        assert_eq!(d.tables[0].rows[0], Row { line: 5, cells: vec!["5".into(), "Shock | stun".into()] });
        assert_eq!(d.sections[1].blocks[1], Block { line: 5, text: "Cost: 5 | Effect: Shock | stun".into() });
        assert_eq!(d.sections[1].blocks[2].text, "Effect: none");
    }

    #[test]
    fn every_link_form_is_found_with_its_line() {
        let d = doc("[a](../X%20Y.md#s-1)\n[[Note]] [[Note#Head|shown]] ![[Table]]\n![pic](p.png)\n\n`[[not]]`\n\n    [[not either]]\n\n<a href=\"Z.md\">z</a>\n");
        let got: Vec<_> = d.links.iter().map(|l| (l.kind, l.target.as_str(), l.text.as_str(), l.line)).collect();
        assert_eq!(
            got,
            [
                (LinkKind::Markdown, "../X%20Y.md#s-1", "a", 1),
                (LinkKind::Wiki, "Note", "Note", 2),
                (LinkKind::Wiki, "Note#Head", "shown", 2),
                (LinkKind::Embed, "Table", "Table", 2),
                (LinkKind::Image, "p.png", "pic", 3),
                (LinkKind::Markdown, "Z.md", "", 9),
            ]
        );
    }

    #[test]
    fn frontmatter_good_bad_and_absent() {
        let d = doc("---\nid: a:b\ntitle: T\nstatus: Approved\ntags: [x]\ncustom: {deep: 1}\n---\n# H\n#tag/sub text `#no`\n");
        assert_eq!((d.meta.id.as_deref(), d.title.as_str(), d.meta.status.as_deref()), (Some("a:b"), "T", Some("Approved")));
        assert_eq!(d.tags, ["x", "tag/sub"]);
        assert_eq!(d.meta.extra["custom"]["deep"], 1);
        assert_eq!(d.sections[1].line, 8);

        let d = doc("---\ntitle: [oops\n---\n# H\n");
        assert!(d.diagnostics.iter().any(|x| x.code == "meta.invalid-yaml"));
        assert_eq!(d.meta.status, None);
        assert_eq!(d.title, "H");

        // A rule at the top with no closing line is not frontmatter.
        let d = doc("---\n\ntext\n");
        assert!(!d.has_frontmatter);
        // CRLF and a byte order mark, as Windows editors write them.
        let d = doc("\u{FEFF}---\r\nstatus: Proposed\r\n---\r\n# H\r\ntext\r\n");
        assert_eq!((d.meta.status.as_deref(), d.sections[1].line), (Some("Proposed"), 4));
    }

    #[test]
    fn a_wrong_status_is_never_approved() {
        for s in ["approved", "APPROVED", "Yes", "1", "[Approved]"] {
            assert_eq!(doc(&format!("---\nstatus: {s}\n---\n")).meta.status, None, "{s}");
        }
    }

    #[test]
    fn section_classification_comments() {
        let d = doc("## Cost <!-- cindrix: audience=GM status=Proposed -->\n\n## Next\n<!-- cindrix: status=Superseded -->\n\ntext\n\n<!-- cindrix: status=Approved -->\n");
        assert_eq!((d.sections[1].title.as_str(), d.sections[1].slug.as_str()), ("Cost", "cost"));
        assert_eq!(d.sections[1].meta.audience.as_deref(), Some("GM"));
        assert_eq!(d.sections[2].meta.status.as_deref(), Some("Superseded"));
        assert!(d.diagnostics.iter().any(|x| x.code == "meta.misplaced-section-comment"));
    }

    #[test]
    fn a_project_document_keeps_its_nested_identity() {
        let id = "note-0b0e0c9e-4a4b-4c9c-9a55-6f0f3f1a2b3c";
        assert_eq!(doc(&format!("---\ncatalyst:\n  type: note\n  id: {id}\ntitle: T\n---\n")).meta.id.as_deref(), Some(id));
        assert_eq!(doc(&format!("---\nid: own\ncatalyst:\n  id: {id}\n---\n")).meta.id.as_deref(), Some("own"));
        assert_eq!(doc("---\ncatalyst: 3\n---\n").meta.id, None);
    }

    #[test]
    fn anchors_and_block_ids() {
        let d = doc("<a id=\"cosmic\"></a>\n\nA rule. ^rule-1\n\n- item ^i2\n");
        assert_eq!(d.anchors.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(), ["cosmic", "^rule-1", "^i2"]);
    }

    #[test]
    fn section_source_is_the_exact_text() {
        let s = "---\nid: x\n---\npre\r\n# A\na  \n## B\nb\n# C\nc";
        let d = doc(s);
        assert_eq!(section_source(s, &d, 0), "pre\r\n");
        assert_eq!(section_source(s, &d, 1), "# A\na  \n## B\nb\n");
        assert_eq!(section_source(s, &d, 3), "# C\nc");
    }

    #[test]
    fn hostile_input_does_not_panic() {
        for s in ["", "\u{FEFF}", "---", "---\n---", "# ", "[[", "![[]]", "|a|\n|-|\n", "<!-- cindrix:", "[x](<>)", &"[".repeat(5000), &"> ".repeat(3000)] {
            doc(s);
        }
    }
}
