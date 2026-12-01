//! Code colouring for HTML, CSS (and LESS/SCSS), JavaScript, PHP, JSON and XML.
//! Colours for the dark theme.

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId, Stroke};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Lang {
    Html,
    Css,
    Js,
    Php,
    Json,
    Xml,
    Text,
}

impl Lang {
    pub fn from_ext(ext: &str) -> Lang {
        match ext.to_ascii_lowercase().as_str() {
            "html" | "htm" | "xhtml" | "shtml" | "shtm" | "dwt" | "lbi" | "cfm" | "asp" | "aspx" | "jsp" | "tpl" => Lang::Html,
            "css" | "less" | "scss" | "sass" => Lang::Css,
            "js" | "mjs" | "cjs" | "ts" | "jsx" | "tsx" => Lang::Js,
            "php" | "phtml" => Lang::Php,
            "json" => Lang::Json,
            "xml" | "svg" | "xsl" | "rss" => Lang::Xml,
            _ => Lang::Text,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            Lang::Html => "HTML",
            Lang::Css => "CSS",
            Lang::Js => "JavaScript",
            Lang::Php => "PHP",
            Lang::Json => "JSON",
            Lang::Xml => "XML",
            Lang::Text => "Plain Text",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum K {
    Text = 0,
    Tag,
    Attr,
    Str,
    Comment,
    Prop,
    Num,
    Keyword,
    Selector,
    Entity,
    Meta,
    Var,
}

#[derive(Clone)]
pub struct Palette {
    pub bg: Color32,
    pub text: Color32,
    pub tag: Color32,
    pub attr: Color32,
    pub string: Color32,
    pub comment: Color32,
    pub prop: Color32,
    pub selector: Color32,
    pub number: Color32,
    pub keyword: Color32,
    pub meta: Color32,
    pub var: Color32,
    pub line_no: Color32,
    pub hit: Color32,
    pub hit_current: Color32,
    pub match_bg: Color32,
}

impl Palette {
    pub fn dark() -> Self {
        Palette {
            bg: Color32::from_rgb(0x1F, 0x1F, 0x1F),
            text: Color32::from_rgb(0xD2, 0xD4, 0xD4),
            tag: Color32::from_rgb(0x15, 0xB8, 0xCF),
            attr: Color32::from_rgb(0x4C, 0xAF, 0x50),
            string: Color32::from_rgb(0xE8, 0xB4, 0x6A),
            comment: Color32::from_rgb(0x69, 0x74, 0x75),
            prop: Color32::from_rgb(0xA6, 0x81, 0xD6),
            selector: Color32::from_rgb(0xE8, 0x68, 0x68),
            number: Color32::from_rgb(0x4C, 0xAF, 0x50),
            keyword: Color32::from_rgb(0x15, 0xB8, 0xCF),
            meta: Color32::from_rgb(0xE8, 0x68, 0x68),
            var: Color32::from_rgb(0xB7, 0x9B, 0xF7),
            line_no: Color32::from_rgb(0x6A, 0x6A, 0x6A),
            hit: Color32::from_rgb(0xE2, 0xCE, 0x7E),
            hit_current: Color32::from_rgb(0xF5, 0xA6, 0x44),
            match_bg: Color32::from_rgba_unmultiplied(173, 173, 173, 64),
        }
    }
    pub fn light() -> Self {
        // Estimated: a light counterpart in the same spirit.
        Palette {
            bg: Color32::from_rgb(0xFB, 0xFB, 0xFC),
            text: Color32::from_rgb(0x33, 0x36, 0x3B),
            tag: Color32::from_rgb(0x1F, 0x6F, 0xC5),
            attr: Color32::from_rgb(0x2E, 0x7D, 0x32),
            string: Color32::from_rgb(0xB0, 0x5A, 0x00),
            comment: Color32::from_rgb(0x8A, 0x93, 0x96),
            prop: Color32::from_rgb(0x7B, 0x4C, 0xB8),
            selector: Color32::from_rgb(0xC6, 0x28, 0x28),
            number: Color32::from_rgb(0x2E, 0x7D, 0x32),
            keyword: Color32::from_rgb(0x1F, 0x6F, 0xC5),
            meta: Color32::from_rgb(0xC6, 0x28, 0x28),
            var: Color32::from_rgb(0x6A, 0x4C, 0xC8),
            line_no: Color32::from_rgb(0xA0, 0xA4, 0xA8),
            hit: Color32::from_rgb(0xF5, 0xE4, 0x9C),
            hit_current: Color32::from_rgb(0xF5, 0xA6, 0x44),
            match_bg: Color32::from_rgba_unmultiplied(120, 120, 120, 50),
        }
    }
    fn color(&self, k: u8) -> Color32 {
        match k {
            x if x == K::Tag as u8 => self.tag,
            x if x == K::Attr as u8 => self.attr,
            x if x == K::Str as u8 => self.string,
            x if x == K::Comment as u8 => self.comment,
            x if x == K::Prop as u8 => self.prop,
            x if x == K::Num as u8 => self.number,
            x if x == K::Keyword as u8 => self.keyword,
            x if x == K::Selector as u8 => self.selector,
            x if x == K::Entity as u8 => self.prop,
            x if x == K::Meta as u8 => self.meta,
            x if x == K::Var as u8 => self.var,
            _ => self.text,
        }
    }
}

const JS_KEYWORDS: &[&str] = &[
    "var", "let", "const", "function", "return", "if", "else", "for", "while", "do", "switch",
    "case", "break", "continue", "new", "this", "class", "extends", "import", "export", "from",
    "default", "try", "catch", "finally", "throw", "typeof", "instanceof", "in", "of", "async",
    "await", "null", "undefined", "true", "false", "yield", "delete", "void", "static", "super",
    "echo", "print", "foreach", "as", "elseif", "endif", "endforeach", "array", "public",
    "private", "protected", "namespace", "use", "require", "require_once", "include",
    "include_once", "isset", "empty", "unset", "die", "exit", "global", "interface", "trait",
];

pub fn classify(src: &str, lang: Lang) -> Vec<u8> {
    let mut k = vec![K::Text as u8; src.len()];
    match lang {
        Lang::Html | Lang::Xml => html(src, 0, src.len(), &mut k),
        Lang::Css => css(src, 0, src.len(), &mut k),
        Lang::Js | Lang::Json => js(src, 0, src.len(), &mut k, false),
        Lang::Php => {
            html(src, 0, src.len(), &mut k);
        }
        Lang::Text => {}
    }
    k
}

fn fill(k: &mut [u8], a: usize, b: usize, kind: K) {
    let b = b.min(k.len());
    if a < b {
        for x in &mut k[a..b] {
            *x = kind as u8;
        }
    }
}

fn html(s: &str, from: usize, to: usize, k: &mut [u8]) {
    let b = s.as_bytes();
    let mut i = from;
    while i < to {
        if b[i] == b'<' {
            if s[i..].starts_with("<!--") {
                let e = s[i..to].find("-->").map(|e| i + e + 3).unwrap_or(to);
                fill(k, i, e, K::Comment);
                i = e;
                continue;
            }
            if s[i..].starts_with("<?") || s[i..].starts_with("<%") {
                let closer = if s[i..].starts_with("<?") { "?>" } else { "%>" };
                let e = s[i + 2..to].find(closer).map(|e| i + 2 + e + 2).unwrap_or(to);
                let start_len = if s[i..].starts_with("<?php") { 5 } else { 2 };
                fill(k, i, i + start_len, K::Meta);
                js(s, i + start_len, e.saturating_sub(2).max(i + start_len), k, true);
                if e >= i + 2 && s[..e].ends_with(closer) {
                    fill(k, e - 2, e, K::Meta);
                }
                i = e;
                continue;
            }
            if s[i..].starts_with("<!") {
                let e = s[i..to].find('>').map(|e| i + e + 1).unwrap_or(to);
                fill(k, i, e, K::Meta);
                i = e;
                continue;
            }
            // tag
            let mut j = i + 1;
            if j < to && b[j] == b'/' {
                j += 1;
            }
            let ns = j;
            while j < to && (b[j].is_ascii_alphanumeric() || b[j] == b'-' || b[j] == b':') {
                j += 1;
            }
            if j == ns {
                i += 1;
                continue;
            }
            let name = s[ns..j].to_ascii_lowercase();
            fill(k, i, j, K::Tag);
            // attributes
            let mut in_q: Option<u8> = None;
            let mut q_start = 0;
            let mut after_eq = false;
            while j < to {
                let c = b[j];
                if let Some(q) = in_q {
                    if c == q {
                        fill(k, q_start, j + 1, K::Str);
                        in_q = None;
                    }
                    j += 1;
                    continue;
                }
                if c == b'"' || c == b'\'' {
                    in_q = Some(c);
                    q_start = j;
                    j += 1;
                    continue;
                }
                if c == b'>' {
                    let st = if j > 0 && b[j - 1] == b'/' { j - 1 } else { j };
                    fill(k, st, j + 1, K::Tag);
                    j += 1;
                    break;
                }
                if c == b'<' {
                    break;
                }
                if c == b'=' {
                    after_eq = true;
                    j += 1;
                    continue;
                }
                if c.is_ascii_whitespace() {
                    j += 1;
                    continue;
                }
                let ws = j;
                while j < to && !b[j].is_ascii_whitespace() && b[j] != b'=' && b[j] != b'>' && b[j] != b'"' && b[j] != b'\'' {
                    j += 1;
                }
                if after_eq {
                    fill(k, ws, j, K::Str);
                    after_eq = false;
                } else {
                    fill(k, ws, j, K::Attr);
                }
            }
            if in_q.is_some() {
                fill(k, q_start, j, K::Str);
            }
            i = j;
            if b.get(ns.saturating_sub(1)) != Some(&b'/') && (name == "style" || name == "script") {
                let close = format!("</{name}");
                let e = s[i..to].to_ascii_lowercase().find(&close).map(|e| i + e).unwrap_or(to);
                if name == "style" {
                    css(s, i, e, k);
                } else {
                    js(s, i, e, k, false);
                }
                i = e;
            }
            continue;
        }
        if b[i] == b'&' {
            let e = s[i..to.min(i + 12)].find(';').map(|e| i + e + 1);
            if let Some(e) = e {
                if s[i + 1..e - 1].chars().all(|c| c.is_ascii_alphanumeric() || c == '#') {
                    fill(k, i, e, K::Entity);
                    i = e;
                    continue;
                }
            }
        }
        i += 1;
    }
}

fn css(s: &str, from: usize, to: usize, k: &mut [u8]) {
    let b = s.as_bytes();
    let mut i = from;
    let mut depth = 0;
    let mut in_value = false;
    while i < to {
        let c = b[i];
        if c == b'/' && i + 1 < to && b[i + 1] == b'*' {
            let e = s[i + 2..to].find("*/").map(|e| i + 2 + e + 2).unwrap_or(to);
            fill(k, i, e, K::Comment);
            i = e;
            continue;
        }
        if c == b'/' && i + 1 < to && b[i + 1] == b'/' {
            let e = s[i..to].find('\n').map(|e| i + e).unwrap_or(to);
            fill(k, i, e, K::Comment);
            i = e;
            continue;
        }
        if c == b'"' || c == b'\'' {
            let e = s[i + 1..to].find(c as char).map(|e| i + 1 + e + 1).unwrap_or(to);
            fill(k, i, e, K::Str);
            i = e;
            continue;
        }
        if c == b'{' {
            depth += 1;
            in_value = false;
            i += 1;
            continue;
        }
        if c == b'}' {
            depth -= 1;
            in_value = false;
            i += 1;
            continue;
        }
        if c == b';' {
            in_value = false;
            i += 1;
            continue;
        }
        // is this inside a declaration block? Determine whether the next of { ; } is ':' style
        let ahead_brace = s[i..to].find(['{', '}', ';']).map(|p| b[i + p]);
        let in_block = depth > 0 && ahead_brace != Some(b'{');
        if !in_block {
            // selector or at-rule
            if c == b'@' {
                let e = (i + 1..to).find(|&j| !(b[j].is_ascii_alphanumeric() || b[j] == b'-')).unwrap_or(to);
                fill(k, i, e, K::Keyword);
                i = e;
                continue;
            }
            if c == b'$' || (c == b'@') {
                i += 1;
                continue;
            }
            if !c.is_ascii_whitespace() && c != b',' && c != b'>' {
                fill(k, i, i + 1, K::Selector);
            }
            i += 1;
            continue;
        }
        if !in_value {
            if c == b':' {
                in_value = true;
                i += 1;
                continue;
            }
            if c == b'$' || c == b'@' {
                let e = (i + 1..to).find(|&j| !(b[j].is_ascii_alphanumeric() || b[j] == b'-' || b[j] == b'_')).unwrap_or(to);
                fill(k, i, e, K::Var);
                i = e;
                continue;
            }
            if !c.is_ascii_whitespace() {
                fill(k, i, i + 1, K::Prop);
            }
            i += 1;
            continue;
        }
        // value
        if c.is_ascii_digit() || (c == b'.' && i + 1 < to && b[i + 1].is_ascii_digit()) || (c == b'#' ) {
            let e = (i + 1..to).find(|&j| !(b[j].is_ascii_alphanumeric() || b[j] == b'.' || b[j] == b'%')).unwrap_or(to);
            fill(k, i, e, K::Num);
            i = e;
            continue;
        }
        if c == b'$' || c == b'@' {
            let e = (i + 1..to).find(|&j| !(b[j].is_ascii_alphanumeric() || b[j] == b'-' || b[j] == b'_')).unwrap_or(to);
            fill(k, i, e, K::Var);
            i = e;
            continue;
        }
        if c == b'!' {
            let e = (i + 1..to).find(|&j| !b[j].is_ascii_alphabetic()).unwrap_or(to);
            fill(k, i, e, K::Keyword);
            i = e;
            continue;
        }
        if c.is_ascii_alphabetic() {
            let e = (i + 1..to).find(|&j| !(b[j].is_ascii_alphanumeric() || b[j] == b'-')).unwrap_or(to);
            fill(k, i, e, K::Str);
            i = e;
            continue;
        }
        i += 1;
    }
}

fn js(s: &str, from: usize, to: usize, k: &mut [u8], php: bool) {
    let b = s.as_bytes();
    let mut i = from;
    while i < to {
        let c = b[i];
        if c == b'/' && i + 1 < to && b[i + 1] == b'/' || (php && c == b'#') {
            let e = s[i..to].find('\n').map(|e| i + e).unwrap_or(to);
            fill(k, i, e, K::Comment);
            i = e;
            continue;
        }
        if c == b'/' && i + 1 < to && b[i + 1] == b'*' {
            let e = s[i + 2..to].find("*/").map(|e| i + 2 + e + 2).unwrap_or(to);
            fill(k, i, e, K::Comment);
            i = e;
            continue;
        }
        if c == b'"' || c == b'\'' || c == b'`' {
            let mut j = i + 1;
            while j < to && b[j] != c {
                if b[j] == b'\\' {
                    j += 1;
                }
                if b[j.min(to - 1)] == b'\n' && c != b'`' {
                    break;
                }
                j += 1;
            }
            let e = (j + 1).min(to);
            fill(k, i, e, K::Str);
            i = e;
            continue;
        }
        if c.is_ascii_digit() {
            let e = (i + 1..to).find(|&j| !(b[j].is_ascii_alphanumeric() || b[j] == b'.')).unwrap_or(to);
            fill(k, i, e, K::Num);
            i = e;
            continue;
        }
        if php && c == b'$' {
            let e = (i + 1..to).find(|&j| !(b[j].is_ascii_alphanumeric() || b[j] == b'_')).unwrap_or(to);
            fill(k, i, e, K::Var);
            i = e;
            continue;
        }
        if c.is_ascii_alphabetic() || c == b'_' || c == b'$' {
            let e = (i + 1..to).find(|&j| !(b[j].is_ascii_alphanumeric() || b[j] == b'_' || b[j] == b'$')).unwrap_or(to);
            let w = &s[i..e];
            if JS_KEYWORDS.contains(&w) {
                fill(k, i, e, K::Keyword);
            } else if e < to && b[e] == b'(' {
                fill(k, i, e, K::Prop);
            } else if i > 0 && b[i - 1] == b'.' {
                fill(k, i, e, K::Attr);
            }
            i = e;
            continue;
        }
        i += 1;
    }
}

/// Build a layout job: colours + search hits + bracket/tag match highlight.
#[allow(clippy::too_many_arguments)]
pub fn layout_job(
    src: &str,
    lang: Lang,
    pal: &Palette,
    font: FontId,
    hits: &[(usize, usize)],
    current_hit: Option<usize>,
    matched: &[(usize, usize)],
    wrap_width: f32,
) -> LayoutJob {
    let kinds = classify(src, lang);
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;
    if src.is_empty() {
        return job;
    }
    // background per byte: 0 none, 1 hit, 2 current, 3 matched
    let mut bg = vec![0u8; src.len()];
    for (n, &(a, e)) in hits.iter().enumerate() {
        let v = if Some(n) == current_hit { 2 } else { 1 };
        for x in bg.iter_mut().take(e.min(src.len())).skip(a) {
            *x = v;
        }
    }
    for &(a, e) in matched {
        for x in bg.iter_mut().take(e.min(src.len())).skip(a) {
            if *x == 0 {
                *x = 3;
            }
        }
    }
    let mut start = 0;
    let bytes = src.as_bytes();
    let mut i = 1;
    let push = |job: &mut LayoutJob, a: usize, e: usize, kind: u8, bgk: u8| {
        let color = if bgk == 1 || bgk == 2 { Color32::from_rgb(0x22, 0x22, 0x22) } else { pal.color(kind) };
        let background = match bgk {
            1 => pal.hit,
            2 => pal.hit_current,
            3 => pal.match_bg,
            _ => Color32::TRANSPARENT,
        };
        let italics = false;
        job.append(
            &src[a..e],
            0.0,
            TextFormat {
                font_id: font.clone(),
                color,
                background,
                italics,
                underline: Stroke::NONE,
                ..Default::default()
            },
        );
    };
    while i <= bytes.len() {
        let boundary = i == bytes.len() || kinds[i] != kinds[start] || bg[i] != bg[start];
        if boundary && src.is_char_boundary(i) {
            push(&mut job, start, i, kinds[start], bg[start]);
            start = i;
        }
        i += 1;
    }
    job
}
