//! A small, forgiving HTML reader. It keeps the byte position of every element in the
//! source so the live view, DOM panel and Properties inspector can point back at the code.

#[derive(Clone, Debug)]
pub struct Node {
    pub tag: String, // "" for text, "#comment" for comments, "#root" for the root
    pub attrs: Vec<(String, String)>,
    pub text: String,
    pub children: Vec<usize>,
    pub parent: Option<usize>,
    /// Byte range of the whole element in the source (opening tag .. end of closing tag).
    pub start: usize,
    pub end: usize,
    /// Byte position just after the opening tag's `>`.
    pub open_end: usize,
    /// Byte position where the closing tag starts (== end when there is none).
    pub close_start: usize,
}

impl Node {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
    pub fn is_text(&self) -> bool {
        self.tag.is_empty()
    }
    pub fn is_element(&self) -> bool {
        !self.tag.is_empty() && !self.tag.starts_with('#')
    }
    pub fn classes(&self) -> Vec<&str> {
        self.attr("class")
            .map(|c| c.split_whitespace().collect())
            .unwrap_or_default()
    }
    /// Short label like `div#main.box`.
    pub fn label(&self) -> String {
        let mut s = self.tag.clone();
        if let Some(id) = self.attr("id") {
            if !id.is_empty() {
                s.push('#');
                s.push_str(id);
            }
        }
        for c in self.classes() {
            s.push('.');
            s.push_str(c);
        }
        s
    }
}

#[derive(Clone, Debug, Default)]
pub struct Dom {
    pub nodes: Vec<Node>,
    pub errors: Vec<(usize, String)>, // (byte offset, message)
}

pub const VOID: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr", "keygen", "command",
];

pub fn is_void(tag: &str) -> bool {
    VOID.contains(&tag)
}

pub const BLOCK: &[&str] = &[
    "html", "body", "div", "p", "h1", "h2", "h3", "h4", "h5", "h6", "ul", "ol", "li", "dl", "dt",
    "dd", "table", "thead", "tbody", "tfoot", "tr", "td", "th", "caption", "header", "footer",
    "nav", "main", "section", "article", "aside", "figure", "figcaption", "form", "fieldset",
    "legend", "blockquote", "pre", "hr", "address", "hgroup", "details", "summary", "dialog",
    "video", "audio", "canvas", "iframe", "noscript", "center",
];

pub fn is_block(tag: &str) -> bool {
    BLOCK.contains(&tag)
}

/// Tags that close an open `<p>` when they start.
fn closes_p(tag: &str) -> bool {
    matches!(
        tag,
        "div" | "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "table" | "header"
            | "footer" | "nav" | "main" | "section" | "article" | "aside" | "form" | "pre"
            | "blockquote" | "hr" | "figure" | "dl" | "fieldset" | "address"
    )
}

impl Dom {
    pub fn parse(src: &str) -> Dom {
        let mut dom = Dom::default();
        dom.nodes.push(Node {
            tag: "#root".into(),
            attrs: vec![],
            text: String::new(),
            children: vec![],
            parent: None,
            start: 0,
            end: src.len(),
            open_end: 0,
            close_start: src.len(),
        });
        let bytes = src.as_bytes();
        let mut stack: Vec<usize> = vec![0];
        let mut i = 0usize;
        let mut text_start = 0usize;

        macro_rules! flush_text {
            ($upto:expr) => {
                if $upto > text_start {
                    let t = &src[text_start..$upto];
                    let parent = *stack.last().unwrap();
                    dom.push(parent, Node {
                        tag: String::new(),
                        attrs: vec![],
                        text: decode_entities(t),
                        children: vec![],
                        parent: Some(parent),
                        start: text_start,
                        end: $upto,
                        open_end: text_start,
                        close_start: $upto,
                    });
                }
            };
        }

        while i < bytes.len() {
            if bytes[i] != b'<' {
                i += 1;
                continue;
            }
            // Comment
            if src[i..].starts_with("<!--") {
                flush_text!(i);
                let end = src[i + 4..].find("-->").map(|e| i + 4 + e + 3).unwrap_or(src.len());
                let parent = *stack.last().unwrap();
                dom.push(parent, Node {
                    tag: "#comment".into(),
                    attrs: vec![],
                    text: src[i + 4..end.saturating_sub(3).max(i + 4)].to_string(),
                    children: vec![],
                    parent: Some(parent),
                    start: i,
                    end,
                    open_end: end,
                    close_start: end,
                });
                i = end;
                text_start = i;
                continue;
            }
            // Doctype / processing instruction / server code
            if src[i..].starts_with("<!") || src[i..].starts_with("<?") || src[i..].starts_with("<%") {
                flush_text!(i);
                let closer = if src[i..].starts_with("<?") { "?>" } else if src[i..].starts_with("<%") { "%>" } else { ">" };
                let end = src[i + 2..].find(closer).map(|e| i + 2 + e + closer.len()).unwrap_or(src.len());
                i = end;
                text_start = i;
                continue;
            }
            // Closing tag
            if src[i..].starts_with("</") {
                let name_end = scan_name(bytes, i + 2);
                if name_end == i + 2 {
                    i += 1;
                    continue;
                }
                flush_text!(i);
                let name = src[i + 2..name_end].to_ascii_lowercase();
                let gt = src[name_end..].find('>').map(|e| name_end + e + 1).unwrap_or(src.len());
                // find matching open element
                if let Some(pos) = stack.iter().rposition(|&n| dom.nodes[n].tag == name) {
                    if pos > 0 {
                        while stack.len() > pos + 1 {
                            let n = stack.pop().unwrap();
                            let tag = dom.nodes[n].tag.clone();
                            if !matches!(tag.as_str(), "p" | "li" | "td" | "th" | "tr" | "option" | "dt" | "dd" | "thead" | "tbody") {
                                dom.errors.push((dom.nodes[n].start, format!("<{tag}> is not closed")));
                            }
                            dom.nodes[n].end = i;
                            dom.nodes[n].close_start = i;
                        }
                        let n = stack.pop().unwrap();
                        dom.nodes[n].close_start = i;
                        dom.nodes[n].end = gt;
                    }
                } else {
                    dom.errors.push((i, format!("Closing </{name}> has no matching opening tag")));
                }
                i = gt;
                text_start = i;
                continue;
            }
            // Opening tag
            let name_end = scan_name(bytes, i + 1);
            if name_end == i + 1 || !(bytes[i + 1] as char).is_ascii_alphabetic() {
                i += 1;
                continue;
            }
            flush_text!(i);
            let name = src[i + 1..name_end].to_ascii_lowercase();
            let (attrs, gt, self_closing) = parse_attrs(src, name_end);

            // implicit closes
            loop {
                let top = *stack.last().unwrap();
                let ttag = dom.nodes[top].tag.as_str();
                let close = (ttag == "p" && closes_p(&name))
                    || (ttag == "li" && name == "li")
                    || ((ttag == "td" || ttag == "th") && matches!(name.as_str(), "td" | "th" | "tr"))
                    || (ttag == "tr" && name == "tr")
                    || (ttag == "option" && name == "option")
                    || ((ttag == "dt" || ttag == "dd") && matches!(name.as_str(), "dt" | "dd"));
                if close && stack.len() > 1 {
                    let n = stack.pop().unwrap();
                    dom.nodes[n].end = i;
                    dom.nodes[n].close_start = i;
                } else {
                    break;
                }
            }

            let parent = *stack.last().unwrap();
            let idx = dom.push(parent, Node {
                tag: name.clone(),
                attrs,
                text: String::new(),
                children: vec![],
                parent: Some(parent),
                start: i,
                end: gt,
                open_end: gt,
                close_start: gt,
            });
            i = gt;
            text_start = i;
            if self_closing || is_void(&name) {
                continue;
            }
            if matches!(name.as_str(), "script" | "style" | "textarea" | "title") {
                let close_pat = format!("</{name}");
                let lower = src[i..].to_ascii_lowercase();
                let rel = lower.find(&close_pat);
                let cs = rel.map(|r| i + r).unwrap_or(src.len());
                let raw = &src[i..cs];
                dom.nodes[idx].text = if name == "title" || name == "textarea" { decode_entities(raw) } else { raw.to_string() };
                let gt2 = src[cs..].find('>').map(|e| cs + e + 1).unwrap_or(src.len());
                dom.nodes[idx].close_start = cs;
                dom.nodes[idx].end = gt2;
                if rel.is_none() {
                    dom.errors.push((dom.nodes[idx].start, format!("<{name}> is not closed")));
                }
                i = gt2;
                text_start = i;
                continue;
            }
            stack.push(idx);
        }
        flush_text!(bytes.len());
        while stack.len() > 1 {
            let n = stack.pop().unwrap();
            let tag = dom.nodes[n].tag.clone();
            if !matches!(tag.as_str(), "p" | "li" | "td" | "th" | "tr" | "option" | "html" | "body" | "head" | "dt" | "dd" | "tbody" | "thead") {
                dom.errors.push((dom.nodes[n].start, format!("<{tag}> is not closed")));
            }
            dom.nodes[n].end = src.len();
            dom.nodes[n].close_start = src.len();
        }
        dom
    }

    fn push(&mut self, parent: usize, node: Node) -> usize {
        let idx = self.nodes.len();
        self.nodes.push(node);
        self.nodes[parent].children.push(idx);
        idx
    }

    pub fn find_tag(&self, tag: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.tag == tag)
    }

    pub fn all_tags(&self, tag: &str) -> Vec<usize> {
        (0..self.nodes.len()).filter(|&i| self.nodes[i].tag == tag).collect()
    }

    /// Innermost element whose range contains the byte position.
    pub fn element_at(&self, pos: usize) -> Option<usize> {
        let mut best: Option<usize> = None;
        for (i, n) in self.nodes.iter().enumerate() {
            if n.is_element() && n.start <= pos && pos < n.end.max(n.start + 1) {
                match best {
                    Some(b) if self.nodes[b].end - self.nodes[b].start <= n.end - n.start => {}
                    _ => best = Some(i),
                }
            }
        }
        best
    }

    /// Path of ancestors from the root's first element down to `idx`.
    pub fn path(&self, idx: usize) -> Vec<usize> {
        let mut v = vec![];
        let mut cur = Some(idx);
        while let Some(c) = cur {
            if self.nodes[c].is_element() {
                v.push(c);
            }
            cur = self.nodes[c].parent;
        }
        v.reverse();
        v
    }

    pub fn title(&self) -> String {
        self.find_tag("title").map(|t| self.nodes[t].text.trim().to_string()).unwrap_or_default()
    }

    /// Plain text inside a node.
    pub fn text_of(&self, idx: usize) -> String {
        let n = &self.nodes[idx];
        if n.is_text() {
            return n.text.clone();
        }
        let mut s = String::new();
        for &c in &n.children {
            s.push_str(&self.text_of(c));
        }
        s
    }
}

fn scan_name(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'-' || b[i] == b':' || b[i] == b'_') {
        i += 1;
    }
    i
}

/// Parse attributes starting at `i` (just after the tag name). Returns (attrs, byte after '>', self-closing).
pub fn parse_attrs(src: &str, mut i: usize) -> (Vec<(String, String)>, usize, bool) {
    let b = src.as_bytes();
    let mut attrs = vec![];
    let mut self_closing = false;
    while i < b.len() {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        if b[i] == b'>' {
            return (attrs, i + 1, self_closing);
        }
        if b[i] == b'/' {
            self_closing = true;
            i += 1;
            continue;
        }
        if b[i] == b'<' {
            // broken tag: stop here
            return (attrs, i, self_closing);
        }
        let ns = i;
        while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'=' && b[i] != b'>' && !(b[i] == b'/' && i + 1 < b.len() && b[i + 1] == b'>') {
            i += 1;
        }
        let name = src[ns..i].to_ascii_lowercase();
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < b.len() && b[i] == b'=' {
            i += 1;
            while i < b.len() && b[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < b.len() && (b[i] == b'"' || b[i] == b'\'') {
                let q = b[i];
                let vs = i + 1;
                i += 1;
                while i < b.len() && b[i] != q {
                    i += 1;
                }
                value = decode_entities(&src[vs..i.min(src.len())]);
                i = (i + 1).min(b.len());
            } else {
                let vs = i;
                while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'>' {
                    i += 1;
                }
                value = src[vs..i].to_string();
            }
        }
        if !name.is_empty() {
            attrs.push((name, value));
        }
        self_closing = false;
    }
    (attrs, b.len(), self_closing)
}

pub fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(p) = rest.find('&') {
        out.push_str(&rest[..p]);
        rest = &rest[p..];
        if let Some(semi) = rest[..rest.len().min(12)].find(';') {
            let ent = &rest[1..semi];
            let rep = match ent {
                "amp" => Some("&".to_string()),
                "lt" => Some("<".into()),
                "gt" => Some(">".into()),
                "quot" => Some("\"".into()),
                "apos" => Some("'".into()),
                "nbsp" => Some("\u{a0}".into()),
                "copy" => Some("©".into()),
                "reg" => Some("®".into()),
                "trade" => Some("™".into()),
                "mdash" => Some("—".into()),
                "ndash" => Some("–".into()),
                "ldquo" => Some("“".into()),
                "rdquo" => Some("”".into()),
                "lsquo" => Some("‘".into()),
                "rsquo" => Some("’".into()),
                "pound" => Some("£".into()),
                "euro" => Some("€".into()),
                "yen" => Some("¥".into()),
                "hellip" => Some("…".into()),
                _ if ent.starts_with("#x") || ent.starts_with("#X") => u32::from_str_radix(&ent[2..], 16).ok().and_then(char::from_u32).map(|c| c.to_string()),
                _ if ent.starts_with('#') => ent[1..].parse::<u32>().ok().and_then(char::from_u32).map(|c| c.to_string()),
                _ => None,
            };
            if let Some(r) = rep {
                out.push_str(&r);
                rest = &rest[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = &rest[1..];
    }
    out.push_str(rest);
    out
}

pub fn escape_attr(s: &str) -> String {
    s.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;")
}

/// Build an opening tag from a name and attributes.
pub fn build_open_tag(tag: &str, attrs: &[(String, String)], self_closing: bool) -> String {
    let mut s = format!("<{tag}");
    for (k, v) in attrs {
        if v.is_empty() && matches!(k.as_str(), "disabled" | "checked" | "selected" | "required" | "readonly" | "multiple" | "autoplay" | "controls" | "loop" | "muted" | "hidden" | "async" | "defer") {
            s.push_str(&format!(" {k}"));
        } else {
            s.push_str(&format!(" {k}=\"{}\"", escape_attr(v)));
        }
    }
    if self_closing {
        s.push_str(" /");
    }
    s.push('>');
    s
}

/// Re-indent an HTML document: one element per line for block tags, 4 spaces per level.
pub fn format_source(src: &str, indent: usize) -> String {
    let mut out = String::new();
    let mut depth: i32 = 0;
    let pad = |d: i32| " ".repeat(indent * d.max(0) as usize);
    let mut i = 0;
    let b = src.as_bytes();
    let mut line = String::new();
    let flush = |out: &mut String, line: &mut String, d: i32| {
        let t = line.trim();
        if !t.is_empty() {
            out.push_str(&pad(d));
            out.push_str(t);
            out.push('\n');
        }
        line.clear();
    };
    while i < b.len() {
        if b[i] == b'<' {
            let raw_end;
            if src[i..].starts_with("<!--") {
                raw_end = src[i..].find("-->").map(|e| i + e + 3).unwrap_or(src.len());
                flush(&mut out, &mut line, depth);
                out.push_str(&pad(depth));
                out.push_str(src[i..raw_end].trim());
                out.push('\n');
                i = raw_end;
                continue;
            }
            let gt = src[i..].find('>').map(|e| i + e + 1).unwrap_or(src.len());
            let tag_txt = &src[i..gt];
            let closing = tag_txt.starts_with("</");
            let name: String = tag_txt
                .trim_start_matches("</")
                .trim_start_matches('<')
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect::<String>()
                .to_ascii_lowercase();
            let block = is_block(&name) || matches!(name.as_str(), "head" | "meta" | "link" | "title" | "script" | "style" | "!doctype" | "br" | "option" | "select" | "label" | "input" | "button" | "textarea" | "source");
            if matches!(name.as_str(), "script" | "style" | "pre" | "textarea") && !closing {
                // keep raw content as is
                let close = format!("</{name}");
                let ce = src[gt..].to_ascii_lowercase().find(&close).map(|e| gt + e).unwrap_or(src.len());
                let cgt = src[ce..].find('>').map(|e| ce + e + 1).unwrap_or(src.len());
                flush(&mut out, &mut line, depth);
                out.push_str(&pad(depth));
                out.push_str(tag_txt);
                let inner = &src[gt..ce];
                if inner.trim().is_empty() {
                    out.push_str(&src[ce..cgt]);
                    out.push('\n');
                } else if name == "pre" || name == "textarea" {
                    out.push_str(inner);
                    out.push_str(&src[ce..cgt]);
                    out.push('\n');
                } else {
                    out.push('\n');
                    let lines: Vec<&str> = inner.lines().filter(|l| !l.trim().is_empty()).collect();
                    let min_ws = lines.iter().map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
                    for l in lines {
                        out.push_str(&pad(depth + 1));
                        out.push_str(l[min_ws.min(l.len())..].trim_end());
                        out.push('\n');
                    }
                    out.push_str(&pad(depth));
                    out.push_str(&src[ce..cgt]);
                    out.push('\n');
                }
                i = cgt;
                continue;
            }
            if block || tag_txt.starts_with("<!") {
                flush(&mut out, &mut line, depth);
                if closing {
                    depth -= 1;
                    out.push_str(&pad(depth));
                    out.push_str(tag_txt);
                    out.push('\n');
                } else {
                    out.push_str(&pad(depth));
                    out.push_str(tag_txt);
                    // keep short inline content on the same line: <p>text</p>
                    let self_c = tag_txt.ends_with("/>") || is_void(&name) || tag_txt.starts_with("<!");
                    if !self_c {
                        let close = format!("</{name}>");
                        let rest = &src[gt..];
                        if let Some(ce) = rest.to_ascii_lowercase().find(&close) {
                            let inner = &rest[..ce];
                            let has_block = {
                                let l = inner.to_ascii_lowercase();
                                BLOCK.iter().any(|t| l.contains(&format!("<{t}")) && !matches!(*t, "a"))
                                    || l.contains("<li") || l.contains("<option") || l.contains("<input") || l.contains("<label") || l.contains("<!--")
                            };
                            if !has_block && inner.len() < 200 && !inner.contains('\n') || (!has_block && inner.trim().len() < 120) {
                                let collapsed: String = inner.split_whitespace().collect::<Vec<_>>().join(" ");
                                out.push_str(&collapsed);
                                out.push_str(&close);
                                out.push('\n');
                                i = gt + ce + close.len();
                                continue;
                            }
                        }
                        out.push('\n');
                        depth += 1;
                    } else {
                        out.push('\n');
                    }
                }
                i = gt;
                continue;
            }
            line.push_str(tag_txt);
            i = gt;
        } else {
            let next = src[i..].find('<').map(|e| i + e).unwrap_or(src.len());
            let t = &src[i..next];
            let collapsed = t.split_whitespace().collect::<Vec<_>>().join(" ");
            if !collapsed.is_empty() {
                if t.starts_with(char::is_whitespace) && !line.is_empty() {
                    line.push(' ');
                }
                line.push_str(&collapsed);
                if t.ends_with(char::is_whitespace) {
                    line.push(' ');
                }
            }
            i = next;
        }
    }
    flush(&mut out, &mut line, depth);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_basic() {
        let d = Dom::parse("<html><body><p class=a>Hi <b>there</b><p>x</body></html>");
        assert!(d.find_tag("b").is_some());
        assert_eq!(d.all_tags("p").len(), 2);
    }
}
