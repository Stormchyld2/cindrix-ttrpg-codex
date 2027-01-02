//! Copies of a project for others to read: a manuscript for an editor, an ebook, a handout for the players.
//!
//! Everything goes through one tree of blocks (`prose::to_nodes`), so every format holds the same text. Files are
//! written to the project's own "Exports & Print" folder. What cannot be put in a format is said, never dropped quietly.
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::{Cursor, Write as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

use crate::commands::{manuscript_ops, staging::replace_file_atomically};
use crate::document::service::read_document;
use crate::models::SceneType;
use crate::prose::{self, Node, Node::{El, Text}};

type Result<T> = std::result::Result<T, String>;
pub const FOLDER: &str = "Exports & Print";

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format { Markdown, Text, Html, Docx, Epub, Longform, Scrivener, Novelwriter }

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Heading { #[default] Title, Number, Both, None }

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Options {
    pub format: Format,
    /// The name of the file, without its ending.
    pub name: String,
    pub title: String,
    #[serde(default)] pub author: String,
    /// Pages to take. Empty means the manuscript.
    #[serde(default)] pub pages: Vec<String>,
    /// Chapters to take, by id. Empty means all of them.
    #[serde(default)] pub chapters: Vec<String>,
    #[serde(default)] pub headings: Heading,
    #[serde(default)] pub scene_titles: bool,
    #[serde(default)] pub synopses: bool,
    /// Only what happens, scene by scene, without the text.
    #[serde(default)] pub treatment: bool,
    /// Address, telephone and mail for the first page of a manuscript for editors.
    #[serde(default)] pub contact: String,
    /// Standard manuscript format: Times New Roman 12, double spaced, a running header. Otherwise set for reading.
    #[serde(default)] pub submission: bool,
    #[serde(default)] pub a4: bool,
    /// Leave out what is marked for the Gamemaster only.
    #[serde(default)] pub for_players: bool,
    /// A file with that name may be replaced.
    #[serde(default)] pub replace: bool,
}
impl Options { fn with_plans(&self) -> bool { self.synopses || self.treatment } }
#[derive(Debug, Serialize)]
pub struct Exported { pub path: String, pub bytes: u64, pub words: usize, pub parts: usize, pub left_out: Vec<String> }

struct Scene { title: String, synopsis: String, nodes: Vec<Node> }
struct Part { title: String, is_part: bool, synopsis: String, scenes: Vec<Scene> }
struct Picture { source: String, name: String, bytes: Vec<u8>, size: (u32, u32) }
struct Book<'a> { o: &'a Options, parts: Vec<Part>, pictures: Vec<Picture>, left_out: BTreeSet<String> }

/// A name every system takes: no path, no reserved characters or names.
fn file_name(name: &str) -> Result<String> {
    let clean: String = name.trim().chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).collect();
    let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    let clean = clean.trim_matches(['.', ' ']).chars().take(120).collect::<String>().trim_end_matches(['.', ' ']).to_string();
    let stem = clean.split('.').next().unwrap_or("").trim().to_ascii_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.as_bytes()[3].is_ascii_digit());
    if clean.is_empty() || reserved { Err("Give the file another name.".into()) } else { Ok(clean) }
}
/// Characters that XML cannot hold are dropped.
fn xml(s: &str) -> String {
    s.chars().filter(|c| matches!(c, '\t' | '\n') || (*c >= ' ' && !matches!(c, '\u{fffe}' | '\u{ffff}'))).collect::<String>().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
fn plain(nodes: &[Node]) -> String {
    nodes.iter().map(|n| match n { Text(t) => t.clone(), El { tag: "br", .. } => "\n".into(), El { tag: "img", .. } => String::new(), El { kids, .. } => plain(kids) }).collect()
}
fn words(nodes: &[Node]) -> usize {
    nodes.iter().map(|n| match n { El { tag, kids, .. } if ["blockquote", "ul", "ol", "li", "table", "thead", "tbody", "tr"].contains(tag) => words(kids), n => plain(std::slice::from_ref(n)).split_whitespace().count() }).sum()
}

/// `[[Page]]` and `[[Page|words]]` are only words outside the project.
fn unlink(nodes: &mut [Node]) {
    for n in nodes {
        match n {
            Text(t) => while let Some(a) = t.find("[[") {
                let Some(b) = t[a..].find("]]").map(|b| a + b) else { break };
                let inside = &t[a + 2..b];
                let shown = inside.rsplit_once('|').map_or_else(|| inside.split('#').next().filter(|s| !s.is_empty()).unwrap_or(inside), |x| x.1).to_string();
                t.replace_range(a..b + 2, &shown);
            },
            El { tag: "code" | "pre", .. } => {}
            El { kids, .. } => unlink(kids),
        }
    }
}
/// Links to other files of the project lead nowhere in a copy; web and mail addresses stay.
fn links(nodes: &mut [Node]) {
    for n in nodes {
        if let El { tag, href, kids, .. } = n {
            if *tag == "a" && !href.as_deref().is_some_and(|h| ["https://", "http://", "mailto:"].iter().any(|p| h.to_ascii_lowercase().starts_with(p))) { *href = None }
            links(kids);
        }
    }
}

fn for_gm(title: &str) -> bool {
    let t = title.to_lowercase().replace(['-', '_', ':'], " ");
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    t.contains("gm only") || t.contains("gamemaster only") || t.contains("game master only") || t == "gm notes" || t.starts_with("secrets")
}
/// Remove a heading marked for the Gamemaster with everything under it.
fn without_gm(nodes: Vec<Node>, out: &mut BTreeSet<String>, page: &str) -> Vec<Node> {
    let mut hiding = None;
    nodes.into_iter().filter(|n| {
        if let El { tag, kids, .. } = n {
            if let Some(level) = tag.strip_prefix('h').and_then(|l| l.parse::<u8>().ok()) {
                if hiding.is_some_and(|h| level <= h) { hiding = None }
                let title = plain(kids);
                if hiding.is_none() && for_gm(&title) { hiding = Some(level); out.insert(format!("{page}: \"{}\", for the Gamemaster", title.trim())); }
            }
        }
        hiding.is_none()
    }).collect()
}

fn percent_decode(s: &str) -> String {
    percent_encoding::percent_decode_str(s).decode_utf8_lossy().into_owned()
}
fn image_size(b: &[u8]) -> Option<(u32, u32)> {
    let be = |at: usize| Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?));
    if b.starts_with(b"\x89PNG\r\n\x1a\n") { return Some((be(16)?, be(20)?)) }
    if b.starts_with(b"GIF8") { return Some((u16::from_le_bytes(b.get(6..8)?.try_into().ok()?).into(), u16::from_le_bytes(b.get(8..10)?.try_into().ok()?).into())) }
    if b.starts_with(&[0xff, 0xd8]) {
        let mut i = 2;
        while let Some(&[0xff, m, h, l]) = b.get(i..i + 4).and_then(|s| <&[u8; 4]>::try_from(s).ok()) {
            if (0xc0..=0xcf).contains(&m) && ![0xc4, 0xc8, 0xcc].contains(&m) {
                let two = |at: usize| Some(u32::from(u16::from_be_bytes(b.get(at..at + 2)?.try_into().ok()?)));
                return Some((two(i + 7)?, two(i + 5)?));
            }
            i += 2 + usize::from(u16::from_be_bytes([h, l]));
        }
    }
    None
}
fn kind(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("") { "png" => "image/png", "gif" => "image/gif", _ => "image/jpeg" }
}

impl Book<'_> {
    /// Read the pictures that the text shows. One that cannot be used becomes its description.
    fn collect(&mut self, root: &Path, page: &Path, nodes: &mut [Node]) {
        for n in nodes {
            let El { tag, href, kids, .. } = n else { continue };
            if *tag != "img" { self.collect(root, page, kids); continue }
            let source = href.clone().unwrap_or_default();
            if self.pictures.iter().any(|p| p.source == source) { continue }
            let wanted = percent_decode(&source);
            let found = [page.parent().map(|d| d.join(&wanted)), Some(PathBuf::from(&wanted))].into_iter().flatten().filter_map(|p| {
                // `..` is resolved by name, and nothing outside the project is read.
                let mut clean = PathBuf::new();
                for c in p.components() { match c { std::path::Component::Normal(x) => clean.push(x), std::path::Component::ParentDir => { if !clean.pop() { return None } } std::path::Component::CurDir => {} _ => return None } }
                crate::story_development::read_story_asset(root, &clean).ok()
            }).next();
            match found.and_then(|b| image_size(&b).map(|s| (b, s))).filter(|(_, s)| s.0 > 0 && s.1 > 0) {
                Some((bytes, size)) => {
                    let ext = if bytes.starts_with(b"\x89PNG") { "png" } else if bytes.starts_with(b"GIF8") { "gif" } else { "jpg" };
                    self.pictures.push(Picture { name: format!("picture-{}.{ext}", self.pictures.len() + 1), source, bytes, size });
                }
                None => { self.left_out.insert(format!("{}: the picture {source} (not found in the project, or not a PNG, JPEG or GIF)", page.display())); *tag = "em"; *href = None; }
            }
        }
    }
    fn picture(&self, source: Option<&String>) -> Option<(usize, &Picture)> {
        self.pictures.iter().enumerate().find(|(_, p)| Some(&p.source) == source)
    }
    fn nodes(&mut self, root: &Path, page: &Path, md: &str) -> Vec<Node> {
        let (mut nodes, lost) = prose::to_nodes(md);
        for l in lost { self.left_out.insert(format!("{}: {l}", page.display())); }
        if self.o.for_players { nodes = without_gm(nodes, &mut self.left_out, &page.display().to_string()) }
        unlink(&mut nodes);
        links(&mut nodes);
        self.collect(root, page, &mut nodes);
        nodes
    }

    fn read(&mut self, root: &Path, id: String) -> Result<()> {
        if self.o.pages.is_empty() { return self.manuscript(root, id) }
        for path in &self.o.pages {
            let relative = PathBuf::from(path);
            let d = read_document(root, &relative)?;
            let field = |k: &str| d.metadata.get(k).and_then(|v| v.as_str()).map(str::to_string);
            if self.o.for_players && field("visibility").is_some_and(|v| { let v = v.to_lowercase(); v.contains("gm") || v.contains("gamemaster") || v == "private" }) {
                self.left_out.insert(format!("{path}: the whole page, for the Gamemaster"));
                continue;
            }
            let title = d.title.clone().unwrap_or_else(|| relative.file_stem().unwrap_or_default().to_string_lossy().into_owned());
            let mut nodes = self.nodes(root, &relative, &d.body);
            // The page's own first heading would repeat its title.
            if matches!(nodes.first(), Some(El { tag: "h1", kids, .. }) if plain(kids).trim() == title.trim()) { nodes.remove(0); }
            self.parts.push(Part { title, is_part: false, synopsis: String::new(), scenes: vec![Scene { title: String::new(), synopsis: String::new(), nodes }] });
        }
        Ok(())
    }
    fn manuscript(&mut self, root: &Path, id: String) -> Result<()> {
        let m = manuscript_ops::get_write_projection(root.to_string_lossy().into_owned(), id.clone())?;
        let files = manuscript_ops::get_chapter_files(root.to_string_lossy().into_owned(), id)?;
        for c in m.chapters.iter().filter(|c| !c.archived && (self.o.chapters.is_empty() || self.o.chapters.contains(&c.id.to_string()))) {
            // The editor's text leaves out what the editor cannot show, so such a chapter is said to be incomplete.
            if let Some(f) = files.iter().find(|f| f.chapter_id == c.id.to_string()) {
                for l in &f.not_editable { self.left_out.insert(format!("{}: {l}", c.title)); }
            }
            let mut scenes = vec![];
            for s in m.scenes_by_chapter.get(&c.id.to_string()).into_iter().flatten().filter(|s| !s.archived) {
                if s.scene_type != SceneType::Normal {
                    if s.prose.as_deref().is_some_and(|p| !p.trim().is_empty()) { self.left_out.insert(format!("{}: \"{}\" is not marked as part of the book", c.title, s.title)); }
                    continue;
                }
                let md = if self.o.treatment { String::new() } else { prose::to_markdown(s.prose.as_deref().unwrap_or("")) };
                let nodes = self.nodes(root, Path::new(&c.title), &md);
                if self.o.treatment && s.synopsis.as_deref().is_none_or(|t| t.trim().is_empty()) { self.left_out.insert(format!("{}: \"{}\" has no summary", c.title, s.title)); }
                scenes.push(Scene { title: s.title.clone(), synopsis: s.synopsis.clone().unwrap_or_default(), nodes });
            }
            // A scene that is only planned is not in the book, unless its plan was asked for.
            scenes.retain(|s| !s.nodes.is_empty() || (self.o.with_plans() && !s.synopsis.trim().is_empty()));
            self.parts.push(Part { title: c.title.clone(), is_part: c.is_part, synopsis: c.synopsis.clone().unwrap_or_default(), scenes });
        }
        Ok(())
    }
    /// The heading of each part, numbered over the chapters only.
    fn headings(&self) -> Vec<String> {
        let mut n = 0;
        self.parts.iter().map(|p| {
            if p.is_part || !self.o.pages.is_empty() { return p.title.clone() }
            n += 1;
            match self.o.headings { Heading::Title => p.title.clone(), Heading::Number => format!("Chapter {n}"), Heading::Both => format!("Chapter {n}: {}", p.title), Heading::None => String::new() }
        }).collect()
    }
    fn contact(&self) -> impl Iterator<Item = &str> { self.o.contact.lines().map(str::trim).filter(|l| self.o.submission && !l.is_empty()) }
    fn words(&self) -> usize {
        self.parts.iter().flat_map(|p| &p.scenes).map(|s| words(&s.nodes)).sum()
    }
    /// The blocks of a part in order, with breaks between scenes and what else was asked for.
    fn flow(&self, p: &Part) -> Vec<Node> {
        let plans = self.o.with_plans();
        let slant = if self.o.treatment { "span" } else { "em" };
        let el = |tag, text: &str| El { tag, align: None, href: None, start: None, kids: vec![Text(text.into())] };
        let mut out = vec![];
        if plans && !p.synopsis.trim().is_empty() { out.push(El { tag: "p", align: None, href: None, start: None, kids: vec![el(slant, p.synopsis.trim())] }) }
        for (i, s) in p.scenes.iter().enumerate() {
            if (self.o.scene_titles || self.o.treatment) && !s.title.is_empty() { out.push(el("h2", &s.title)) }
            else if i > 0 { out.push(El { tag: "hr", align: None, href: None, start: None, kids: vec![] }) }
            if plans && !s.synopsis.trim().is_empty() { out.push(El { tag: "p", align: None, href: None, start: None, kids: vec![el(slant, s.synopsis.trim())] }) }
            out.extend(s.nodes.iter().cloned());
        }
        out
    }

    // ---- HTML and EPUB

    fn html(&self, nodes: &[Node], out: &mut String, inside: &dyn Fn(usize, &Picture) -> String) {
        for n in nodes {
            match n {
                Text(t) => out.push_str(&xml(t)),
                El { tag: "img", href, kids, .. } => if let Some((i, p)) = self.picture(href.as_ref()) { let _ = write!(out, "<img src=\"{}\" alt=\"{}\"/>", inside(i, p), xml(&plain(kids))); },
                El { tag: t @ ("br" | "hr"), .. } => { let _ = write!(out, "<{t}/>"); }
                El { tag: "a", href: None, kids, .. } => self.html(kids, out, inside),
                El { tag, align, href, start, kids } => {
                    let _ = write!(out, "<{tag}");
                    if let Some(a) = align { let _ = write!(out, " style=\"text-align: {a}\""); }
                    if let Some(h) = href { let _ = write!(out, " href=\"{}\"", xml(h)); }
                    if let Some(s) = start { let _ = write!(out, " start=\"{s}\""); }
                    out.push('>');
                    self.html(kids, out, inside);
                    let _ = write!(out, "</{tag}>");
                    if prose::is_block(n) { out.push('\n') }
                }
            }
        }
    }
    fn css(&self) -> String {
        let (font, line) = if self.o.submission { ("\"Times New Roman\", Times, serif", "2") } else { ("Georgia, serif", "1.6") };
        format!("body {{ max-width: 42em; margin: 2em auto; padding: 0 1em; font: 1em/{line} {font}; }}\nh1, h2, h3, h4 {{ line-height: 1.25; }}\nh1 {{ margin: 3em 0 1.5em; }}\nimg {{ max-width: 100%; height: auto; }}\ntable {{ width: 100%; border-collapse: collapse; }}\nth, td {{ padding: 0.3em 0.5em; border: 1px solid #999; text-align: left; vertical-align: top; }}\nblockquote {{ margin: 1em 2em; }}\nhr {{ border: 0; text-align: center; }}\nhr::before {{ content: \"* * *\"; }}\n.author {{ text-align: center; }}\n.title {{ text-align: center; }}\n{}", if self.o.pages.is_empty() { "p { margin: 0; }\np + p { text-indent: 1.5em; }\n" } else { "" })
    }
    fn sections(&self) -> String {
        use base64::Engine;
        let mut body = String::new();
        for (p, h) in self.parts.iter().zip(self.headings()) {
            body.push_str("<section>\n");
            if !h.is_empty() { let _ = writeln!(body, "<h1>{}</h1>", xml(&h)); }
            self.html(&self.flow(p), &mut body, &|_, p| format!("data:{};base64,{}", kind(&p.name), base64::engine::general_purpose::STANDARD.encode(&p.bytes)));
            body.push_str("</section>\n");
        }
        body
    }
    fn to_html(&self) -> String {
        let contact = self.contact().map(xml).collect::<Vec<_>>().join("<br/>");
        let mut body = if contact.is_empty() { String::new() } else { format!("<address>{contact}</address>\n") };
        body += &format!("<h1 class=\"title\">{}</h1>\n", xml(&self.o.title));
        if !self.o.author.trim().is_empty() { let _ = writeln!(body, "<p class=\"author\">{}</p>", xml(self.o.author.trim())); }
        body += &self.sections();
        format!("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\"/>\n<meta name=\"viewport\" content=\"width=device-width\"/>\n<title>{}</title>\n<style>\n{}</style>\n</head>\n<body>\n{body}</body>\n</html>\n", xml(&self.o.title), self.css())
    }
    fn to_epub(&self) -> Result<Vec<u8>> {
        let page = |title: &str, body: &str| format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" xml:lang=\"en\" lang=\"en\">\n<head><title>{}</title><link rel=\"stylesheet\" type=\"text/css\" href=\"book.css\"/></head>\n<body>\n{body}</body>\n</html>\n", xml(title));
        let mut z = Zipped::new();
        // Readers know the format by this file: first, and not compressed.
        z.stored("mimetype", b"application/epub+zip")?;
        z.add("META-INF/container.xml", b"<?xml version=\"1.0\"?>\n<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"OEBPS/book.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>")?;
        z.add("OEBPS/book.css", self.css().as_bytes())?;
        let author = self.o.author.trim();
        z.add("OEBPS/title.xhtml", page(&self.o.title, &format!("<h1 class=\"title\">{}</h1>\n<p class=\"author\">{}</p>\n", xml(&self.o.title), xml(author))).as_bytes())?;
        let (mut manifest, mut spine, mut nav) = (String::new(), String::new(), String::new());
        for (i, (p, h)) in self.parts.iter().zip(self.headings()).enumerate() {
            let mut body = if h.is_empty() { String::new() } else { format!("<h1>{}</h1>\n", xml(&h)) };
            self.html(&self.flow(p), &mut body, &|_, p| p.name.clone());
            let shown = if h.is_empty() { format!("{}", i + 1) } else { h };
            z.add(&format!("OEBPS/part-{}.xhtml", i + 1), page(&shown, &body).as_bytes())?;
            let n = i + 1;
            let _ = write!(manifest, "<item id=\"part-{n}\" href=\"part-{n}.xhtml\" media-type=\"application/xhtml+xml\"/>");
            let _ = write!(spine, "<itemref idref=\"part-{n}\"/>");
            let _ = write!(nav, "<li><a href=\"part-{n}.xhtml\">{}</a></li>", xml(&shown));
        }
        for (i, p) in self.pictures.iter().enumerate() {
            z.add(&format!("OEBPS/{}", p.name), &p.bytes)?;
            let _ = write!(manifest, "<item id=\"picture-{i}\" href=\"{}\" media-type=\"{}\"/>", p.name, kind(&p.name));
        }
        z.add("OEBPS/nav.xhtml", page("Contents", &format!("<nav epub:type=\"toc\"><h1>Contents</h1><ol>{nav}</ol></nav>\n")).as_bytes())?;
        let creator = if author.is_empty() { String::new() } else { format!("<dc:creator>{}</dc:creator>", xml(author)) };
        z.add("OEBPS/book.opf", format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"id\" xml:lang=\"en\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:identifier id=\"id\">urn:uuid:{}</dc:identifier><dc:title>{}</dc:title><dc:language>en</dc:language>{creator}<meta property=\"dcterms:modified\">{}</meta></metadata><manifest><item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/><item id=\"css\" href=\"book.css\" media-type=\"text/css\"/><item id=\"title\" href=\"title.xhtml\" media-type=\"application/xhtml+xml\"/>{manifest}</manifest><spine><itemref idref=\"title\"/><itemref idref=\"nav\"/>{spine}</spine></package>", Uuid::new_v4(), xml(&self.o.title), chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ")).as_bytes())?;
        z.end()
    }

    // ---- Markdown and plain text

    fn to_markdown(&self) -> String {
        let mut out = format!("# {}\n", self.o.title);
        if !self.o.author.trim().is_empty() { let _ = write!(out, "\n{}\n", self.o.author.trim()); }
        for (p, h) in self.parts.iter().zip(self.headings()) {
            if !h.is_empty() { let _ = write!(out, "\n## {h}\n"); }
            let _ = write!(out, "\n{}\n", self.md(&self.flow(p)));
        }
        out
    }
    fn md(&self, nodes: &[Node]) -> String {
        nodes.iter().map(|n| match n {
            El { tag: "table", .. } => {
                let rows = rows(n);
                let line = |r: &Vec<&Vec<Node>>| format!("| {} |", r.iter().map(|c| prose::inline(c).replace('|', "\\|").replace(['\n', '\\'], " ")).collect::<Vec<_>>().join(" | "));
                let mut out: Vec<String> = rows.iter().map(line).collect();
                if let Some(first) = rows.first() { out.insert(1, format!("|{}", " --- |".repeat(first.len()))) }
                out.join("\n")
            }
            n => prose::block(n),
        }).collect::<Vec<_>>().join("\n\n")
    }
    fn to_text(&self) -> String {
        fn block(n: &Node, before: &str, out: &mut String) {
            match n {
                Text(t) => { let _ = writeln!(out, "{before}{t}\n"); }
                El { tag: "hr", .. } => out.push_str("* * *\n\n"),
                El { tag: "blockquote", kids, .. } => for k in kids { block(k, &format!("{before}    "), out) },
                El { tag: tag @ ("ul" | "ol"), kids, start, .. } => for (i, k) in kids.iter().enumerate() {
                    let El { kids, .. } = k else { continue };
                    let mark = if *tag == "ul" { "- ".into() } else { format!("{}. ", start.unwrap_or(1) + i as u32) };
                    let mut inner = String::new();
                    if kids.iter().any(prose::is_block) { for k in kids { block(k, "", &mut inner) } } else { inner = plain(kids) }
                    for (j, l) in inner.trim_end().lines().filter(|l| !l.is_empty()).enumerate() { let _ = writeln!(out, "{before}{}{l}", if j == 0 { mark.clone() } else { " ".repeat(mark.len()) }); }
                    if i + 1 == n_kids(n) { out.push('\n') }
                },
                El { tag: "table", .. } => { for r in rows(n) { let _ = writeln!(out, "{before}{}", r.iter().map(|c| plain(c).trim().replace('\n', " ")).collect::<Vec<_>>().join(" | ")); } out.push('\n') }
                El { kids, .. } => { for l in plain(kids).lines() { let _ = writeln!(out, "{before}{l}"); } out.push('\n') }
            }
        }
        fn n_kids(n: &Node) -> usize { if let El { kids, .. } = n { kids.len() } else { 0 } }
        let mut out = format!("{}\n", self.o.title);
        if !self.o.author.trim().is_empty() { let _ = writeln!(out, "{}", self.o.author.trim()); }
        for (p, h) in self.parts.iter().zip(self.headings()) {
            let _ = write!(out, "\n\n{}{}", h.to_uppercase(), if h.is_empty() { "" } else { "\n\n" });
            for n in self.flow(p) { block(&n, "", &mut out) }
        }
        out.trim_end().to_string() + "\n"
    }

    // ---- Word

    fn to_docx(&self) -> Result<Vec<u8>> {
        let mut d = Docx { book: self, body: String::new(), links: vec![], lists: 0, lists_xml: String::new(), drawings: 0 };
        for l in self.contact() { d.para("Contact", None, &[Text(l.into())], ""); }
        d.para("Title", None, &[Text(self.o.title.clone())], "");
        if !self.o.author.trim().is_empty() { d.para("Author", None, &[Text(self.o.author.trim().into())], ""); }
        if self.o.submission { d.para("Author", None, &[Text(match self.words() { n if n < 1000 => format!("{n} words"), n => format!("About {} words", (n + 50) / 100 * 100) })], ""); }
        for (i, (p, h)) in self.parts.iter().zip(self.headings()).enumerate() {
            let new_page = i > 0 || self.o.pages.is_empty();
            if h.is_empty() { if new_page { d.body.push_str("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>") } }
            else { d.para("Heading1", None, &[Text(h)], if new_page { "<w:pageBreakBefore/>" } else { "" }) }
            let mut first = true;
            for n in self.flow(p) {
                d.block(&n, 0, first);
                first = !matches!(n, El { tag: "p", .. });
            }
        }
        let (font, size, line, indent, after) = if self.o.submission { ("Times New Roman", 24, 480, 720, 0) } else if self.o.pages.is_empty() { ("Georgia", 22, 320, 360, 0) } else { ("Georgia", 21, 300, 0, 120) };
        let (w, h) = if self.o.a4 { (11906, 16838) } else { (12240, 15840) };
        let style = |id: &str, name: &str, based: &str, p: &str, r: &str| format!("<w:style w:type=\"paragraph\" w:styleId=\"{id}\"><w:name w:val=\"{name}\"/>{}<w:pPr>{p}</w:pPr><w:rPr>{r}</w:rPr></w:style>", if based.is_empty() { String::new() } else { format!("<w:basedOn w:val=\"{based}\"/>") });
        let mut styles = format!("<w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"{font}\" w:hAnsi=\"{font}\" w:cs=\"{font}\" w:eastAsia=\"{font}\"/><w:sz w:val=\"{size}\"/><w:szCs w:val=\"{size}\"/><w:lang w:val=\"en-US\"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:widowControl/><w:spacing w:after=\"{after}\" w:line=\"{line}\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>");
        styles += &style("BodyText", "Body Text", "Normal", &format!("<w:ind w:firstLine=\"{indent}\"/>"), "");
        styles += &style("Contact", "Contact", "Normal", "<w:spacing w:line=\"240\" w:lineRule=\"auto\"/>", "");
        styles += &style("FirstParagraph", "First Paragraph", "Normal", "", "");
        styles += &style("Title", "Title", "Normal", &format!("<w:spacing w:before=\"{}\" w:after=\"240\"/><w:jc w:val=\"center\"/>", if self.o.pages.is_empty() { 4000 } else { 0 }), if self.o.submission { "" } else { "<w:b/><w:sz w:val=\"40\"/>" });
        styles += &style("Author", "Author", "Normal", "<w:jc w:val=\"center\"/>", "");
        for i in 1..=6 {
            let (p, r) = if self.o.submission { (if i == 1 { "<w:keepNext/><w:spacing w:before=\"2400\" w:after=\"240\"/><w:jc w:val=\"center\"/>" } else { "<w:keepNext/>" }.to_string(), if i == 1 { "" } else { "<w:b/>" }.to_string()) } else { (format!("<w:keepNext/><w:spacing w:before=\"{}\" w:after=\"120\"/>", 480 - i * 50), format!("<w:b/><w:sz w:val=\"{}\"/>", 38 - i * 3)) };
            styles += &style(&format!("Heading{i}"), &format!("heading {i}"), "Normal", &format!("{p}<w:outlineLvl w:val=\"{}\"/>", i - 1), &r);
        }
        styles += &style("Quote", "Quote", "Normal", "<w:ind w:left=\"720\" w:right=\"720\"/>", "");
        styles += &style("SceneBreak", "Scene Break", "Normal", "<w:spacing w:before=\"120\" w:after=\"120\"/><w:jc w:val=\"center\"/>", "");
        styles += &style("Code", "Code", "Normal", "<w:spacing w:line=\"240\" w:lineRule=\"auto\"/>", "<w:rFonts w:ascii=\"Courier New\" w:hAnsi=\"Courier New\" w:cs=\"Courier New\"/>");
        styles += &style("Header", "header", "Normal", "<w:spacing w:line=\"240\" w:lineRule=\"auto\"/><w:jc w:val=\"right\"/>", "");
        let ns = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"";
        const HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
        let doc = format!("{HEAD}<w:document {ns}><w:body>{}<w:sectPr><w:headerReference w:type=\"default\" r:id=\"rIdHeader\"/><w:headerReference w:type=\"first\" r:id=\"rIdFirst\"/><w:pgSz w:w=\"{w}\" w:h=\"{h}\"/><w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\" w:header=\"720\" w:footer=\"720\" w:gutter=\"0\"/>{}</w:sectPr></w:body></w:document>", d.body, if self.o.pages.is_empty() { "<w:titlePg/>" } else { "" });
        let last = self.o.author.split_whitespace().last().unwrap_or("");
        let running = [last, &self.o.title].iter().filter(|s| !s.is_empty()).map(|s| xml(s)).collect::<Vec<_>>().join(" / ");
        let header = format!("{HEAD}<w:hdr {ns}><w:p><w:pPr><w:pStyle w:val=\"Header\"/></w:pPr><w:r><w:t xml:space=\"preserve\">{running} / </w:t></w:r><w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> PAGE </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r><w:r><w:t>1</w:t></w:r><w:r><w:fldChar w:fldCharType=\"end\"/></w:r></w:p></w:hdr>");
        let level = |format: &str, text: &dyn Fn(usize) -> String| (0..9).map(|i| format!("<w:lvl w:ilvl=\"{i}\"><w:start w:val=\"1\"/><w:numFmt w:val=\"{format}\"/><w:lvlText w:val=\"{}\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"{}\" w:hanging=\"360\"/></w:pPr></w:lvl>", text(i), 720 + i * 360)).collect::<String>();
        let numbering = format!("{HEAD}<w:numbering {ns}><w:abstractNum w:abstractNumId=\"0\">{}</w:abstractNum><w:abstractNum w:abstractNumId=\"1\">{}</w:abstractNum>{}</w:numbering>", level("bullet", &|_| "•".into()), level("decimal", &|i| format!("%{}.", i + 1)), d.lists_xml);
        const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
        let rel = |id: &str, kind: &str, to: &str, out: bool| format!("<Relationship Id=\"{id}\" Type=\"{R}/{kind}\" Target=\"{}\"{}/>", xml(to), if out { " TargetMode=\"External\"" } else { "" });
        let mut rels = rel("rIdStyles", "styles", "styles.xml", false) + &rel("rIdNumbers", "numbering", "numbering.xml", false) + &rel("rIdHeader", "header", "header.xml", false) + &rel("rIdFirst", "header", "first.xml", false);
        for (i, p) in self.pictures.iter().enumerate() { rels += &rel(&format!("rIdPicture{i}"), "image", &format!("media/{}", p.name), false); }
        for (i, l) in d.links.iter().enumerate() { rels += &rel(&format!("rIdLink{i}"), "hyperlink", l, true); }
        const RELS: &str = "xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"";
        const PART: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml";
        let over = |name: &str, kind: &str| format!("<Override PartName=\"{name}\" ContentType=\"{PART}.{kind}+xml\"/>");
        let mut z = Zipped::new();
        z.add("[Content_Types].xml", format!("{HEAD}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Default Extension=\"png\" ContentType=\"image/png\"/><Default Extension=\"jpg\" ContentType=\"image/jpeg\"/><Default Extension=\"gif\" ContentType=\"image/gif\"/>{}{}{}{}{}<Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/></Types>", over("/word/document.xml", "document.main"), over("/word/styles.xml", "styles"), over("/word/numbering.xml", "numbering"), over("/word/header.xml", "header"), over("/word/first.xml", "header")).as_bytes())?;
        z.add("_rels/.rels", format!("{HEAD}<Relationships {RELS}><Relationship Id=\"rId1\" Type=\"{R}/officeDocument\" Target=\"word/document.xml\"/><Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties\" Target=\"docProps/core.xml\"/></Relationships>").as_bytes())?;
        z.add("docProps/core.xml", format!("{HEAD}<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>{}</dc:title><dc:creator>{}</dc:creator></cp:coreProperties>", xml(&self.o.title), xml(self.o.author.trim())).as_bytes())?;
        z.add("word/document.xml", doc.as_bytes())?;
        z.add("word/styles.xml", format!("{HEAD}<w:styles {ns}>{styles}</w:styles>").as_bytes())?;
        z.add("word/numbering.xml", numbering.as_bytes())?;
        z.add("word/header.xml", header.as_bytes())?;
        z.add("word/first.xml", format!("{HEAD}<w:hdr {ns}><w:p/></w:hdr>").as_bytes())?;
        z.add("word/_rels/document.xml.rels", format!("{HEAD}<Relationships {RELS}>{rels}</Relationships>").as_bytes())?;
        for p in &self.pictures { z.add(&format!("word/media/{}", p.name), &p.bytes)?; }
        z.end()
    }

    // ---- Projects of other writing programs, as folders

    /// The scenes as separate pieces, each with a file name of its own.
    fn pieces(&self) -> Vec<(usize, Vec<(String, &Scene)>)> {
        let mut used = BTreeSet::new();
        self.parts.iter().enumerate().map(|(i, p)| (i, p.scenes.iter().enumerate().map(|(j, s)| {
            let title = if s.title.trim().is_empty() || p.scenes.len() == 1 { p.title.clone() } else if s.title.strip_prefix("Scene ").is_some_and(|n| n.parse::<u32>().is_ok()) { format!("{}, {}", p.title, s.title.to_lowercase()) } else { s.title.clone() };
            let base = file_name(&title).unwrap_or_else(|_| format!("Scene {}", j + 1));
            let mut name = base.clone();
            let mut n = 2;
            while !used.insert(name.to_lowercase()) { name = format!("{base} {n}"); n += 1 }
            (name, s)
        }).collect())).collect()
    }
    /// The Longform plugin of Obsidian: an index and a note for each scene.
    fn to_longform(&self, dir: &Path) -> Result<()> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Index<'a> { format: &'a str, title: &'a str, workflow: &'a str, scene_folder: &'a str, scenes: Vec<serde_yaml::Value> }
        let mut scenes = vec![];
        for (i, list) in self.pieces() {
            let several = list.len() > 1;
            if several || list.is_empty() {
                let mut name = file_name(&self.parts[i].title).unwrap_or_else(|_| format!("Chapter {}", i + 1));
                while list.iter().any(|l| l.0.eq_ignore_ascii_case(&name)) || dir.join(format!("{name}.md")).exists() { name += " (chapter)" }
                write(&dir.join(format!("{name}.md")), format!("{}\n", self.parts[i].synopsis).as_bytes())?;
                scenes.push(name.into());
            }
            let mut inner = vec![];
            for (name, s) in list {
                write(&dir.join(format!("{name}.md")), format!("{}\n", self.md(&s.nodes)).as_bytes())?;
                inner.push(serde_yaml::Value::from(name));
            }
            if several { scenes.push(inner.into()) } else { scenes.extend(inner) }
        }
        for p in &self.pictures { self.beside(dir, p)?; }
        let index = serde_yaml::to_string(&serde_yaml::Mapping::from_iter([(serde_yaml::Value::from("longform"), serde_yaml::to_value(Index { format: "scenes", title: &self.o.title, workflow: "Default Workflow", scene_folder: "/", scenes }).map_err(|e| e.to_string())?)])).map_err(|e| e.to_string())?;
        write(&dir.join("Index.md"), format!("---\n{index}---\n").as_bytes())
    }
    /// A picture under the address that Markdown text gives it.
    fn beside(&self, dir: &Path, p: &Picture) -> Result<()> {
        let relative = percent_decode(&p.source);
        let safe = Path::new(&relative).components().all(|c| matches!(c, std::path::Component::Normal(_)));
        if !safe { return Err(format!("The picture {} is outside the page's own folder, so it cannot be copied beside the text.", p.source)) }
        write(&dir.join(relative), &p.bytes)
    }
    /// novelWriter: a project file and a text file for each chapter and scene.
    fn to_novelwriter(&self, dir: &Path) -> Result<()> {
        use crate::parsers::novelwriter::{format as nw, markup::html_to_nw};
        let line = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
        let item = |parent: &str, root: &str, order: usize, kind: &str, heading: &str, name: &str| nw::NwItem { handle: nw::new_handle(), parent: parent.into(), root: root.into(), order, item_type: kind.into(), class: "NOVEL".into(), layout: "DOCUMENT".into(), heading: heading.into(), name: line(name), status: "s000000".into() };
        let mut top = item("None", "", 0, "ROOT", "H0", "Novel");
        top.root = top.handle.clone();
        let root = top.handle.clone();
        let mut items = vec![top];
        let put = |items: &mut Vec<nw::NwItem>, i: nw::NwItem, body: &str| { let r = write(&dir.join("content").join(format!("{}.nwd", i.handle)), nw::write_document(&i, body).as_bytes()); items.push(i); r };
        let about = |s: &str| s.lines().map(line).filter(|l| !l.is_empty()).map(|l| format!("%Synopsis: {l}\n")).collect::<String>();
        for (n, p) in self.parts.iter().enumerate() {
            let level = if p.is_part { 1 } else { 2 };
            let c = item(&root, &root, n, "FILE", &format!("H{level}"), &p.title);
            let parent = c.handle.clone();
            put(&mut items, c, &format!("{} {}\n\n{}", "#".repeat(level), line(&p.title), about(&p.synopsis)))?;
            for (k, s) in p.scenes.iter().enumerate() {
                let title = if s.title.trim().is_empty() { format!("Scene {}", k + 1) } else { s.title.clone() };
                let mut html = String::new();
                self.html(&s.nodes, &mut html, &|_, _| String::new());
                put(&mut items, item(&parent, &root, k, "FILE", "H3", &title), &format!("### {}\n\n{}\n{}", line(&title), about(&s.synopsis), html_to_nw(&html)))?;
            }
        }
        write(&dir.join("nwProject.nwx"), nw::write_nwx(&nw::Nwx { id: Uuid::new_v4().to_string(), name: self.o.title.clone(), author: self.o.author.trim().into(), items }).as_bytes())
    }
    fn to_scrivener(&self, dir: &Path, name: &str) -> Result<()> {
        let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S +0000").to_string();
        let item = |id: &str, kind: &str, title: &str, inner: &str| format!("<BinderItem UUID=\"{id}\" Type=\"{kind}\" Created=\"{now}\" Modified=\"{now}\"><Title>{}</Title><MetaData><IncludeInCompile>Yes</IncludeInCompile></MetaData>{}</BinderItem>", xml(title), if inner.is_empty() { String::new() } else { format!("<Children>{inner}</Children>") });
        let new = || Uuid::new_v4().to_string().to_uppercase();
        let mut chapters = String::new();
        for (i, list) in self.pieces() {
            let mut inner = String::new();
            for (title, s) in list {
                let id = new();
                let data = dir.join("Files/Data").join(&id);
                write(&data.join("content.rtf"), rtf(&s.nodes).as_bytes())?;
                if !s.synopsis.trim().is_empty() { write(&data.join("synopsis.txt"), s.synopsis.as_bytes())?; }
                inner += &item(&id, "Text", &title, "");
            }
            chapters += &item(&new(), "Folder", &self.parts[i].title, &inner);
        }
        let binder = item(&new(), "DraftFolder", &self.o.title, &chapters) + &item(&new(), "ResearchFolder", "Research", "") + &item(&new(), "TrashFolder", "Trash", "");
        write(&dir.join("Files/version.txt"), b"23")?;
        write(&dir.join(format!("{name}.scrivx")), format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<ScrivenerProject Identifier=\"{}\" Version=\"2.0\"><Binder>{binder}</Binder></ScrivenerProject>\n", new()).as_bytes())
    }
}

fn rows(table: &Node) -> Vec<Vec<&Vec<Node>>> {
    let El { kids, .. } = table else { return vec![] };
    kids.iter().flat_map(|k| match k {
        El { tag: "tr", kids, .. } => vec![kids.iter().filter_map(|c| if let El { kids, .. } = c { Some(kids) } else { None }).collect()],
        El { tag: "thead" | "tbody", .. } => rows(k),
        _ => vec![],
    }).collect()
}

/// Rich text for Scrivener: paragraphs with their marks.
fn rtf(nodes: &[Node]) -> String {
    fn inline(nodes: &[Node], out: &mut String) {
        for n in nodes {
            match n {
                Text(t) => for c in t.chars() {
                    match c {
                        '\\' | '{' | '}' => { out.push('\\'); out.push(c) }
                        '\t' => out.push_str("\\tab "),
                        '\n' => out.push_str("\\line "),
                        c if c.is_ascii() => out.push(c),
                        c => for u in c.encode_utf16(&mut [0; 2]) { let _ = write!(out, "\\u{}?", *u as i16); },
                    }
                },
                El { tag: "br", .. } => out.push_str("\\line "),
                El { tag, kids, .. } => {
                    out.push_str(match *tag { "strong" => "{\\b ", "em" => "{\\i ", "u" => "{\\ul ", "s" => "{\\strike ", _ => "{" });
                    inline(kids, out);
                    out.push('}');
                }
            }
        }
    }
    fn block(n: &Node, before: &str, out: &mut String) {
        match n {
            El { tag: "hr", .. } => out.push_str("\\pard\\qc * * *\\par\n"),
            El { tag: "blockquote", kids, .. } => for k in kids { block(k, "\\li720\\ri720", out) },
            El { tag: tag @ ("ul" | "ol"), start, kids, .. } => for (i, k) in kids.iter().enumerate() {
                let El { kids, .. } = k else { continue };
                let _ = write!(out, "\\pard\\li720\\fi-360 {}\\tab ", if *tag == "ul" { "\\u8226?".into() } else { format!("{}.", start.unwrap_or(1) + i as u32) });
                for (j, k) in kids.iter().enumerate() {
                    match k { El { tag: "p", kids, .. } => { if j > 0 { out.push_str("\\line ") } inline(kids, out) } k if prose::is_block(k) => { out.push_str("\\par\n"); block(k, "\\li1080", out) } k => inline(std::slice::from_ref(k), out) }
                }
                out.push_str("\\par\n");
            },
            El { tag: "table", .. } => for r in rows(n) {
                let _ = write!(out, "\\pard{before} ");
                for (i, c) in r.iter().enumerate() { if i > 0 { out.push_str("\\tab ") } inline(c, out) }
                out.push_str("\\par\n");
            },
            El { tag, align, kids, .. } => {
                let _ = write!(out, "\\pard{before}{} ", match align { Some("center") => "\\qc", Some("right") => "\\qr", Some("justify") => "\\qj", _ => "" });
                if tag.starts_with('h') { out.push_str("{\\b "); inline(kids, out); out.push('}') } else { inline(kids, out) }
                out.push_str("\\par\n");
            }
            n => inline(std::slice::from_ref(n), out),
        }
    }
    let mut out = String::from("{\\rtf1\\ansi\\ansicpg1252\\uc1\\deff0{\\fonttbl{\\f0\\froman Times New Roman;}}\\f0\\fs24\n");
    for n in nodes { block(n, "", &mut out) }
    out + "}"
}

struct Docx<'a> { book: &'a Book<'a>, body: String, links: Vec<String>, lists: usize, lists_xml: String, drawings: usize }

impl Docx<'_> {
    fn para(&mut self, style: &str, align: Option<&str>, kids: &[Node], more: &str) {
        let _ = write!(self.body, "<w:p><w:pPr><w:pStyle w:val=\"{style}\"/>{more}{}</w:pPr>", align.map_or(String::new(), |a| format!("<w:jc w:val=\"{}\"/>", if a == "justify" { "both" } else { a })));
        self.runs(kids, "");
        self.body.push_str("</w:p>");
    }
    fn runs(&mut self, kids: &[Node], marks: &str) {
        for n in kids {
            match n {
                Text(t) => {
                    let _ = write!(self.body, "<w:r><w:rPr>{marks}</w:rPr>");
                    for (i, line) in t.split('\n').enumerate() {
                        if i > 0 { self.body.push_str("<w:br/>") }
                        for (j, piece) in line.split('\t').enumerate() {
                            if j > 0 { self.body.push_str("<w:tab/>") }
                            let _ = write!(self.body, "<w:t xml:space=\"preserve\">{}</w:t>", xml(piece));
                        }
                    }
                    self.body.push_str("</w:r>");
                }
                El { tag: "br", .. } => self.body.push_str("<w:r><w:br/></w:r>"),
                El { tag: "img", href, kids, .. } => self.picture(href.as_ref(), &plain(kids)),
                El { tag: "a", href: Some(h), kids, .. } => {
                    self.links.push(h.clone());
                    let _ = write!(self.body, "<w:hyperlink r:id=\"rIdLink{}\">", self.links.len() - 1);
                    self.runs(kids, &in_order(marks, "<w:u w:val=\"single\"/>"));
                    self.body.push_str("</w:hyperlink>");
                }
                El { tag, kids, .. } => {
                    let mark = match *tag { "strong" => "<w:b/>", "em" => "<w:i/>", "s" => "<w:strike/>", "u" => "<w:u w:val=\"single\"/>", "code" => "<w:rFonts w:ascii=\"Courier New\" w:hAnsi=\"Courier New\" w:cs=\"Courier New\"/>", _ => "" };
                    self.runs(kids, &in_order(marks, mark));
                }
            }
        }
    }
    fn picture(&mut self, source: Option<&String>, words: &str) {
        let Some((i, p)) = self.book.picture(source) else { return };
        self.drawings += 1;
        // At 96 dots an inch, but never wider than the text or higher than most of a page.
        let (w, h) = (f64::from(p.size.0) * 9525.0, f64::from(p.size.1) * 9525.0);
        let scale = (5_700_000.0 / w).min(7_300_000.0 / h).min(1.0);
        let (cx, cy, n, words) = ((w * scale) as u64, (h * scale) as u64, self.drawings, xml(words));
        let _ = write!(self.body, "<w:r><w:drawing><wp:inline><wp:extent cx=\"{cx}\" cy=\"{cy}\"/><wp:docPr id=\"{n}\" name=\"Picture {n}\" descr=\"{words}\"/><a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:pic><pic:nvPicPr><pic:cNvPr id=\"{n}\" name=\"{}\"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed=\"rIdPicture{i}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>", p.name);
    }
    fn block(&mut self, n: &Node, depth: usize, first: bool) {
        match n {
            El { tag: "hr", .. } => { let mark = if self.book.o.submission { "#" } else { "* * *" }; self.para("SceneBreak", None, &[Text(mark.into())], "") }
            El { tag: "blockquote", kids, .. } => for k in kids { if let El { tag: "p", align, kids, .. } = k { self.para("Quote", *align, kids, "") } else { self.block(k, depth, true) } },
            El { tag: tag @ ("ul" | "ol"), start, kids, .. } => {
                self.lists += 1;
                let id = self.lists;
                let _ = write!(self.lists_xml, "<w:num w:numId=\"{id}\"><w:abstractNumId w:val=\"{}\"/>{}</w:num>", u8::from(*tag == "ol"), if *tag == "ol" { format!("<w:lvlOverride w:ilvl=\"{0}\"><w:startOverride w:val=\"{1}\"/></w:lvlOverride>", depth.min(8), start.unwrap_or(1)) } else { String::new() });
                for k in kids {
                    let El { kids, .. } = k else { continue };
                    let number = format!("<w:numPr><w:ilvl w:val=\"{}\"/><w:numId w:val=\"{id}\"/></w:numPr>", depth.min(8));
                    if !kids.iter().any(prose::is_block) { self.para("FirstParagraph", None, kids, &number); continue }
                    let mut marked = false;
                    for k in kids {
                        match k {
                            El { tag: "p", align, kids, .. } => { let more = if marked { format!("<w:ind w:left=\"{}\"/>", 720 + depth * 360) } else { number.clone() }; marked = true; self.para("FirstParagraph", *align, kids, &more) }
                            k => self.block(k, depth + 1, true),
                        }
                    }
                }
            }
            El { tag: "table", kids, .. } => {
                let headed = matches!(kids.first(), Some(El { tag: "thead", .. }));
                let rows = rows(n);
                let wide = rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
                let edge = ["top", "left", "bottom", "right", "insideH", "insideV"].map(|e| format!("<w:{e} w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"999999\"/>")).concat();
                let _ = write!(self.body, "<w:tbl><w:tblPr><w:tblW w:w=\"5000\" w:type=\"pct\"/><w:tblBorders>{edge}</w:tblBorders></w:tblPr><w:tblGrid>{}</w:tblGrid>", format!("<w:gridCol w:w=\"{}\"/>", 9360 / wide).repeat(wide));
                for (i, r) in rows.iter().enumerate() {
                    let _ = write!(self.body, "<w:tr><w:trPr><w:cantSplit/>{}</w:trPr>", if i == 0 && headed { "<w:tblHeader/>" } else { "" });
                    for c in 0..wide {
                        let _ = write!(self.body, "<w:tc><w:tcPr><w:tcW w:w=\"{}\" w:type=\"dxa\"/></w:tcPr><w:p><w:pPr><w:pStyle w:val=\"FirstParagraph\"/><w:spacing w:before=\"40\" w:after=\"40\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr>", 9360 / wide);
                        if let Some(kids) = r.get(c) { self.runs(kids, if i == 0 && headed { "<w:b/>" } else { "" }) }
                        self.body.push_str("</w:p></w:tc>");
                    }
                    self.body.push_str("</w:tr>");
                }
                self.body.push_str("</w:tbl><w:p/>");
            }
            El { tag: "pre", kids, .. } => { let t = plain(kids); self.para("Code", None, &[Text(t.trim_end().into())], "") }
            El { tag: "p", align, kids, .. } => self.para(if first || align.is_some() { "FirstParagraph" } else { "BodyText" }, *align, kids, ""),
            // The chapter's own heading is the first level.
            El { tag, align, kids, .. } if tag.starts_with('h') => { let level = tag[1..].parse::<u8>().unwrap_or(1).clamp(2, 6); self.para(&format!("Heading{level}"), *align, kids, "") }
            n => self.para("BodyText", None, std::slice::from_ref(n), ""),
        }
    }
}
/// Word wants the marks of a run in one order, each once.
fn in_order(marks: &str, more: &str) -> String {
    ["<w:rFonts ", "<w:b/>", "<w:i/>", "<w:strike/>", "<w:u "].iter().filter_map(|m| [marks, more].iter().find_map(|s| s.find(m).map(|a| s[a..=a + s[a..].find('>').unwrap_or(0)].to_string()))).collect()
}

struct Zipped(ZipWriter<Cursor<Vec<u8>>>);
impl Zipped {
    fn new() -> Self { Self(ZipWriter::new(Cursor::new(Vec::new()))) }
    fn put(&mut self, name: &str, bytes: &[u8], how: CompressionMethod) -> Result<()> {
        self.0.start_file(name, SimpleFileOptions::default().compression_method(how)).map_err(|e| e.to_string())?;
        self.0.write_all(bytes).map_err(|e| e.to_string())
    }
    fn stored(&mut self, name: &str, bytes: &[u8]) -> Result<()> { self.put(name, bytes, CompressionMethod::Stored) }
    fn add(&mut self, name: &str, bytes: &[u8]) -> Result<()> { self.put(name, bytes, CompressionMethod::Deflated) }
    fn end(self) -> Result<Vec<u8>> { Ok(self.0.finish().map_err(|e| e.to_string())?.into_inner()) }
}

fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(p) = path.parent() { std::fs::create_dir_all(p).map_err(|e| format!("The folder could not be made: {e}"))?; }
    replace_file_atomically(path, |f| f.write_all(bytes).map_err(|e| e.to_string()))
}

fn read<'a>(root: &Path, id: String, o: &'a Options) -> Result<Book<'a>> {
    let mut book = Book { o, parts: vec![], pictures: vec![], left_out: BTreeSet::new() };
    book.read(root, id)?;
    if book.parts.is_empty() || book.words() == 0 && !o.with_plans() && book.pictures.is_empty() {
        return Err(if book.left_out.is_empty() { "There is no text to export yet.".into() } else { format!("Nothing is left to export. Left out: {}.", book.left_out.iter().cloned().collect::<Vec<_>>().join("; ")) });
    }
    Ok(book)
}
#[derive(Debug, Serialize)]
pub struct Printed { pub html: String, pub left_out: Vec<String> }
/// The same text for the system's own print dialog, which can also save a PDF. Nothing is written.
pub fn for_print(root: &Path, id: String, o: &Options) -> Result<Printed> {
    let book = read(root, id, o)?;
    Ok(Printed { html: book.sections(), left_out: book.left_out.into_iter().collect() })
}

pub fn export(root: &Path, id: String, o: &Options) -> Result<Exported> {
    let name = file_name(&o.name)?;
    let mut book = read(root, id, o)?;
    if !book.pictures.is_empty() && matches!(o.format, Format::Text | Format::Scrivener | Format::Novelwriter) { book.left_out.insert(format!("{} pictures: this format has none here", book.pictures.len())); }
    let end = match o.format { Format::Markdown => "md", Format::Text => "txt", Format::Html => "html", Format::Docx => "docx", Format::Epub => "epub", Format::Longform => "", Format::Scrivener => "scriv", Format::Novelwriter => "" };
    let file = if o.format == Format::Novelwriter { format!("{name} (novelWriter)") } else if end.is_empty() { format!("{name} (Longform)") } else { format!("{name}.{end}") };
    let folder = root.join(FOLDER);
    std::fs::create_dir_all(&folder).map_err(|e| format!("The folder for exports could not be made: {e}"))?;
    if std::fs::symlink_metadata(&folder).is_ok_and(|m| m.file_type().is_symlink()) { return Err(format!("{FOLDER} is a link to another place, so nothing is written there.")) }
    let target = folder.join(&file);
    if target.exists() && !o.replace { return Err(format!("There is already a file named {file}.")) }
    match o.format {
        Format::Longform | Format::Scrivener | Format::Novelwriter => {
            // Made beside its place and moved there whole. An earlier one is set aside, not deleted.
            let work = tempfile::Builder::new().prefix(".export-").tempdir_in(&folder).map_err(|e| e.to_string())?;
            let made = work.path().join("made");
            std::fs::create_dir(&made).map_err(|e| e.to_string())?;
            match o.format { Format::Longform => book.to_longform(&made)?, Format::Novelwriter => book.to_novelwriter(&made)?, _ => book.to_scrivener(&made, &name)? }
            if target.exists() {
                let old = folder.join(format!("{file} (before {})", chrono::Local::now().format("%Y-%m-%d %H.%M.%S")));
                std::fs::rename(&target, &old).map_err(|e| format!("The earlier export could not be set aside: {e}"))?;
            }
            std::fs::rename(&made, &target).map_err(|e| format!("The export could not be put in its place: {e}"))?;
        }
        Format::Markdown => {
            write(&target, book.to_markdown().as_bytes())?;
            for p in &book.pictures { if let Err(e) = book.beside(&folder, p) { book.left_out.insert(e); } }
        }
        Format::Text => write(&target, book.to_text().as_bytes())?,
        Format::Html => write(&target, book.to_html().as_bytes())?,
        Format::Docx => write(&target, &book.to_docx()?)?,
        Format::Epub => write(&target, &book.to_epub()?)?,
    }
    Ok(Exported { path: format!("{FOLDER}/{file}"), bytes: std::fs::metadata(&target).map_or(0, |m| if m.is_file() { m.len() } else { 0 }), words: book.words(), parts: book.parts.len(), left_out: book.left_out.into_iter().collect() })
}

#[derive(Debug, Serialize)]
pub struct Made { pub path: String, pub modified: u64 }
/// What was exported before, newest first.
pub fn list(root: &Path) -> Result<Vec<Made>> {
    let Ok(dir) = std::fs::read_dir(root.join(FOLDER)) else { return Ok(vec![]) };
    let mut all: Vec<Made> = dir.flatten().filter_map(|e| {
        let name = e.file_name().to_string_lossy().into_owned();
        let known = ["md", "txt", "html", "docx", "epub", "scriv"].iter().any(|x| name.ends_with(&format!(".{x}"))) || name.ends_with(" (Longform)") || name.ends_with(" (novelWriter)");
        let modified = e.metadata().ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as u64;
        (known && !name.starts_with('.')).then(|| Made { path: format!("{FOLDER}/{name}"), modified })
    }).collect();
    all.sort_by_key(|m| std::cmp::Reverse(m.modified));
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Projects;
    use serde_json::{json, Value};
    use std::io::Read;

    fn unzip(path: &Path, name: &str) -> String {
        let mut z = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
        let mut s = String::new();
        z.by_name(name).unwrap_or_else(|_| panic!("{name}")).read_to_string(&mut s).unwrap();
        s
    }
    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x10\0\0\0\x08\x08\x02\0\0\0";

    #[test]
    fn a_manuscript_goes_out_in_every_format_with_the_same_words() {
        let (data, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let p = Projects::new(data.path());
        let made = p.call("create_project", &json!({ "path": home.path().join("Tide"), "title": "Tide", "kind": "novel" })).unwrap();
        let id = made["id"].as_str().unwrap();
        for (title, html) in [("The Bell", "<p>It <strong>rang</strong> <em>twice</em> &amp; stopped.</p><hr><p style=\"text-align: center\"><u>Later</u></p>"), ("Salt & Ash", "<p>Über “quoted” 漢 {brace}.</p><ol start=\"3\"><li><p>three</p></li></ol>")] {
            let m = p.call_in(id, "create_chapter", &json!({ "title": title, "synopsis": "" })).unwrap();
            let c = m["chapters"].as_array().unwrap().iter().find(|c| c["title"] == title).unwrap()["id"].clone();
            p.call_in(id, "save_chapter", &json!({ "chapter": c, "html": html, "before": "" })).unwrap();
        }
        let root = home.path().join("Tide");
        let go = |format: &str, more: serde_json::Value| {
            let mut o = json!({ "format": format, "name": "Tide: a draft?", "title": "Tide", "author": "A. Writer", "headings": "both" });
            o.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            p.call_in(id, "export", &json!({ "options": o }))
        };
        let path = |v: &serde_json::Value| root.join(v["path"].as_str().unwrap());
        let md = go("markdown", json!({})).unwrap();
        assert_eq!(md["path"], "Exports & Print/Tide a draft.md");
        assert_eq!(md["left_out"], json!([]));
        assert_eq!(md["words"], 11);
        let text = std::fs::read_to_string(path(&md)).unwrap();
        assert!(text.contains("## Chapter 1: The Bell\n\nIt **rang** *twice* & stopped.\n\n---\n\n<p style=\"text-align: center\"><u>Later</u></p>") && text.contains("3. three"), "{text}");
        assert!(go("markdown", json!({})).unwrap_err().contains("already a file"));
        assert!(go("markdown", json!({ "replace": true })).is_ok());
        let txt = std::fs::read_to_string(path(&go("text", json!({})).unwrap())).unwrap();
        assert!(txt.contains("CHAPTER 2: SALT & ASH\n\nÜber “quoted” 漢 {brace}.\n\n3. three") && txt.contains("* * *"), "{txt}");
        let html = std::fs::read_to_string(path(&go("html", json!({})).unwrap())).unwrap();
        assert!(html.contains("<p>It <strong>rang</strong> <em>twice</em> &amp; stopped.</p>") && html.contains("<ol start=\"3\">"), "{html}");
        let docx = path(&go("docx", json!({ "submission": true })).unwrap());
        let doc = unzip(&docx, "word/document.xml");
        assert!(doc.contains("<w:rPr><w:b/></w:rPr><w:t xml:space=\"preserve\">rang</w:t>") && doc.contains("<w:jc w:val=\"center\"/>") && doc.contains("Über “quoted” 漢") && doc.contains(">#</w:t>"), "{doc}");
        assert!(unzip(&docx, "word/header.xml").contains("Writer / Tide / "));
        assert!(unzip(&docx, "word/numbering.xml").contains("<w:startOverride w:val=\"3\"/>"));
        let epub = path(&go("epub", json!({})).unwrap());
        assert_eq!(unzip(&epub, "mimetype"), "application/epub+zip");
        assert!(unzip(&epub, "OEBPS/nav.xhtml").contains("Chapter 2: Salt &amp; Ash") && unzip(&epub, "OEBPS/part-1.xhtml").contains("<hr/>"));
        let lf = path(&go("longform", json!({})).unwrap());
        let index = std::fs::read_to_string(lf.join("Index.md")).unwrap();
        assert!(index.contains("- The Bell\n  - - The Bell, scene 1\n    - The Bell, scene 2\n  - Salt & Ash"), "{index}");
        assert!(std::fs::read_to_string(lf.join("The Bell, scene 1.md")).unwrap().starts_with("It **rang**"));
        let sc = path(&go("scrivener", json!({})).unwrap());
        assert!(std::fs::read_to_string(sc.join("Tide a draft.scrivx")).unwrap().contains("Salt &amp; Ash"));
        let rtf: String = std::fs::read_dir(sc.join("Files/Data")).unwrap().map(|e| std::fs::read_to_string(e.unwrap().path().join("content.rtf")).unwrap()).collect();
        assert!(rtf.contains("{\\b rang}") && rtf.contains("\\u28450?") && rtf.contains("\\{brace\\}"), "{rtf}");
        go("scrivener", json!({ "replace": true })).unwrap();
        assert!(std::fs::read_dir(root.join(FOLDER)).unwrap().flatten().any(|e| e.file_name().to_string_lossy().contains("(before ")), "the earlier folder is kept");
        assert!(!p.call_in(id, "list_exports", &json!({})).unwrap().as_array().unwrap().is_empty());
        for bad in ["", "..", "CON", "///"] { assert!(go("text", json!({ "name": bad })).is_err(), "{bad}"); }
    }

    #[test]
    fn a_novelwriter_project_comes_back_as_it_was_and_a_treatment_has_only_what_happens() {
        let home = tempfile::tempdir().unwrap();
        let p = Projects::new(&home.path().join("data"));
        let make = |n: &str| p.call("create_project", &json!({ "path": home.path().join(n), "title": n, "kind": "novel" })).unwrap()["id"].as_str().unwrap().to_string();
        let id = make("Tide");
        let go = |id: &str, op: &str, a: Value| p.call_in(id, op, &a).unwrap_or_else(|e| panic!("{op}: {e}"));
        go(&id, "create_chapter", json!({ "title": "The Bell", "synopsis": "" }));
        let m = go(&id, "create_scene", json!({ "chapter": "The Bell", "title": "Gate", "synopsis": "Mira waits." }));
        let scene = m["scenes_by_chapter"].as_object().unwrap().values().next().unwrap()[0]["id"].clone();
        go(&id, "save_scene", json!({ "scene": scene, "html": "<p>It <strong>rang</strong> &amp; rang.</p><p>Twice.</p>", "before": null }));
        let options = |f: &str, treatment: bool| json!({ "options": { "format": f, "name": "Out", "title": "Tide", "treatment": treatment, "submission": true, "contact": "Ann Lee\n1 Quay" } });
        let made = go(&id, "export", options("novelwriter", false));
        assert_eq!((made["path"].as_str(), made["left_out"].as_array().unwrap().len()), (Some("Exports & Print/Out (novelWriter)"), 0));

        let other = make("Again");
        let from = home.path().join("Tide/Exports & Print/Out (novelWriter)");
        go(&other, "import_manuscript", json!({ "path": from }));
        let m = go(&other, "get_manuscript", json!({}));
        assert_eq!(m["chapters"][0]["title"], "The Bell");
        let s = &m["scenes_by_chapter"][m["chapters"][0]["id"].as_str().unwrap()][0];
        assert_eq!((s["title"].as_str(), s["synopsis"].as_str(), s["prose"].as_str()), (Some("Gate"), Some("Mira waits."), Some("<p>It <strong>rang</strong> &amp; rang.</p><p>Twice.</p>")));

        go(&id, "export", options("html", true));
        let page = std::fs::read_to_string(home.path().join("Tide/Exports & Print/Out.html")).unwrap();
        assert!(page.contains("Mira waits.") && page.contains("Gate") && !page.contains("rang") && page.contains("Ann Lee<br/>1 Quay"), "{page}");
    }

    #[test]
    fn a_handout_leaves_out_what_only_the_gamemaster_may_know_and_says_so() {
        let (data, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let p = Projects::new(data.path());
        let root = home.path().join("Ash");
        let made = p.call("create_campaign", &json!({ "input": { "project_root": root, "name": "Ash", "setup_mode": "blank", "rules": { "pack_id": "cindrix-foundation" } } })).unwrap();
        let id = made["manifest"]["project_id"].as_str().unwrap();
        let page = |title: &str, body: &str| {
            let d = p.call_in(id, "create_document", &json!({ "template": "empty", "folder": "Worldbuilding", "title": title })).unwrap();
            p.call_in(id, "save_body", &json!({ "path": d["relative_path"], "body": body, "hash": d["source_hash"] })).unwrap()["relative_path"].as_str().unwrap().to_string()
        };
        std::fs::create_dir_all(root.join("Assets")).unwrap();
        std::fs::write(root.join("Assets/gate.png"), PNG).unwrap();
        std::fs::write(home.path().join("outside.png"), PNG).unwrap();
        let gate = page("Salt Gate", "A gate, see [[Old Port|the port]] and [rules](../Rules.md).\n\n![The gate](../Assets/gate.png)\n\n| Hour | Guard |\n|---|---|\n| dawn | **Ora** |\n\n## GM-Only Notes\n\nOra is a spy.\n\n### Deeper\n\nReally.\n\n## Guards\n\nTwo.\n\n![no](../../outside.png)");
        let secret = page("Traitor", "All of it.");
        let d = p.call_in(id, "get_document", &json!({ "path": secret })).unwrap();
        p.call_in(id, "save_field", &json!({ "path": secret, "key": "visibility", "value": "gm-only", "hash": d["source_hash"] })).unwrap();
        for f in ["markdown", "text", "html", "docx", "epub"] {
            let r = p.call_in(id, "export", &json!({ "options": { "format": f, "name": "Handout", "title": "Handout", "pages": [gate, secret], "forPlayers": true } })).unwrap();
            let left = r["left_out"].to_string();
            assert!(left.contains("GM-Only Notes") && left.contains("the whole page") && left.contains("outside.png"), "{f}: {left}");
            let file = root.join(r["path"].as_str().unwrap());
            let text = match f { "docx" => unzip(&file, "word/document.xml"), "epub" => unzip(&file, "OEBPS/part-1.xhtml"), _ => std::fs::read_to_string(&file).unwrap() };
            assert!(!text.contains("spy") && !text.contains("Really") && !text.contains("All of it") && !text.contains("[["), "{f}: {text}");
            assert!(text.contains("Two.") && text.contains("the port") && text.contains("Ora") && !text.contains("Rules.md"), "{f}: {text}");
            if f == "docx" { assert!(text.contains("rIdPicture0") && text.contains("<w:tblHeader/>")); }
            if f == "html" { assert!(text.contains("data:image/png;base64,")); }
        }
        let full = p.call_in(id, "export", &json!({ "options": { "format": "text", "name": "All", "title": "All", "pages": [gate] } })).unwrap();
        assert!(std::fs::read_to_string(root.join(full["path"].as_str().unwrap())).unwrap().contains("spy"));
    }
}
