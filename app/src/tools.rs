//! Site and document tools: validation, link checking, HTML clean-up, find in files and
//! template instance updates.

use crate::html::Dom;
use regex::Regex;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct ResultRow {
    pub file: Option<PathBuf>,
    pub line: usize,
    pub kind: String, // "error", "warning", "info", "match"
    pub message: String,
    pub byte: Option<(usize, usize)>,
}

pub fn line_of(text: &str, byte: usize) -> usize {
    text[..byte.min(text.len())].matches('\n').count() + 1
}

/// HTML checks: unclosed and stray tags, missing alt, duplicate ids, title, lang, empty links.
pub fn validate(text: &str, file: Option<&Path>) -> Vec<ResultRow> {
    let dom = Dom::parse(text);
    let mut out = vec![];
    let row = |kind: &str, byte: usize, msg: String| ResultRow {
        file: file.map(|f| f.to_path_buf()),
        line: line_of(text, byte),
        kind: kind.into(),
        message: msg,
        byte: Some((byte, byte)),
    };
    for (b, m) in &dom.errors {
        out.push(row("error", *b, m.clone()));
    }
    let lower = text.to_ascii_lowercase();
    if !lower.trim_start().starts_with("<!doctype") && lower.contains("<html") {
        out.push(row("warning", 0, "Document has no <!doctype html> declaration".into()));
    }
    if lower.contains("<html") {
        if dom.title().is_empty() {
            out.push(row("warning", 0, "Document has no title (or it is empty)".into()));
        }
        if let Some(h) = dom.find_tag("html") {
            if dom.nodes[h].attr("lang").is_none() {
                out.push(row("info", dom.nodes[h].start, "<html> has no lang attribute".into()));
            }
        }
    }
    let mut ids: std::collections::HashMap<String, usize> = Default::default();
    for n in &dom.nodes {
        if !n.is_element() {
            continue;
        }
        if n.tag == "img" && n.attr("alt").is_none() {
            out.push(row("warning", n.start, "<img> has no alt text".into()));
        }
        if n.tag == "a" && n.attr("href").is_none() && n.attr("name").is_none() && n.attr("id").is_none() {
            out.push(row("info", n.start, "<a> has no href".into()));
        }
        if let Some(id) = n.attr("id") {
            if let Some(prev) = ids.insert(id.to_string(), n.start) {
                let _ = prev;
                out.push(row("error", n.start, format!("Duplicate id \"{id}\"")));
            }
        }
        for (k, _) in &n.attrs {
            if n.attrs.iter().filter(|(k2, _)| k2 == k).count() > 1 {
                out.push(row("error", n.start, format!("Attribute \"{k}\" repeated on <{}>", n.tag)));
                break;
            }
        }
        if matches!(n.tag.as_str(), "font" | "center" | "marquee" | "blink" | "big" | "tt" | "frame" | "frameset") {
            out.push(row("warning", n.start, format!("<{}> is obsolete in HTML5; use CSS instead", n.tag)));
        }
    }
    out.sort_by_key(|r| r.line);
    out
}

pub fn site_files(root: &Path, exts: &[&str]) -> Vec<PathBuf> {
    let mut v = vec![];
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name == "node_modules" || name == "target" {
                continue;
            }
            if p.is_dir() {
                stack.push(p);
            } else if exts.is_empty() || p.extension().and_then(|x| x.to_str()).map(|x| exts.contains(&x.to_ascii_lowercase().as_str())).unwrap_or(false) {
                v.push(p);
            }
        }
        if v.len() > 20000 {
            break;
        }
    }
    v.sort();
    v
}

pub const PAGE_EXTS: &[&str] = &["html", "htm", "php", "shtml", "dwt", "asp", "cfm", "jsp"];

/// Check every local link and image in the site's pages.
pub fn check_links(root: &Path) -> Vec<ResultRow> {
    let mut out = vec![];
    let mut linked: std::collections::HashSet<PathBuf> = Default::default();
    let pages = site_files(root, PAGE_EXTS);
    for page in &pages {
        let Ok(text) = std::fs::read_to_string(page) else { continue };
        let dom = Dom::parse(&text);
        let dir = page.parent().unwrap_or(root);
        for n in &dom.nodes {
            for attr in ["href", "src"] {
                let Some(v) = n.attr(attr) else { continue };
                let v = v.trim();
                if v.is_empty() || v.starts_with('#') || v.contains("://") || v.starts_with("//") || v.starts_with("mailto:") || v.starts_with("tel:") || v.starts_with("javascript:") || v.starts_with("data:") || v.contains("<?") {
                    if v.contains("://") || v.starts_with("//") {
                        // external: just list (no network access)
                    }
                    continue;
                }
                let clean = v.split(['?', '#']).next().unwrap_or("");
                let target = if let Some(stripped) = clean.strip_prefix('/') { root.join(stripped) } else { dir.join(clean) };
                let target = normalize(&target);
                if target.exists() {
                    linked.insert(target);
                } else {
                    out.push(ResultRow {
                        file: Some(page.clone()),
                        line: line_of(&text, n.start),
                        kind: "error".into(),
                        message: format!("Broken link: {attr}=\"{v}\""),
                        byte: Some((n.start, n.start)),
                    });
                }
            }
        }
    }
    // orphaned pages: pages nobody links to (excluding index pages)
    for page in &pages {
        let name = page.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        if !linked.contains(&normalize(page)) && !name.starts_with("index") && !name.ends_with(".dwt") {
            out.push(ResultRow { file: Some(page.clone()), line: 1, kind: "info".into(), message: "Orphaned file: no page links to it".into(), byte: None });
        }
    }
    out
}

pub fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

pub struct FindOptions {
    pub match_case: bool,
    pub whole_word: bool,
    pub regex: bool,
}

pub fn build_regex(pat: &str, o: &FindOptions) -> Option<Regex> {
    if pat.is_empty() {
        return None;
    }
    let mut p = if o.regex { pat.to_string() } else { regex::escape(pat) };
    if o.whole_word {
        p = format!(r"\b{p}\b");
    }
    if !o.match_case {
        p = format!("(?i){p}");
    }
    Regex::new(&p).ok()
}

pub fn find_all(text: &str, re: &Regex) -> Vec<(usize, usize)> {
    re.find_iter(text).filter(|m| m.end() > m.start()).map(|m| (m.start(), m.end())).take(20000).collect()
}

pub fn find_in_files(files: &[PathBuf], re: &Regex) -> Vec<ResultRow> {
    let mut out = vec![];
    for f in files {
        let Ok(text) = std::fs::read_to_string(f) else { continue };
        for (a, b) in find_all(&text, re) {
            let ls = text[..a].rfind('\n').map(|x| x + 1).unwrap_or(0);
            let le = text[a..].find('\n').map(|x| a + x).unwrap_or(text.len());
            out.push(ResultRow {
                file: Some(f.clone()),
                line: line_of(&text, a),
                kind: "match".into(),
                message: text[ls..le].trim().chars().take(160).collect(),
                byte: Some((a, b)),
            });
            if out.len() > 5000 {
                return out;
            }
        }
    }
    out
}

/// Clean up HTML: remove empty inline tags, redundant nested tags and stray non-breaking
/// spaces in empty paragraphs; collapse multiple blank lines.
pub fn clean_up_html(text: &str) -> (String, usize) {
    let mut t = text.to_string();
    let mut changes = 0;
    let empty = Regex::new(r"(?i)<(span|font|b|i|strong|em|u|small)(\s[^>]*)?>\s*</(span|font|b|i|strong|em|u|small)>").unwrap();
    loop {
        let before = t.clone();
        t = empty
            .replace_all(&t, |c: &regex::Captures| {
                if c[1].eq_ignore_ascii_case(&c[3]) {
                    changes += 1;
                    String::new()
                } else {
                    c[0].to_string()
                }
            })
            .to_string();
        if t == before {
            break;
        }
    }
    let nested = Regex::new(r"(?i)<(b|i|strong|em|u)>\s*<(b|i|strong|em|u)>([^<]*)</(b|i|strong|em|u)>\s*</(b|i|strong|em|u)>").unwrap();
    t = nested
        .replace_all(&t, |c: &regex::Captures| {
            if c[1].eq_ignore_ascii_case(&c[2]) {
                changes += 1;
                format!("<{}>{}</{}>", &c[1], &c[3], &c[1])
            } else {
                c[0].to_string()
            }
        })
        .to_string();
    let blank = Regex::new(r"\n[ \t]*\n([ \t]*\n)+").unwrap();
    let n = blank.find_iter(&t).count();
    changes += n;
    t = blank.replace_all(&t, "\n\n").to_string();
    let trailing = Regex::new(r"[ \t]+\n").unwrap();
    changes += trailing.find_iter(&t).count();
    t = trailing.replace_all(&t, "\n").to_string();
    (t, changes)
}

/// Clean up Word HTML: strip mso styles, o: tags, class="Mso…", conditional comments.
pub fn clean_up_word(text: &str) -> (String, usize) {
    let mut t = text.to_string();
    let mut n = 0;
    for (pat, rep) in [
        (r#"(?is)<!--\[if [^\]]*\]>.*?<!\[endif\]-->"#, ""),
        (r#"(?i)</?o:[^>]*>"#, ""),
        (r#"(?i)\sclass="?Mso[^"\s>]*"?"#, ""),
        (r#"(?i)mso-[a-z\-]+:[^;"]*;?"#, ""),
        (r#"(?i)\sstyle="\s*""#, ""),
        (r#"(?i)\slang="?[a-z\-]+"?"#, ""),
    ] {
        let re = Regex::new(pat).unwrap();
        n += re.find_iter(&t).count();
        t = re.replace_all(&t, rep).to_string();
    }
    (t, n)
}

/// Turn a template (.dwt) into a new page: editable regions become instance regions.
pub fn instance_from_template(template_text: &str, template_rel: &str) -> String {
    let mut t = template_text.replace("<!-- TemplateBeginEditable", "<!-- InstanceBeginEditable").replace("<!-- TemplateEndEditable -->", "<!-- InstanceEndEditable -->");
    let marker = format!("<!-- InstanceBegin template=\"{template_rel}\" codeOutsideHTMLIsLocked=\"false\" -->");
    if let Some(p) = t.to_ascii_lowercase().find("<html") {
        if let Some(gt) = t[p..].find('>') {
            t.insert_str(p + gt + 1, &marker);
        }
    } else {
        t.insert_str(0, &marker);
    }
    if let Some(p) = t.to_ascii_lowercase().rfind("</html>") {
        t.insert_str(p, "<!-- InstanceEnd -->");
    } else {
        t.push_str("<!-- InstanceEnd -->");
    }
    t
}

fn editable_regions(text: &str, begin: &str, end: &str) -> Vec<(String, String)> {
    let re = Regex::new(&format!(r#"(?s)<!-- {begin} name="([^"]*)" -->(.*?)<!-- {end} -->"#)).unwrap();
    re.captures_iter(text).map(|c| (c[1].to_string(), c[2].to_string())).collect()
}

/// Rebuild a page from its template, keeping the page's editable region contents.
pub fn update_instance(template_text: &str, template_rel: &str, page_text: &str) -> String {
    let regions = editable_regions(page_text, "InstanceBeginEditable", "InstanceEndEditable");
    let mut fresh = instance_from_template(template_text, template_rel);
    for (name, content) in regions {
        let re = Regex::new(&format!(r#"(?s)(<!-- InstanceBeginEditable name="{}" -->).*?(<!-- InstanceEndEditable -->)"#, regex::escape(&name))).unwrap();
        fresh = re.replace(&fresh, |c: &regex::Captures| format!("{}{}{}", &c[1], content, &c[2])).to_string();
    }
    fresh
}

/// Update every page in the site that was made from `template`.
pub fn update_pages_from_template(root: &Path, template: &Path) -> Vec<ResultRow> {
    let Ok(tt) = std::fs::read_to_string(template) else { return vec![] };
    let rel = format!("/{}", template.strip_prefix(root).unwrap_or(template).to_string_lossy().replace('\\', "/"));
    let mut out = vec![];
    for page in site_files(root, PAGE_EXTS) {
        if page == template {
            continue;
        }
        let Ok(pt) = std::fs::read_to_string(&page) else { continue };
        if pt.contains(&format!("InstanceBegin template=\"{rel}\"")) {
            let updated = update_instance(&tt, &rel, &pt);
            if updated != pt && std::fs::write(&page, &updated).is_ok() {
                out.push(ResultRow { file: Some(page.clone()), line: 1, kind: "info".into(), message: "Updated from template".into(), byte: None });
            }
        }
    }
    if out.is_empty() {
        out.push(ResultRow { file: Some(template.to_path_buf()), line: 1, kind: "info".into(), message: "No pages use this template".into(), byte: None });
    }
    out
}

/// Collect assets in a site: images, colours and URLs.
pub struct Assets {
    pub images: Vec<PathBuf>,
    pub colors: Vec<String>,
    pub urls: Vec<String>,
    pub media: Vec<PathBuf>,
    pub scripts: Vec<PathBuf>,
}

pub fn collect_assets(root: &Path) -> Assets {
    let images = site_files(root, &["png", "jpg", "jpeg", "gif", "svg", "webp", "bmp", "ico"]);
    let media = site_files(root, &["mp4", "webm", "ogg", "mp3", "wav", "m4a", "mov"]);
    let scripts = site_files(root, &["js"]);
    let mut colors = std::collections::BTreeSet::new();
    let mut urls = std::collections::BTreeSet::new();
    let col = Regex::new(r"#[0-9a-fA-F]{6}\b|#[0-9a-fA-F]{3}\b").unwrap();
    let url = Regex::new(r#"https?://[^\s"'<>)]+"#).unwrap();
    for f in site_files(root, &["html", "htm", "css", "php", "scss", "less"]).iter().take(400) {
        if let Ok(t) = std::fs::read_to_string(f) {
            for m in col.find_iter(&t) {
                colors.insert(m.as_str().to_ascii_lowercase());
            }
            for m in url.find_iter(&t) {
                urls.insert(m.as_str().to_string());
            }
        }
    }
    Assets { images, colors: colors.into_iter().take(300).collect(), urls: urls.into_iter().take(300).collect(), media, scripts }
}

/// Make a relative URL from a page's folder to a file.
pub fn relative_url(from_dir: Option<&Path>, target: &Path) -> String {
    let Some(from) = from_dir else { return target.to_string_lossy().replace('\\', "/") };
    let a: Vec<_> = from.components().collect();
    let b: Vec<_> = target.components().collect();
    let mut i = 0;
    while i < a.len() && i < b.len() && a[i] == b[i] {
        i += 1;
    }
    if i == 0 {
        return target.to_string_lossy().replace('\\', "/");
    }
    let mut parts: Vec<String> = vec!["..".into(); a.len() - i];
    for c in &b[i..] {
        parts.push(c.as_os_str().to_string_lossy().to_string());
    }
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_round_trip_keeps_page_content() {
        let tpl = "<html><body><h1>Site</h1><!-- TemplateBeginEditable name=\"main\" -->x<!-- TemplateEndEditable --></body></html>";
        let page = instance_from_template(tpl, "/Templates/t.dwt").replace(">x<", ">My content<");
        let new_tpl = tpl.replace("<h1>Site</h1>", "<h1>New Site</h1>");
        let updated = update_instance(&new_tpl, "/Templates/t.dwt", &page);
        assert!(updated.contains("New Site"));
        assert!(updated.contains("My content"));
    }

    #[test]
    fn validation_finds_problems() {
        let rows = validate("<html><body><img src=a.png><div id=a></div><p id=a>x</body></html>", None);
        assert!(rows.iter().any(|r| r.message.contains("alt")));
        assert!(rows.iter().any(|r| r.message.contains("Duplicate id")));
    }

    #[test]
    fn clean_up_removes_empty_tags() {
        let (t, n) = clean_up_html("<p>a<span></span><b><b>x</b></b></p>");
        assert!(n >= 2);
        assert_eq!(t, "<p>a<b>x</b></p>");
    }
}
