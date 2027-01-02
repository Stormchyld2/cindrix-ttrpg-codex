//! Turns a document into safe HTML for display. The source file is not changed and nothing is left out silently.
//!
//! Links carry `data-*` attributes that the application follows; the HTML itself can load and run nothing.
use crate::authority::{Classification, Standing};
use crate::document::{self, link_kind, LinkKind};
use crate::index::{LinkStatus, Resolved, VaultIndex};
use pulldown_cmark::{html, CodeBlockKind, Event, Parser, Tag, TagEnd};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

/// Every id in the output starts with this, so a document cannot take over an id the application uses.
pub const ID_PREFIX: &str = "sec-";
const MAX_EMBED_DEPTH: usize = 3;
const MAX_EMBEDS: usize = 50;

pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

static HTML_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<(/?)([a-zA-Z][a-zA-Z0-9]*)((?:\s+[^\s=>/"']+(?:\s*=\s*(?:"[^"]*"|'[^']*'|[^\s"'>]+))?)*)\s*/?>"#).unwrap());
static HTML_ATTR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"([^\s=>/"']+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+))"#).unwrap());
static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?(?:-->|$)").unwrap());

static CLEANER: LazyLock<ammonia::Builder<'static>> = LazyLock::new(|| {
    let mut b = ammonia::Builder::default();
    b.add_tags(["input", "section"])
        .add_generic_attributes(["class", "id"])
        .add_tag_attributes("a", ["data-doc", "data-anchor", "data-attachment", "data-folder", "data-external", "data-choices", "role", "tabindex"])
        .add_tag_attributes("img", ["data-attachment"])
        .add_tag_attributes("td", ["data-label"])
        .add_tag_attributes("input", ["type", "checked", "disabled"])
        .url_schemes(HashSet::new())
        .url_relative(ammonia::UrlRelative::PassThrough)
        .link_rel(None)
        .id_prefix(Some(ID_PREFIX));
    b
});

pub struct Renderer<'a> {
    pub index: &'a VaultIndex,
    /// Source text of another document, for embeds.
    pub load: &'a dyn Fn(&str) -> Option<String>,
}

struct State {
    stack: Vec<(usize, String)>,
    embeds: usize,
}

impl Renderer<'_> {
    pub fn document(&self, doc: usize, source: &str) -> String {
        let mut st = State { stack: vec![(doc, String::new())], embeds: 0 };
        let body = document::split_frontmatter(source).1;
        let raw = self.body(doc, &source[body..], Some(0), &mut st);
        CLEANER.clean(&raw).to_string()
    }

    /// `first` is the number of headings before this text, or None inside an embed (no ids or badges there).
    fn body(&self, doc: usize, text: &str, first: Option<usize>, st: &mut State) -> String {
        let path = self.index.entries[doc].file.path.as_str();
        let events: Vec<Event> = Parser::new_ext(text, document::options()).collect();
        let mut out: Vec<Event> = Vec::with_capacity(events.len());
        let mut heading = first.unwrap_or(0);
        // Column headings of the current table, for narrow displays that stack the cells.
        let (mut labels, mut column, mut in_head): (Vec<String>, usize, bool) = (vec![], 0, false);
        let mut images: Vec<(LinkKind, Resolved, String)> = vec![];
        let raw = |s: String| Event::InlineHtml(s.into());
        for (i, e) in events.iter().enumerate() {
            if !images.is_empty() {
                match e {
                    Event::End(TagEnd::Image) => {
                        let (kind, r, target) = images.pop().unwrap();
                        let alt = std::mem::take(&mut labels_alt(&events, i));
                        out.push(raw(self.image(kind, &r, &target, &alt, st)));
                    }
                    Event::Start(Tag::Image { link_type, dest_url, .. }) => images.push((link_kind(true, *link_type), self.index.resolve(path, LinkKind::Image, dest_url), dest_url.to_string())),
                    _ => {}
                }
                continue;
            }
            match e {
                Event::Start(Tag::Heading { level, .. }) => {
                    heading += 1;
                    let id = first.and_then(|_| self.index.entries[doc].doc.sections.get(heading)).map(|s| format!(" id=\"{}\"", escape(&s.slug))).unwrap_or_default();
                    out.push(raw(format!("<{level}{id}>")));
                }
                Event::End(TagEnd::Heading(level)) => {
                    let sections = &self.index.classes[doc].1;
                    let badges = first.and_then(|_| sections.get(heading)).map(|c| {
                        let up = self.index.entries[doc].doc.sections[heading].parent.map_or(&self.index.classes[doc].0, |p| &sections[p]);
                        badges(c, up)
                    });
                    out.push(raw(format!("{}</{level}>\n", badges.unwrap_or_default())));
                }
                Event::Start(Tag::Link { link_type, dest_url, .. }) => {
                    let r = self.index.resolve(path, link_kind(false, *link_type), dest_url);
                    out.push(raw(open_link(&r, dest_url)));
                }
                Event::End(TagEnd::Link) => out.push(raw("</a>".into())),
                Event::Start(Tag::Image { link_type, dest_url, .. }) => {
                    let kind = link_kind(true, *link_type);
                    images.push((kind, self.index.resolve(path, kind, dest_url), dest_url.to_string()));
                }
                Event::Start(Tag::Table(_)) => {
                    labels.clear();
                    out.push(raw("<table>".into()));
                }
                Event::End(TagEnd::Table) => out.push(raw("</tbody></table>\n".into())),
                Event::Start(Tag::TableHead) => {
                    (in_head, column) = (true, 0);
                    out.push(raw("<thead><tr>".into()));
                }
                Event::End(TagEnd::TableHead) => {
                    in_head = false;
                    out.push(raw("</tr></thead><tbody>".into()));
                }
                Event::Start(Tag::TableRow) => {
                    column = 0;
                    out.push(raw("<tr>".into()));
                }
                Event::End(TagEnd::TableRow) => out.push(raw("</tr>".into())),
                Event::Start(Tag::TableCell) => {
                    if in_head {
                        let end = events[i..].iter().position(|e| matches!(e, Event::End(TagEnd::TableCell))).unwrap_or(0);
                        labels.push(document::plain(&events[i..i + end]));
                        out.push(raw("<th>".into()));
                    } else {
                        out.push(raw(format!("<td data-label=\"{}\">", escape(labels.get(column).map_or("", String::as_str)))));
                        column += 1;
                    }
                }
                Event::End(TagEnd::TableCell) => out.push(raw(if in_head { "</th>" } else { "</td>" }.into())),
                Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(_))) => out.push(Event::Start(Tag::CodeBlock(CodeBlockKind::Indented))),
                Event::Html(h) => out.push(Event::Html(self.author_html(path, h, first.is_some()).into())),
                Event::InlineHtml(h) => out.push(raw(self.author_html(path, h, first.is_some()))),
                e => out.push(e.clone()),
            }
        }
        let mut s = String::with_capacity(text.len() * 2);
        html::push_html(&mut s, out.into_iter());
        s
    }

    /// HTML written in a document keeps its structure, but not its styling or scripts, and it cannot imitate the
    /// application's own markers.
    fn author_html(&self, path: &str, h: &str, ids: bool) -> String {
        let h = COMMENT.replace_all(h, "");
        HTML_TAG
            .replace_all(&h, |c: &regex::Captures| {
                let (close, tag) = (&c[1], c[2].to_lowercase());
                if !close.is_empty() {
                    return format!("</{tag}>");
                }
                let attrs: HashMap<String, String> = HTML_ATTR.captures_iter(&c[3]).map(|a| (a[1].to_lowercase(), a.get(2).or(a.get(3)).or(a.get(4)).map_or(String::new(), |m| m.as_str().to_string()))).collect();
                if let (true, Some(href)) = (tag == "a", attrs.get("href")) {
                    let href = href.replace("&amp;", "&");
                    return open_link(&self.index.resolve(path, LinkKind::Markdown, &href), &href);
                }
                let mut s = format!("<{tag}");
                if let (true, Some(id)) = (ids, attrs.get("id").or(attrs.get("name"))) {
                    s.push_str(&format!(" id=\"{}\"", escape(id)));
                }
                for k in ["colspan", "rowspan", "start"] {
                    if let Some(v) = attrs.get(k) {
                        s.push_str(&format!(" {k}=\"{}\"", escape(v)));
                    }
                }
                s + ">"
            })
            .into_owned()
    }

    fn image(&self, kind: LinkKind, r: &Resolved, target: &str, alt: &str, st: &mut State) -> String {
        let is_picture = |p: &str| matches!(crate::paths::extension(p).as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg");
        match (&r.status, &r.path) {
            (LinkStatus::Attachment, Some(p)) if is_picture(p) => format!("<img data-attachment=\"{}\" alt=\"{}\">", escape(p), escape(alt)),
            (LinkStatus::Ok, Some(p)) if kind == LinkKind::Embed => self.embed(p, r.anchor.as_deref(), st),
            (LinkStatus::External, _) => format!("{}{} (picture on the web, not loaded)</a>", open_link(r, target), escape(alt)),
            _ => format!("{}{}</a>", open_link(r, target), escape(if alt.is_empty() { target } else { alt })),
        }
    }

    /// Show another document, or one section of it, in place. The source and its standing are always named.
    fn embed(&self, path: &str, anchor: Option<&str>, st: &mut State) -> String {
        let note = |m: &str| format!("<span class=\"cx-note\">{} ({})</span>", escape(m), escape(path));
        let Some(doc) = self.index.find(path) else { return note("Not found") };
        let key = (doc, anchor.unwrap_or("").to_string());
        if st.stack.contains(&key) || (anchor.is_none() && st.stack.iter().any(|k| k.0 == doc)) {
            return note("Not shown again inside itself");
        }
        if st.stack.len() > MAX_EMBED_DEPTH || st.embeds >= MAX_EMBEDS {
            return note("Too many documents inside one another; open it instead");
        }
        let Some(source) = (self.load)(path) else { return note("Could not be read") };
        let parsed = &self.index.entries[doc].doc;
        let (text, class) = match anchor {
            None => (&source[document::split_frontmatter(&source).1..], &self.index.classes[doc].0),
            Some(a) => {
                let of_block = || parsed.anchors.iter().find(|x| x.id == a);
                let Some(s) = parsed.sections.iter().position(|s| s.slug == a).or_else(|| of_block().map(|x| x.section)) else { return note("Heading not found") };
                let text = match (a.starts_with('^'), of_block()) {
                    // A block id names one paragraph: from its first line to the next empty line.
                    (true, Some(x)) => {
                        let from: usize = source.split_inclusive('\n').take(x.line - 1).map(str::len).sum();
                        let len: usize = source[from..].split_inclusive('\n').take_while(|l| !l.trim().is_empty()).map(str::len).sum();
                        &source[from..from + len]
                    }
                    _ => document::section_source(&source, parsed, s),
                };
                (text, &self.index.classes[doc].1[s])
            }
        };
        st.stack.push(key);
        st.embeds += 1;
        let inner = self.body(doc, text, None, st);
        st.stack.pop();
        let r = Resolved { status: LinkStatus::Ok, path: Some(path.into()), anchor: anchor.map(Into::into), candidates: vec![], note: None };
        format!("<section class=\"cx-embed\"><p class=\"cx-embed-source\">{}{}</a>{}</p>\n{inner}</section>", open_link(&r, path), escape(&parsed.title), all_badges(class))
    }
}

fn labels_alt(events: &[Event], end: usize) -> String {
    let start = events[..end].iter().rposition(|e| matches!(e, Event::Start(Tag::Image { .. }))).unwrap_or(end);
    document::plain(&events[start..end])
}

fn open_link(r: &Resolved, written: &str) -> String {
    let p = r.path.as_deref().map(escape).unwrap_or_default();
    let anchor = r.anchor.as_deref().map(|a| format!(" data-anchor=\"{}\"", escape(a))).unwrap_or_default();
    let (class, data, title) = match r.status {
        LinkStatus::Ok => ("cx-link", format!(" data-doc=\"{p}\"{anchor}"), r.note.clone().unwrap_or_default()),
        LinkStatus::BrokenAnchor => ("cx-link cx-broken-anchor", format!(" data-doc=\"{p}\"{anchor}"), "The heading this link names does not exist; it opens the document".into()),
        LinkStatus::Attachment => ("cx-link cx-attachment", format!(" data-attachment=\"{p}\""), String::new()),
        LinkStatus::Folder => ("cx-link cx-folder", format!(" data-folder=\"{p}\""), String::new()),
        LinkStatus::External => ("cx-link cx-external", format!(" data-external=\"{p}\""), format!("Web address: {written}")),
        LinkStatus::Ambiguous => ("cx-link cx-ambiguous", format!(" data-choices=\"{}\"", escape(&r.candidates.join("\n"))), format!("More than one match for {written}")),
        LinkStatus::Broken => return format!("<a class=\"cx-broken\" title=\"Nothing found for {}\">", escape(written)),
        LinkStatus::Outside => return format!("<a class=\"cx-broken\" title=\"Leads outside the vault: {}\">", escape(written)),
        LinkStatus::Blocked => return format!("<a class=\"cx-broken\" title=\"The Codex does not open this kind of address: {}\">", escape(written)),
    };
    let title = if title.is_empty() { title } else { format!(" title=\"{}\"", escape(&title)) };
    format!("<a class=\"{class}\" role=\"link\" tabindex=\"0\"{data}{title}>")
}

fn badge(kind: &str, text: &str, title: &str) -> String {
    format!(" <span class=\"cx-badge cx-{}\" title=\"{}\">{}</span>", kind.to_lowercase(), escape(title), escape(text))
}
/// Badges only where a section differs from the one around it, so they stand out.
fn badges(c: &Classification, around: &Classification) -> String {
    let mut s = String::new();
    let word = |c: &Classification| c.recorded.clone().unwrap_or_else(|| c.status.clone());
    let notable = !c.standing.in_force() || c.recorded.is_some();
    if notable && (word(c) != word(around) || c.standing != around.standing) {
        s.push_str(&badge(standing_class(c), &word(c), c.note.as_deref().unwrap_or(&c.basis)));
    }
    if let Some(a) = c.audience.as_ref().filter(|a| Some(*a) != around.audience.as_ref() && *a != "Shared") {
        s.push_str(&badge("audience", a, "Audience"));
    }
    s
}
fn all_badges(c: &Classification) -> String {
    let mut s = badge(standing_class(c), c.recorded.as_ref().unwrap_or(&c.status), &c.basis);
    if let Some(a) = &c.audience {
        s.push_str(&badge("audience", a, "Audience"));
    }
    s
}
fn standing_class(c: &Classification) -> &'static str {
    match c.standing {
        Standing::Proposed => "proposed",
        Standing::Superseded => "superseded",
        Standing::Archived => "archived",
        _ if c.status == "Approved" => "approved",
        _ => "mixed",
    }
}
