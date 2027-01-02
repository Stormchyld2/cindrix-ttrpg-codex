//! Prose between the editor and the file.
//!
//! The editor works on a small set of HTML; the file is Markdown. Nothing may be lost on the way: every block is
//! written as Markdown, read back and compared, and a block that Markdown cannot hold (a centred paragraph, an odd mix
//! of marks) is written as plain HTML inside the Markdown file. A document with something the editor does not know,
//! such as a table, is reported, so that it is never saved from there without it.
use std::collections::BTreeSet;
use std::fmt::Write;

use pulldown_cmark::{html, Options, Parser};

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Node {
    Text(String),
    El { tag: &'static str, align: Option<&'static str>, href: Option<String>, start: Option<u32>, kids: Vec<Node> },
}
use Node::{El, Text};

const BLOCKS: [&str; 19] = ["table", "thead", "tbody", "tr", "th", "td", "p", "h1", "h2", "h3", "h4", "h5", "h6", "blockquote", "ul", "ol", "li", "hr", "pre"];
const KNOWN: [(&str, &str); 25] = [
    ("p", "p"), ("h1", "h1"), ("h2", "h2"), ("h3", "h3"), ("h4", "h4"), ("h5", "h5"), ("h6", "h6"), ("blockquote", "blockquote"), ("ul", "ul"), ("ol", "ol"), ("li", "li"), ("hr", "hr"), ("pre", "pre"),
    ("br", "br"), ("strong", "strong"), ("b", "strong"), ("em", "em"), ("i", "em"), ("u", "u"), ("ins", "u"), ("s", "s"), ("del", "s"), ("strike", "s"), ("code", "code"), ("a", "a"),
];
/// What an export can also hold. A picture's address is its `href`, and its description is its text.
const ALSO: [&str; 7] = ["table", "thead", "tbody", "tr", "th", "td", "img"];
const VOID: [&str; 6] = ["br", "hr", "img", "input", "wbr", "col"];
const ALIGN: [&str; 3] = ["center", "right", "justify"];

pub(crate) fn is_block(n: &Node) -> bool {
    matches!(n, El { tag, .. } if BLOCKS.contains(tag))
}
fn el(tag: &'static str, kids: Vec<Node>) -> Node {
    El { tag, align: None, href: None, start: None, kids }
}

fn decode(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let known = rest.find(';').filter(|e| *e <= 10).and_then(|e| {
            let name = &rest[1..e];
            let c = match name {
                "amp" => '&', "lt" => '<', "gt" => '>', "quot" => '"', "apos" => '\'', "nbsp" => '\u{a0}',
                _ => char::from_u32(match name.strip_prefix('#')? { x if x.starts_with(['x', 'X']) => u32::from_str_radix(&x[1..], 16).ok()?, d => d.parse().ok()? })?,
            };
            Some((c, e + 1))
        });
        let (c, used) = known.unwrap_or(('&', 1));
        out.push(c);
        rest = &rest[used..];
    }
    out + rest
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// The value of one attribute of a start tag.
fn attribute(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find(name).map(|i| i + from) {
        from = i + name.len();
        if !lower.as_bytes()[..i].last().is_some_and(u8::is_ascii_whitespace) { continue }
        let after = tag[from..].trim_start();
        let Some(value) = after.strip_prefix('=').map(str::trim_start) else { continue };
        let quote = value.chars().next()?;
        return Some(decode(if quote == '"' || quote == '\'' { value[1..].split(quote).next()? } else { value.split([' ', '>']).next()? }));
    }
    None
}
/// The end of the tag that starts at 0, minding quoted attributes.
fn tag_end(s: &str) -> Option<usize> {
    let mut quote = None;
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (Some(q), c) if q == c => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return Some(i),
            _ => {}
        }
    }
    None
}

struct Open { tag: Option<&'static str>, name: String, align: Option<&'static str>, href: Option<String>, start: Option<u32>, kids: Vec<Node> }

/// Read HTML into the known set. What is not known is named in `lost`; its text is kept.
fn read(source: &str, lost: &mut BTreeSet<String>) -> Vec<Node> {
    read_as(source, lost, false)
}
fn read_as(source: &str, lost: &mut BTreeSet<String>, wide: bool) -> Vec<Node> {
    let mut stack = vec![Open { tag: None, name: String::new(), align: None, href: None, start: None, kids: vec![] }];
    let mut rest = source;
    fn close(stack: &mut Vec<Open>) {
        let o = stack.pop().expect("an open element");
        let parent = stack.last_mut().expect("the root stays");
        match o.tag {
            Some(tag) => parent.kids.push(El { tag, align: o.align, href: o.href, start: o.start, kids: o.kids }),
            None => parent.kids.extend(o.kids),
        }
    }
    while !rest.is_empty() {
        let Some(at) = rest.find('<') else {
            stack.last_mut().unwrap().kids.push(Text(decode(rest)));
            break;
        };
        if at > 0 {
            stack.last_mut().unwrap().kids.push(Text(decode(&rest[..at])));
            rest = &rest[at..];
        }
        if rest.starts_with("<!--") {
            let end = rest.find("-->").map_or(rest.len(), |e| e + 3);
            if &rest[..end] != "<!-- -->" { lost.insert("a comment".into()); } // An empty one keeps two lists apart.
            rest = &rest[end..];
            continue;
        }
        let Some(end) = tag_end(rest) else { stack.last_mut().unwrap().kids.push(Text(decode(rest))); break };
        let inside = &rest[1..end];
        rest = &rest[end + 1..];
        let closing = inside.starts_with('/');
        let name: String = inside.trim_start_matches('/').chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect::<String>().to_ascii_lowercase();
        if closing {
            if let Some(i) = stack.iter().rposition(|o| o.name == name).filter(|i| *i > 0) {
                while stack.len() > i { close(&mut stack) }
            }
            continue;
        }
        if ["script", "style"].contains(&name.as_str()) {
            lost.insert(format!("<{name}>"));
            rest = rest.to_ascii_lowercase().find(&format!("</{name}")).map_or("", |e| &rest[e..]);
            continue;
        }
        let tag = KNOWN.iter().find(|k| k.0 == name).map(|k| k.1).or_else(|| ALSO.iter().copied().find(|a| wide && *a == name));
        if tag.is_none() && !["div", "span"].contains(&name.as_str()) && !name.is_empty() {
            lost.insert(match name.as_str() { "img" => "a picture".into(), "table" | "thead" | "tbody" | "tr" | "th" | "td" => "a table".into(), "input" => "a checklist".into(), "sup" | "sub" | "section" => "a footnote or raised text".into(), n => format!("<{n}>") });
        }
        let style = attribute(inside, "style").unwrap_or_default().replace(' ', "").to_ascii_lowercase();
        let align = ALIGN.iter().copied().find(|a| style.contains(&format!("text-align:{a}")) || attribute(inside, "align").as_deref() == Some(a)).filter(|_| matches!(tag, Some("p" | "h1" | "h2" | "h3")));
        let href = (tag == Some("a")).then(|| attribute(inside, "href").unwrap_or_default()).or_else(|| (tag == Some("img")).then(|| attribute(inside, "src").unwrap_or_default()));
        let start = (tag == Some("ol")).then(|| attribute(inside, "start").and_then(|s| s.parse().ok())).flatten().filter(|n| *n != 1);
        let open = Open { tag, name: name.clone(), align, href, start, kids: if tag == Some("img") { attribute(inside, "alt").map(Text).into_iter().collect() } else { vec![] } };
        stack.push(open);
        if VOID.contains(&name.as_str()) || inside.ends_with('/') { close(&mut stack) }
    }
    while stack.len() > 1 { close(&mut stack) }
    settle(stack.pop().unwrap().kids, true)
}

/// Loose text becomes a paragraph where blocks belong, and white space that only separates blocks is dropped.
fn settle(kids: Vec<Node>, holds_blocks: bool) -> Vec<Node> {
    let kids: Vec<Node> = kids.into_iter().map(|n| match n {
        El { tag, align, href, start, kids } => El { tag, align, href, start, kids: settle(kids, ["blockquote", "li"].contains(&tag)) },
        t => t,
    }).fold(vec![], |mut v: Vec<Node>, n| {
        match (v.last_mut(), n) {
            (Some(Text(a)), Text(b)) => a.push_str(&b),
            (_, Text(t)) if t.is_empty() => {}
            (Some(El { tag: a, href: ha, kids: ka, .. }), El { tag: b, href: hb, kids: kb, .. }) if *a == b && *ha == hb && ["strong", "em", "u", "s", "code"].contains(&b) => {
                ka.extend(kb);
                let joined = settle(std::mem::take(ka), false);
                *ka = joined;
            }
            (_, n) => v.push(n),
        }
        v
    });
    let has_block = kids.iter().any(is_block);
    if !holds_blocks && !has_block { return kids }
    let mut out: Vec<Node> = vec![];
    let mut loose: Vec<Node> = vec![];
    let end = |loose: &mut Vec<Node>, out: &mut Vec<Node>| {
        let run = std::mem::take(loose);
        if run.iter().any(|n| !matches!(n, Text(t) if t.trim_matches(['\n', ' ', '\t']).is_empty())) {
            out.push(if holds_blocks { el("p", trimmed(run)) } else { return out.extend(run) });
        }
    };
    for n in kids {
        if is_block(&n) { end(&mut loose, &mut out); out.push(n) } else { loose.push(n) }
    }
    end(&mut loose, &mut out);
    out
}
fn trimmed(mut run: Vec<Node>) -> Vec<Node> {
    if let Some(Text(t)) = run.first_mut() { *t = t.trim_start_matches('\n').into() }
    if let Some(Text(t)) = run.last_mut() { *t = t.trim_end_matches('\n').into() }
    run
}

fn write_html(nodes: &[Node], out: &mut String) {
    for n in nodes {
        match n {
            Text(t) => out.push_str(&escape(t)),
            El { tag, align, href, start, kids } => {
                let _ = write!(out, "<{tag}");
                if let Some(a) = align { let _ = write!(out, " style=\"text-align: {a}\""); }
                if let Some(h) = href { let _ = write!(out, " href=\"{}\"", escape(h).replace('"', "&quot;")); }
                if let Some(s) = start { let _ = write!(out, " start=\"{s}\""); }
                out.push('>');
                if !VOID.contains(tag) { write_html(kids, out); let _ = write!(out, "</{tag}>"); }
            }
        }
    }
}
fn show(nodes: &[Node]) -> String {
    let mut s = String::new();
    write_html(nodes, &mut s);
    s
}

/// For exports: the same, with tables and pictures. Also says what it had to leave out.
pub(crate) fn to_nodes(md: &str) -> (Vec<Node>, BTreeSet<String>) {
    let mut lost = BTreeSet::new();
    let nodes = parse_as(md, &mut lost, true);
    (nodes, lost)
}
fn parse_markdown(md: &str, lost: &mut BTreeSet<String>) -> Vec<Node> {
    parse_as(md, lost, false)
}
fn parse_as(md: &str, lost: &mut BTreeSet<String>, wide: bool) -> Vec<Node> {
    let md = md.replace("\r\n", "\n");
    let mut out = String::new();
    let options = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES | Options::ENABLE_TASKLISTS;
    html::push_html(&mut out, Parser::new_ext(&md, options));
    read_as(&out, lost, wide)
}
/// What the editor shows for a Markdown text.
pub fn to_html(md: &str) -> String {
    show(&parse_markdown(md, &mut BTreeSet::new()))
}
/// Things in the text that the prose editor cannot show and would lose.
pub fn not_editable(md: &str) -> Vec<String> {
    let mut lost = BTreeSet::new();
    parse_markdown(md, &mut lost);
    lost.into_iter().collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Care { Light, Full }

fn text_md(t: &str, care: Care, out: &mut String) {
    let chars: Vec<char> = t.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        let word = |j: Option<&char>| j.is_some_and(|c| c.is_alphanumeric());
        let line_start = out.is_empty() || out.ends_with('\n');
        let escaped = match c {
            '\\' | '*' | '`' | '<' => true,
            '_' => !(word(i.checked_sub(1).and_then(|j| chars.get(j))) && word(chars.get(i + 1))),
            '~' => chars.get(i + 1) == Some(&'~') || (i > 0 && chars[i - 1] == '~') || care == Care::Full,
            '&' => chars.get(i + 1).is_some_and(|c| c.is_ascii_alphabetic() || *c == '#'),
            '#' | '>' | '+' | '-' | '=' | '|' => line_start || care == Care::Full,
            '[' | ']' | '!' => care == Care::Full,
            '.' | ')' => {
                let line = out.rsplit('\n').next().unwrap_or("");
                !line.is_empty() && line.len() < 10 && line.chars().all(|c| c.is_ascii_digit())
            }
            _ => false,
        };
        match c {
            '\t' => out.push_str("&#9;"),
            ' ' if line_start || chars.get(i + 1).is_none() || chars.get(i + 1) == Some(&'\n') => out.push(' '),
            '\n' => out.push('\n'),
            _ => { if escaped { out.push('\\') } out.push(c) }
        }
    }
}
fn inline_md(kids: &[Node], care: Care, out: &mut String) {
    for n in kids {
        match n {
            Text(t) => text_md(t, care, out),
            El { tag: "br", .. } => out.push_str("\\\n"),
            El { tag: "img", href, kids, .. } => { let mut alt = String::new(); inline_md(kids, Care::Full, &mut alt); let _ = write!(out, "![{alt}]({})", href.as_deref().unwrap_or("")); }
            El { tag: "code", kids, .. } => {
                let inner: String = kids.iter().map(|k| if let Text(t) = k { t.as_str() } else { "\0" }).collect();
                let fence = "`".repeat(inner.split(|c| c != '`').map(str::len).max().unwrap_or(0) + 1);
                let pad = if inner.starts_with('`') || inner.ends_with('`') { " " } else { "" };
                let _ = write!(out, "{fence}{pad}{inner}{pad}{fence}");
            }
            El { tag, href, kids, .. } => {
                let mut inner = String::new();
                inline_md(kids, care, &mut inner);
                // A mark must touch a word, so white space at its edges goes outside.
                let core = inner.trim_matches(' ');
                let lead = &inner[..inner.len() - inner.trim_start_matches(' ').len()];
                let tail = if core.is_empty() { "" } else { &inner[inner.trim_end_matches(' ').len()..] };
                let (open, close) = match *tag { "strong" => ("**".into(), "**".into()), "em" => ("*".into(), "*".into()), "s" => ("~~".into(), "~~".into()), "u" => ("<u>".to_string(), "</u>".to_string()), "a" => ("[".into(), format!("]({})", match href.as_deref().unwrap_or("") { h if h.contains([' ', '(', ')', '<']) => format!("<{h}>"), h => h.into() })), _ => (String::new(), String::new()) };
                if core.is_empty() { out.push_str(lead) } else { let _ = write!(out, "{lead}{open}{core}{close}{tail}"); }
            }
        }
    }
}
fn indent(s: &str, first: &str, rest: &str) -> String {
    s.lines().enumerate().map(|(i, l)| if l.is_empty() && i > 0 { rest.trim_end().to_string() } else { format!("{}{l}", if i == 0 { first } else { rest }) }).collect::<Vec<_>>().join("\n")
}
fn block_md(n: &Node, care: Care) -> String {
    let mut s = String::new();
    match n {
        El { tag: "hr", .. } => "---".into(),
        El { tag: "blockquote", kids, .. } => indent(&blocks_md(kids), "> ", "> "),
        El { tag: tag @ ("ul" | "ol"), start, kids, .. } => {
            let one_line = kids.iter().all(|k| matches!(k, El { tag: "li", kids, .. } if kids.len() <= 1 || kids.iter().skip(1).all(|k| matches!(k, El { tag: "ul" | "ol", .. }))));
            kids.iter().enumerate().map(|(i, k)| {
                let El { kids, .. } = k else { return String::new() };
                let mark = if *tag == "ul" { "- ".to_string() } else { format!("{}. ", start.unwrap_or(1) + i as u32) };
                let inner = if one_line { kids.iter().map(|k| checked(k)).collect::<Vec<_>>().join("\n") } else { blocks_md(kids) };
                if inner.is_empty() { mark.trim_end().to_string() } else { indent(&inner, &mark, &" ".repeat(mark.len())) }
            }).collect::<Vec<_>>().join(if one_line { "\n" } else { "\n\n" })
        }
        El { tag, kids, .. } if tag.starts_with('h') => { inline_md(kids, care, &mut s); format!("{} {s}", "#".repeat(tag[1..].parse().unwrap_or(1))) }
        El { tag: "p", kids, .. } => { inline_md(kids, care, &mut s); s }
        _ => show(std::slice::from_ref(n)),
    }
}
pub(crate) fn block(n: &Node) -> String { checked(n) }
pub(crate) fn inline(kids: &[Node]) -> String {
    let mut s = String::new();
    inline_md(kids, Care::Light, &mut s);
    s
}
/// One block as Markdown that is proven to read back the same, or else as HTML.
fn checked(n: &Node) -> String {
    let wanted = show(std::slice::from_ref(n));
    for care in [Care::Light, Care::Full] {
        let md = block_md(n, care);
        if !md.contains('\0') && !md.is_empty() && to_html(&md) == wanted { return md }
    }
    wanted.replace('\n', "&#10;")
}
fn blocks_md(nodes: &[Node]) -> String {
    let mut out = String::new();
    let mut before: Option<&str> = None;
    for n in nodes {
        let tag = if let El { tag, .. } = n { Some(*tag) } else { None };
        // Two lists in a row would be read as one.
        if before == tag && matches!(tag, Some("ul" | "ol")) { out.push_str("\n\n<!-- -->"); }
        if !out.is_empty() { out.push_str("\n\n") }
        out.push_str(&checked(n));
        before = tag;
    }
    out
}
/// Spaces at the start and end of a line have no place in Markdown and none on paper. Tabs and hard spaces stay.
/// True when something other than spaces was met.
fn trim_edge(kids: &mut Vec<Node>, start: bool) -> bool {
    while !kids.is_empty() {
        let i = if start { 0 } else { kids.len() - 1 };
        match &mut kids[i] {
            Text(t) => { *t = if start { t.trim_start_matches(' ') } else { t.trim_end_matches(' ') }.to_string(); if !t.is_empty() { return true } }
            El { tag: "br" | "img" | "code", .. } => return true,
            El { kids: inner, .. } => if trim_edge(inner, start) { return true },
        }
        kids.remove(i);
    }
    false
}
fn tidy(nodes: &mut Vec<Node>) {
    for n in nodes.iter_mut() {
        if let El { tag, kids, .. } = n {
            if *tag == "p" || (tag.len() == 2 && tag.starts_with('h') && *tag != "hr") {
                trim_edge(kids, true);
                trim_edge(kids, false);
                // The same beside a line break.
                let mut out: Vec<Node> = vec![];
                for part in std::mem::take(kids) {
                    if matches!(part, El { tag: "br", .. }) { while let Some(Text(t)) = out.last_mut() { *t = t.trim_end_matches(' ').to_string(); if t.is_empty() { out.pop(); } else { break } } out.push(part); }
                    else if let (Text(t), Some(El { tag: "br", .. })) = (&part, out.last()) { let t = t.trim_start_matches(' '); if !t.is_empty() { out.push(Text(t.to_string())); } }
                    else { out.push(part) }
                }
                *kids = out;
            } else { tidy(kids) }
        }
    }
}
/// What is written to the file for the editor's HTML.
pub fn to_markdown(source: &str) -> String {
    let mut nodes = read(source, &mut BTreeSet::new());
    tidy(&mut nodes);
    // Empty paragraphs at the end are where the cursor was, not something written.
    let last = nodes.iter().rposition(|n| !matches!(n, El { tag: "p", kids, .. } if kids.is_empty())).map_or(0, |i| i + 1);
    blocks_md(&nodes[..last])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(html: &str) -> String {
        let md = to_markdown(html);
        assert!(not_editable(&md).is_empty(), "our own text can be edited again: {md}");
        assert_eq!(to_html(&md), html, "\nthrough:\n{md}");
        assert_eq!(to_markdown(&to_html(&md)), md, "a second save changes nothing");
        md
    }

    #[test]
    fn ordinary_prose_is_ordinary_markdown() {
        assert_eq!(same("<p>The tide <strong>bell</strong> rang <em>twice</em>.</p><p>Nobody came.</p>"), "The tide **bell** rang *twice*.\n\nNobody came.");
        assert_eq!(same("<h2>Morning</h2><blockquote><p>We sail.</p><p>Now.</p></blockquote><hr><p>x</p>"), "## Morning\n\n> We sail.\n>\n> Now.\n\n---\n\nx");
        assert_eq!(same("<ul><li><p>rope</p></li><li><p>salt</p></li></ul>"), "- rope\n- salt");
        assert_eq!(same("<p>She keeps [[Salt Gate]] - 3 * 4 snake_case_name.</p>"), "She keeps [[Salt Gate]] - 3 \\* 4 snake_case_name.");
    }
    #[test]
    fn nothing_the_editor_can_make_is_lost() {
        for html in [
            "<p>one<br>two</p>", "<p>\tIndented.</p>", "<p style=\"text-align: center\">* * *</p>", "<p style=\"text-align: right\">THE <strong>END</strong></p>",
            "<p><u>under</u> and <s>struck</s> and <code>a`b</code></p>", "<p><strong>a</strong><em>b</em>c</p>", "<p>un<em>believ</em>able</p>", "<p><strong>bold <em>both</em></strong><em> it</em></p>",
            "<p>x<strong> spaced </strong>x</p>", "<p># not a heading</p>", "<p>1. not a list</p>", "<p>- nor this</p>", "<p>5 &lt; 6 &amp; 7 &gt; 2 &amp;amp; `tick` \\ ~~no~~ *no* _no_ **no**</p>",
            "<p>[no](link) ![no](pic) &lt;b&gt;no&lt;/b&gt;</p>", "<p><a href=\"https://example.com/a b\">go</a></p>", "<p></p><p>after a gap</p>", "<p>a</p><p></p><p></p><p>b</p>",
            "<ol start=\"3\"><li><p>three</p></li><li><p>four</p><ul><li><p>deep</p></li></ul></li></ol>", "<ul><li><p>a</p><p>b</p></li></ul>", "<ul><li><p>a</p></li></ul><ul><li><p>b</p></li></ul>",
            "<p>two  spaces</p>", "<p>nb\u{a0}sp — “quoted” … é 汉</p>", "<h1># hash</h1>", "<p>=</p>", "<p>a | b</p><p>---</p>", "<blockquote><p style=\"text-align: center\">mid</p></blockquote>",
            "<h2 style=\"text-align: center\">Part</h2>", "<p><strong>x</strong>y<strong>z</strong></p>", "<p>!</p>", "<p><em>a*b</em></p>", "<p>a<br><br>b</p>", "<p>[x]: not a definition</p>",
        ] { same(html); }
    }
    #[test]
    fn spaces_at_the_edge_of_a_line_do_not_turn_prose_into_markup() {
        assert_eq!(to_markdown("<p> It rang twice. <strong>Nobody came. </strong></p>"), "It rang twice. **Nobody came.**");
        assert_eq!(to_markdown("<p>one <br> two</p><p> </p><p>x</p>"), to_markdown("<p>one<br>two</p><p></p><p>x</p>"));
        assert_eq!(to_markdown("<h2> Part </h2><blockquote><p><em> </em>a </p></blockquote>"), "## Part\n\n> a");
    }
    #[test]
    fn what_the_editor_does_not_know_is_reported() {
        assert!(not_editable("Plain *text* with a [link](x.md) and [[Page]].\n\n- a\n- b").is_empty());
        assert_eq!(not_editable("| a | b |\n|---|---|\n| 1 | 2 |"), ["a table"]);
        assert_eq!(not_editable("![map](m.png)"), ["a picture"]);
        assert!(!not_editable("text[^1]\n\n[^1]: note").is_empty());
        assert_eq!(not_editable("a <!-- keep --> b"), ["a comment"]);
    }
    #[test]
    fn unsafe_markup_never_reaches_the_editor() {
        let html = to_html("<img src=x onerror=alert(1)><script>alert(1)</script>\n\n<p onclick=\"x()\">hi</p>\n\n<a href='x' onmouseover='y'>z</a>");
        assert!(!html.contains("script") && !html.contains("onclick") && !html.contains("onerror") && !html.contains("onmouseover"), "{html}");
        assert!(to_html("[x](javascript:alert(1))").contains("href"), "links are shown but the editor never follows them");
    }
}
