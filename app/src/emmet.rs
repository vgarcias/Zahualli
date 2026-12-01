//! Abbreviation expansion on Tab (on by default). Supports `tag#id.class[attr=v]{text}*n`, `>`
//! (child), `+` (sibling) and `^` (climb up), e.g. `ul>li.item*3`, `nav>a{Link}*2`, `.box`.

use crate::html::is_void;

#[derive(Debug, Default, Clone)]
struct Elem {
    tag: String,
    id: Option<String>,
    classes: Vec<String>,
    attrs: Vec<(String, String)>,
    text: Option<String>,
    count: usize,
    children: Vec<Elem>,
}

/// Parse one element token like `li.item#a[href=x]{Text}*3`.
fn parse_elem(s: &str) -> Option<Elem> {
    let mut e = Elem { count: 1, ..Default::default() };
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut tag = String::new();
    while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == '-' || b[i] == ':') {
        tag.push(b[i]);
        i += 1;
    }
    while i < b.len() {
        match b[i] {
            '#' | '.' => {
                let kind = b[i];
                i += 1;
                let mut name = String::new();
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == '-' || b[i] == '_') {
                    name.push(b[i]);
                    i += 1;
                }
                if name.is_empty() {
                    return None;
                }
                if kind == '#' {
                    e.id = Some(name);
                } else {
                    e.classes.push(name);
                }
            }
            '[' => {
                let end = b[i..].iter().position(|c| *c == ']')? + i;
                let inner: String = b[i + 1..end].iter().collect();
                for part in inner.split_whitespace() {
                    let (k, v) = part.split_once('=').unwrap_or((part, ""));
                    e.attrs.push((k.to_string(), v.trim_matches(['"', '\'']).to_string()));
                }
                i = end + 1;
            }
            '{' => {
                let end = b[i..].iter().position(|c| *c == '}')? + i;
                e.text = Some(b[i + 1..end].iter().collect());
                i = end + 1;
            }
            '*' => {
                i += 1;
                let mut n = String::new();
                while i < b.len() && b[i].is_ascii_digit() {
                    n.push(b[i]);
                    i += 1;
                }
                e.count = n.parse().ok().filter(|n| *n > 0 && *n <= 100)?;
            }
            _ => return None,
        }
    }
    if tag.is_empty() {
        if e.id.is_none() && e.classes.is_empty() {
            return None;
        }
        tag = "div".into();
    }
    e.tag = tag.to_ascii_lowercase();
    Some(e)
}

/// Split at `>`, `+` and `^` outside of `{}`/`[]`.
fn tokens(abbr: &str) -> Vec<(char, String)> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut op = ' ';
    let mut depth = 0;
    for c in abbr.chars() {
        match c {
            '{' | '[' => {
                depth += 1;
                cur.push(c)
            }
            '}' | ']' => {
                depth -= 1;
                cur.push(c)
            }
            '>' | '+' | '^' if depth == 0 => {
                out.push((op, std::mem::take(&mut cur)));
                op = c;
            }
            _ => cur.push(c),
        }
    }
    out.push((op, cur));
    out
}

fn build(abbr: &str) -> Option<Vec<Elem>> {
    // stack of paths into the tree
    let mut roots: Vec<Elem> = vec![];
    let mut path: Vec<usize> = vec![]; // index path to the current element
    for (op, tok) in tokens(abbr) {
        let e = parse_elem(&tok)?;
        fn list_at<'a>(roots: &'a mut Vec<Elem>, path: &[usize]) -> &'a mut Vec<Elem> {
            let mut l = roots;
            for &i in path {
                l = &mut l[i].children;
            }
            l
        }
        match op {
            ' ' => {
                roots.push(e);
                path = vec![roots.len() - 1];
            }
            '>' => {
                let l = list_at(&mut roots, &path);
                l.push(e);
                path.push(l.len() - 1);
            }
            '+' => {
                path.pop();
                let l = list_at(&mut roots, &path);
                l.push(e);
                path.push(l.len() - 1);
            }
            '^' => {
                path.pop();
                path.pop();
                let l = list_at(&mut roots, &path);
                l.push(e);
                path.push(l.len() - 1);
            }
            _ => return None,
        }
    }
    Some(roots)
}

fn render(e: &Elem, indent: &str, unit: &str, out: &mut String, first_cursor: &mut Option<usize>, n: usize) {
    for k in 1..=e.count {
        let num = |s: &str| s.replace('$', &k.to_string());
        out.push_str(indent);
        out.push('<');
        out.push_str(&e.tag);
        if let Some(id) = &e.id {
            out.push_str(&format!(" id=\"{}\"", num(id)));
        }
        if !e.classes.is_empty() {
            out.push_str(&format!(" class=\"{}\"", num(&e.classes.join(" "))));
        }
        let mut attrs = e.attrs.clone();
        match e.tag.as_str() {
            "a" if !attrs.iter().any(|(k, _)| k == "href") => attrs.push(("href".into(), String::new())),
            "img" if !attrs.iter().any(|(k, _)| k == "src") => {
                attrs.push(("src".into(), String::new()));
                attrs.push(("alt".into(), String::new()));
            }
            "link" if attrs.is_empty() => {
                attrs.push(("rel".into(), "stylesheet".into()));
                attrs.push(("href".into(), String::new()));
            }
            "input" if !attrs.iter().any(|(k, _)| k == "type") => attrs.push(("type".into(), "text".into())),
            _ => {}
        }
        for (k2, v) in &attrs {
            out.push_str(&format!(" {k2}=\""));
            if v.is_empty() && first_cursor.is_none() {
                *first_cursor = Some(out.len());
            }
            out.push_str(&num(v));
            out.push('"');
        }
        out.push('>');
        if is_void(&e.tag) {
            out.push('\n');
            continue;
        }
        if e.children.is_empty() {
            if let Some(t) = &e.text {
                out.push_str(&num(t));
            } else if first_cursor.is_none() {
                *first_cursor = Some(out.len());
            }
        } else {
            out.push('\n');
            let inner = format!("{indent}{unit}");
            for c in &e.children {
                render(c, &inner, unit, out, first_cursor, n);
            }
            out.push_str(indent);
        }
        out.push_str(&format!("</{}>\n", e.tag));
    }
}

/// Try to expand the abbreviation ending at `cursor` (byte position) in `text`.
/// Returns (start byte of the abbreviation, expansion, cursor offset inside the expansion).
pub fn expand(text: &str, cursor: usize, unit: &str) -> Option<(usize, String, usize)> {
    let before = &text[..cursor];
    // the abbreviation is the run of non-space characters before the cursor (spaces allowed inside {})
    let mut start = cursor;
    let mut depth = 0;
    for (i, c) in before.char_indices().rev() {
        match c {
            '}' => depth += 1,
            '{' => depth -= 1,
            c if c.is_whitespace() && depth == 0 => break,
            '<' | '>' if depth == 0 && i + 1 == cursor => return None,
            _ => {}
        }
        start = i;
    }
    let abbr = &before[start..];
    if abbr.is_empty() || abbr.contains('<') || abbr.starts_with('>') {
        return None;
    }
    // a bare word must be a known tag
    let has_ops = abbr.contains(['>', '+', '*', '#', '.', '[', '{', '^']);
    let word: String = abbr.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
    if !has_ops && !crate::data::HTML_TAGS.contains(&word.to_ascii_lowercase().as_str()) {
        return None;
    }
    // only in text content, not inside a tag
    let lt = before[..start].rfind('<');
    let gt = before[..start].rfind('>');
    if lt > gt {
        return None;
    }
    let roots = build(abbr)?;
    let line_start = before[..start].rfind('\n').map(|p| p + 1).unwrap_or(0);
    let indent: String = before[line_start..start].chars().take_while(|c| c.is_whitespace()).collect();
    let mut out = String::new();
    let mut cur = None;
    for r in &roots {
        render(r, "", unit, &mut out, &mut cur, 0);
    }
    // every line after the first gets the current line's indentation
    let mut fixed = String::new();
    let mut cur_fixed = None;
    let mut pos = 0;
    for (i, line) in out.split_inclusive('\n').enumerate() {
        if i > 0 {
            fixed.push_str(&indent);
        }
        let line_start_fixed = fixed.len();
        if let Some(c) = cur {
            if cur_fixed.is_none() && c >= pos && c <= pos + line.len() {
                cur_fixed = Some(line_start_fixed + (c - pos));
            }
        }
        fixed.push_str(line);
        pos += line.len();
    }
    let trimmed = fixed.trim_end_matches('\n').to_string();
    let c = cur_fixed.unwrap_or(trimmed.len()).min(trimmed.len());
    Some((start, trimmed, c))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expands_list() {
        let (s, out, _) = expand("ul>li.item*2", 12, "    ").unwrap();
        assert_eq!(s, 0);
        assert_eq!(out, "<ul>\n    <li class=\"item\"></li>\n    <li class=\"item\"></li>\n</ul>");
    }
    #[test]
    fn expands_class_and_text() {
        let (_, out, c) = expand("  .box{Hi}", 10, "  ").unwrap();
        assert_eq!(out, "<div class=\"box\">Hi</div>");
        assert!(c <= out.len());
    }
    #[test]
    fn ignores_plain_words() {
        assert!(expand("hello", 5, "  ").is_none());
    }
}
