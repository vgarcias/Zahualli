//! A small CSS reader: rules with their selectors, declarations and byte ranges, grouped by
//! @media. Used by the CSS Designer panel and the live view.

use crate::html::{Dom, Node};

#[derive(Clone, Debug)]
pub struct Decl {
    pub prop: String,
    pub value: String,
    pub important: bool,
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub selector: String,
    pub decls: Vec<Decl>,
    pub media: Option<String>,
    /// Byte range of the body between `{` and `}` (exclusive), relative to the sheet text.
    pub body_start: usize,
    pub body_end: usize,
    pub sel_start: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Sheet {
    pub rules: Vec<Rule>,
    pub medias: Vec<String>,
}

fn strip_comments(s: &str) -> String {
    // replace comments with spaces so byte offsets stay the same
    let mut out: Vec<u8> = s.as_bytes().to_vec();
    let b = s.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        if b[i] == b'/' && b[i + 1] == b'*' {
            let end = s[i + 2..].find("*/").map(|e| i + 2 + e + 2).unwrap_or(b.len());
            for c in out.iter_mut().take(end).skip(i) {
                if *c != b'\n' {
                    *c = b' ';
                }
            }
            i = end;
        } else {
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

pub fn parse_decls(body: &str) -> Vec<Decl> {
    let mut v = vec![];
    for part in body.split(';') {
        if let Some((p, val)) = part.split_once(':') {
            let prop = p.trim().to_ascii_lowercase();
            let mut value = val.trim().to_string();
            let mut important = false;
            if let Some(x) = value.to_ascii_lowercase().find("!important") {
                value.truncate(x);
                value = value.trim().to_string();
                important = true;
            }
            if !prop.is_empty() && !prop.contains('{') {
                v.push(Decl { prop, value, important });
            }
        }
    }
    v
}

impl Sheet {
    pub fn parse(src: &str) -> Sheet {
        let clean = strip_comments(src);
        let mut sheet = Sheet::default();
        parse_block(&clean, 0, clean.len(), None, &mut sheet);
        sheet
    }
}

fn parse_block(s: &str, from: usize, to: usize, media: Option<String>, sheet: &mut Sheet) {
    let b = s.as_bytes();
    let mut i = from;
    while i < to {
        // skip whitespace
        while i < to && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= to {
            break;
        }
        let sel_start = i;
        // read until { or ;
        let mut j = i;
        while j < to && b[j] != b'{' && b[j] != b';' && b[j] != b'}' {
            j += 1;
        }
        if j >= to {
            break;
        }
        if b[j] == b';' || b[j] == b'}' {
            i = j + 1;
            continue; // @import etc.
        }
        let prelude = s[i..j].trim().to_string();
        // find matching }
        let mut depth = 0;
        let mut k = j;
        while k < to {
            if b[k] == b'{' {
                depth += 1;
            } else if b[k] == b'}' {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            k += 1;
        }
        let body_start = j + 1;
        let body_end = k.min(to);
        if prelude.starts_with("@media") {
            let m = prelude.trim_start_matches("@media").trim().to_string();
            if !sheet.medias.contains(&m) {
                sheet.medias.push(m.clone());
            }
            parse_block(s, body_start, body_end, Some(m), sheet);
        } else if prelude.starts_with('@') {
            // keyframes, font-face... keep font-face as a rule, skip others
            if prelude.starts_with("@font-face") {
                sheet.rules.push(Rule {
                    selector: prelude,
                    decls: parse_decls(&s[body_start..body_end]),
                    media: media.clone(),
                    body_start,
                    body_end,
                    sel_start,
                });
            }
        } else {
            sheet.rules.push(Rule {
                selector: prelude,
                decls: parse_decls(&s[body_start..body_end]),
                media: media.clone(),
                body_start,
                body_end,
                sel_start,
            });
        }
        i = k + 1;
    }
}

/// Does a media condition apply at this viewport width?
pub fn media_applies(media: &str, width: f32) -> bool {
    let m = media.to_ascii_lowercase();
    if m.contains("print") && !m.contains("screen") {
        return false;
    }
    let mut ok = true;
    for (key, is_min) in [("min-width", true), ("max-width", false)] {
        let mut rest = m.as_str();
        while let Some(p) = rest.find(key) {
            let after = &rest[p + key.len()..];
            let num: String = after
                .trim_start_matches([':', ' '])
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            if let Ok(v) = num.parse::<f32>() {
                let v = if after.contains("em") && !after.contains("px") { v * 16.0 } else { v };
                if is_min && width < v {
                    ok = false;
                }
                if !is_min && width > v {
                    ok = false;
                }
            }
            rest = &rest[p + key.len()..];
        }
    }
    ok
}

/// Specificity (ids, classes, tags) of a simple selector.
pub fn specificity(sel: &str) -> (u32, u32, u32) {
    let mut ids = 0;
    let mut cls = 0;
    let mut tags = 0;
    for part in sel.split(|c: char| c.is_whitespace() || c == '>' || c == '+' || c == '~') {
        if part.is_empty() {
            continue;
        }
        ids += part.matches('#').count() as u32;
        cls += part.matches('.').count() as u32 + part.matches('[').count() as u32 + part.matches(':').count() as u32;
        let first = part.chars().next().unwrap_or(' ');
        if first.is_ascii_alphabetic() {
            tags += 1;
        }
    }
    (ids, cls, tags)
}

fn compound_matches(dom: &Dom, n: &Node, comp: &str) -> bool {
    if comp == "*" {
        return true;
    }
    // strip pseudo classes we can't evaluate; reject state pseudos (hover etc.)
    let (base, pseudo) = match comp.find(':') {
        Some(p) => (&comp[..p], Some(&comp[p..])),
        None => (comp, None),
    };
    if let Some(ps) = pseudo {
        let ok = ps.starts_with(":root") || ps.starts_with(":first-child") || ps.starts_with(":not") || ps.starts_with(":link") || ps.starts_with(":visited");
        if !ok {
            return false;
        }
        if ps.starts_with(":root") && n.tag != "html" {
            return false;
        }
        if ps.starts_with(":first-child") {
            if let Some(p) = n.parent {
                let first = dom.nodes[p].children.iter().find(|&&c| dom.nodes[c].is_element());
                if first.map(|&f| !std::ptr::eq(&dom.nodes[f], n)).unwrap_or(true) {
                    return false;
                }
            }
        }
    }
    // remove attribute selectors (accept them if attribute exists)
    let mut base = base.to_string();
    while let Some(s) = base.find('[') {
        let e = base[s..].find(']').map(|e| s + e + 1).unwrap_or(base.len());
        let inner = base[s + 1..e.saturating_sub(1).max(s + 1)].to_string();
        let name = inner.split(['=', '~', '|', '^', '$', '*']).next().unwrap_or("").trim().to_string();
        if !name.is_empty() && n.attr(&name).is_none() {
            return false;
        }
        if let Some((_, val)) = inner.split_once('=') {
            let val = val.trim_matches(['"', '\'', ' ']);
            if let Some(a) = n.attr(&name) {
                if !inner.contains("*=") && !inner.contains("^=") && !inner.contains("$=") && !inner.contains("~=") && a != val {
                    return false;
                }
            }
        }
        base.replace_range(s..e, "");
    }
    // tag
    let mut rest = base.as_str();
    let tag_end = rest.find(['.', '#']).unwrap_or(rest.len());
    let tag = &rest[..tag_end];
    if !tag.is_empty() && tag != "*" && !tag.eq_ignore_ascii_case(&n.tag) {
        return false;
    }
    rest = &rest[tag_end..];
    let classes = n.classes();
    while !rest.is_empty() {
        let kind = rest.as_bytes()[0];
        let next = rest[1..].find(['.', '#']).map(|p| p + 1).unwrap_or(rest.len());
        let name = &rest[1..next];
        if kind == b'.' && !classes.contains(&name) {
            return false;
        }
        if kind == b'#' && n.attr("id") != Some(name) {
            return false;
        }
        rest = &rest[next..];
    }
    true
}

/// Does this (single, non-comma) selector match the node?
pub fn selector_matches(dom: &Dom, idx: usize, sel: &str) -> bool {
    // tokenise into compounds and combinators
    let s = sel.replace('>', " > ").replace('+', " + ").replace('~', " ~ ");
    let parts: Vec<&str> = s.split_whitespace().collect();
    if parts.is_empty() {
        return false;
    }
    fn matches_from(dom: &Dom, idx: usize, parts: &[&str]) -> bool {
        let last = parts[parts.len() - 1];
        if !compound_matches(dom, &dom.nodes[idx], last) {
            return false;
        }
        if parts.len() == 1 {
            return true;
        }
        let comb = parts[parts.len() - 2];
        match comb {
            ">" => {
                let rest = &parts[..parts.len() - 2];
                let mut p = dom.nodes[idx].parent;
                while let Some(pi) = p {
                    if dom.nodes[pi].is_element() {
                        return !rest.is_empty() && matches_from(dom, pi, rest);
                    }
                    p = dom.nodes[pi].parent;
                }
                false
            }
            "+" | "~" => {
                let rest = &parts[..parts.len() - 2];
                let Some(p) = dom.nodes[idx].parent else { return false };
                let sibs: Vec<usize> = dom.nodes[p].children.iter().copied().filter(|&c| dom.nodes[c].is_element()).collect();
                let pos = sibs.iter().position(|&c| c == idx).unwrap_or(0);
                if comb == "+" {
                    pos > 0 && matches_from(dom, sibs[pos - 1], rest)
                } else {
                    sibs[..pos].iter().any(|&s| matches_from(dom, s, rest))
                }
            }
            _ => {
                let rest = &parts[..parts.len() - 1];
                let mut p = dom.nodes[idx].parent;
                while let Some(pi) = p {
                    if dom.nodes[pi].is_element() && matches_from(dom, pi, rest) {
                        return true;
                    }
                    p = dom.nodes[pi].parent;
                }
                false
            }
        }
    }
    matches_from(dom, idx, &parts)
}

pub fn selector_list_matches(dom: &Dom, idx: usize, list: &str) -> Option<(u32, u32, u32)> {
    let mut best = None;
    for sel in list.split(',') {
        let sel = sel.trim();
        if sel.is_empty() || sel.contains("::") {
            continue;
        }
        if selector_matches(dom, idx, sel) {
            let sp = specificity(sel);
            if best.map(|b| sp > b).unwrap_or(true) {
                best = Some(sp);
            }
        }
    }
    best
}

/// Common CSS properties grouped like the CSS Designer's categories.
pub const PROPERTY_GROUPS: &[(&str, &[&str])] = &[
    ("Layout", &["width", "height", "min-width", "max-width", "min-height", "max-height", "display", "box-sizing", "margin", "padding", "position", "top", "right", "bottom", "left", "float", "clear", "overflow", "z-index", "visibility", "opacity", "flex-direction", "flex-wrap", "justify-content", "align-items", "gap", "grid-template-columns"]),
    ("Text", &["color", "font-family", "font-style", "font-weight", "font-size", "line-height", "text-align", "text-decoration", "text-indent", "text-shadow", "text-transform", "letter-spacing", "word-spacing", "white-space", "vertical-align", "list-style-type"]),
    ("Border", &["border", "border-width", "border-style", "border-color", "border-radius", "border-top", "border-right", "border-bottom", "border-left", "outline"]),
    ("Background", &["background", "background-color", "background-image", "background-position", "background-size", "background-repeat", "background-attachment", "box-shadow"]),
    ("More", &["cursor", "transition", "transform", "animation", "content", "filter"]),
];

pub fn all_properties() -> Vec<&'static str> {
    PROPERTY_GROUPS.iter().flat_map(|(_, p)| p.iter().copied()).collect()
}

/// Rewrite one declaration in a rule body: set, add or (value empty) remove.
pub fn set_decl_in_body(body: &str, prop: &str, value: &str) -> String {
    let mut decls = parse_decls(body);
    if let Some(d) = decls.iter_mut().find(|d| d.prop == prop) {
        d.value = value.to_string();
    } else if !value.is_empty() {
        decls.push(Decl { prop: prop.to_string(), value: value.to_string(), important: false });
    }
    decls.retain(|d| !d.value.is_empty());
    let indent = if body.contains('\n') { "\n    " } else { " " };
    let mut s = String::new();
    for d in &decls {
        s.push_str(indent);
        s.push_str(&format!("{}: {}{};", d.prop, d.value, if d.important { " !important" } else { "" }));
    }
    s.push_str(if body.contains('\n') { "\n" } else { " " });
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_media() {
        let s = Sheet::parse("body{color:red} @media (max-width:600px){ .a{margin:0} }");
        assert_eq!(s.rules.len(), 2);
        assert_eq!(s.medias.len(), 1);
        assert!(media_applies("(max-width:600px)", 375.0));
        assert!(!media_applies("(max-width:600px)", 1000.0));
    }
}
