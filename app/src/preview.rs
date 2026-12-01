//! Live view: draws an HTML page with its CSS (a practical subset of it) inside the app.
//! Elements can be hovered and clicked to select them.

use crate::css::{self, Sheet};
use crate::fonts;
use crate::html::{is_block, Dom};
use egui::{Align, Color32, CornerRadius, FontFamily, FontId, Frame, Margin, RichText, Sense, Stroke, Vec2};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Display {
    Block,
    Inline,
    InlineBlock,
    Flex,
    Grid,
    ListItem,
    Table,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Len {
    Px(f32),
    Pct(f32),
    Auto,
}

#[derive(Clone, Debug)]
pub struct Style {
    // inherited
    pub color: Color32,
    pub font_size: f32,
    pub bold: bool,
    pub italic: bool,
    pub mono: bool,
    pub serif: bool,
    pub align: Align,
    pub underline: bool,
    pub strike: bool,
    pub upper: Option<bool>, // Some(true) uppercase, Some(false) lowercase
    pub list_ordered: bool,
    pub white_pre: bool,
    // not inherited
    pub display: Display,
    pub bg: Option<Color32>,
    pub padding: [f32; 4], // top right bottom left
    pub margin: [Len; 4],
    pub border: Option<(f32, Color32)>,
    pub radius: f32,
    pub width: Option<Len>,
    pub max_width: Option<Len>,
    pub height: Option<f32>,
    pub flex_column: bool,
    pub gap: f32,
    pub hidden: bool,
    pub shadow: bool,
    pub grid_cols: usize,
}

impl Default for Style {
    fn default() -> Self {
        Style {
            color: Color32::from_rgb(0, 0, 0),
            font_size: 16.0,
            bold: false,
            italic: false,
            mono: false,
            serif: false,
            align: Align::LEFT,
            underline: false,
            strike: false,
            upper: None,
            list_ordered: false,
            white_pre: false,
            display: Display::Inline,
            bg: None,
            padding: [0.0; 4],
            margin: [Len::Px(0.0); 4],
            border: None,
            radius: 0.0,
            width: None,
            max_width: None,
            height: None,
            flex_column: false,
            gap: 0.0,
            hidden: false,
            shadow: false,
            grid_cols: 0,
        }
    }
}

pub fn parse_color(v: &str) -> Option<Color32> {
    let v = v.trim().to_ascii_lowercase();
    if let Some(h) = v.strip_prefix('#') {
        let h: String = h.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        let p = |s: &str| u8::from_str_radix(s, 16).ok();
        return match h.len() {
            3 | 4 => {
                let c: Vec<u8> = h.chars().map(|c| p(&format!("{c}{c}")).unwrap_or(0)).collect();
                Some(if h.len() == 4 { Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]) } else { Color32::from_rgb(c[0], c[1], c[2]) })
            }
            6 => Some(Color32::from_rgb(p(&h[0..2])?, p(&h[2..4])?, p(&h[4..6])?)),
            8 => Some(Color32::from_rgba_unmultiplied(p(&h[0..2])?, p(&h[2..4])?, p(&h[4..6])?, p(&h[6..8])?)),
            _ => None,
        };
    }
    if v.starts_with("rgb") || v.starts_with("hsl") {
        let inner = v.split_once('(')?.1.trim_end_matches(')');
        let nums: Vec<f32> = inner
            .split([',', ' ', '/'])
            .filter(|s| !s.is_empty())
            .map(|s| {
                let t = s.trim_end_matches(['%', 'd', 'e', 'g']);
                let n = t.parse::<f32>().unwrap_or(0.0);
                if s.ends_with('%') && v.starts_with("rgb") { n * 2.55 } else { n }
            })
            .collect();
        if nums.len() < 3 {
            return None;
        }
        let a = nums.get(3).map(|a| if *a <= 1.0 { a * 255.0 } else { *a }).unwrap_or(255.0);
        if v.starts_with("hsl") {
            let (h, s, l) = (nums[0] / 360.0, nums[1] / 100.0, nums[2] / 100.0);
            let rgb = hsl_to_rgb(h, s, l);
            return Some(Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, a as u8));
        }
        return Some(Color32::from_rgba_unmultiplied(nums[0] as u8, nums[1] as u8, nums[2] as u8, a as u8));
    }
    let named = match v.as_str() {
        "black" => (0, 0, 0),
        "white" => (255, 255, 255),
        "red" => (255, 0, 0),
        "green" => (0, 128, 0),
        "blue" => (0, 0, 255),
        "yellow" => (255, 255, 0),
        "orange" => (255, 165, 0),
        "purple" => (128, 0, 128),
        "gray" | "grey" => (128, 128, 128),
        "lightgray" | "lightgrey" => (211, 211, 211),
        "darkgray" | "darkgrey" => (169, 169, 169),
        "silver" => (192, 192, 192),
        "navy" => (0, 0, 128),
        "teal" => (0, 128, 128),
        "maroon" => (128, 0, 0),
        "olive" => (128, 128, 0),
        "lime" => (0, 255, 0),
        "aqua" | "cyan" => (0, 255, 255),
        "fuchsia" | "magenta" => (255, 0, 255),
        "pink" => (255, 192, 203),
        "brown" => (165, 42, 42),
        "gold" => (255, 215, 0),
        "beige" => (245, 245, 220),
        "whitesmoke" => (245, 245, 245),
        "steelblue" => (70, 130, 180),
        "tomato" => (255, 99, 71),
        "coral" => (255, 127, 80),
        "crimson" => (220, 20, 60),
        "indigo" => (75, 0, 130),
        "darkblue" => (0, 0, 139),
        "darkgreen" => (0, 100, 0),
        "skyblue" => (135, 206, 235),
        "lightblue" => (173, 216, 230),
        "transparent" => return Some(Color32::TRANSPARENT),
        _ => return None,
    };
    Some(Color32::from_rgb(named.0, named.1, named.2))
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    if s == 0.0 {
        let v = (l * 255.0) as u8;
        return (v, v, v);
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |mut t: f32| {
        if t < 0.0 {
            t += 1.0
        }
        if t > 1.0 {
            t -= 1.0
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    ((f(h + 1.0 / 3.0) * 255.0) as u8, (f(h) * 255.0) as u8, (f(h - 1.0 / 3.0) * 255.0) as u8)
}

fn parse_len(v: &str, font: f32) -> Option<Len> {
    let v = v.trim();
    if v == "auto" {
        return Some(Len::Auto);
    }
    if v == "0" {
        return Some(Len::Px(0.0));
    }
    let num: String = v.chars().take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
    let n: f32 = num.parse().ok()?;
    let unit = &v[num.len()..];
    Some(match unit {
        "px" | "" => Len::Px(n),
        "em" => Len::Px(n * font),
        "rem" => Len::Px(n * 16.0),
        "%" => Len::Pct(n),
        "pt" => Len::Px(n * 1.333),
        "vw" => Len::Pct(n),
        _ => Len::Px(n),
    })
}

fn px(v: &str, font: f32) -> Option<f32> {
    match parse_len(v, font)? {
        Len::Px(p) => Some(p),
        _ => None,
    }
}

fn four<T: Copy>(vals: &[T]) -> Option<[T; 4]> {
    match vals.len() {
        1 => Some([vals[0]; 4]),
        2 => Some([vals[0], vals[1], vals[0], vals[1]]),
        3 => Some([vals[0], vals[1], vals[2], vals[1]]),
        4 => Some([vals[0], vals[1], vals[2], vals[3]]),
        _ => None,
    }
}

fn ua_style(tag: &str, parent: &Style) -> Style {
    let mut s = Style {
        color: parent.color,
        font_size: parent.font_size,
        bold: parent.bold,
        italic: parent.italic,
        mono: parent.mono,
        serif: parent.serif,
        align: parent.align,
        underline: false,
        strike: false,
        upper: parent.upper,
        list_ordered: parent.list_ordered,
        white_pre: parent.white_pre,
        ..Default::default()
    };
    if is_block(tag) {
        s.display = Display::Block;
    }
    let em = |e: f32| Len::Px(e * s.font_size);
    match tag {
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
            let (size, m) = match tag {
                "h1" => (2.0, 0.67),
                "h2" => (1.5, 0.83),
                "h3" => (1.17, 1.0),
                "h4" => (1.0, 1.33),
                "h5" => (0.83, 1.67),
                _ => (0.67, 2.33),
            };
            s.font_size = parent.font_size * size;
            s.bold = true;
            let mm = Len::Px(m * s.font_size);
            s.margin = [mm, Len::Px(0.0), mm, Len::Px(0.0)];
        }
        "p" | "blockquote" | "figure" | "dl" | "pre" | "fieldset" => {
            s.margin = [em(1.0), Len::Px(0.0), em(1.0), Len::Px(0.0)];
            if tag == "blockquote" || tag == "figure" {
                s.margin[1] = Len::Px(40.0);
                s.margin[3] = Len::Px(40.0);
            }
            if tag == "pre" {
                s.mono = true;
                s.white_pre = true;
            }
            if tag == "fieldset" {
                s.border = Some((1.0, Color32::GRAY));
                s.padding = [8.0, 12.0, 10.0, 12.0];
            }
        }
        "ul" | "ol" => {
            s.margin = [em(1.0), Len::Px(0.0), em(1.0), Len::Px(0.0)];
            s.padding[3] = 24.0;
            s.list_ordered = tag == "ol";
        }
        "li" => s.display = Display::ListItem,
        "b" | "strong" | "th" => s.bold = true,
        "i" | "em" | "cite" | "var" | "dfn" | "address" => s.italic = true,
        "u" | "ins" => s.underline = true,
        "s" | "del" | "strike" => s.strike = true,
        "a" => {
            s.color = Color32::from_rgb(0, 0, 238);
            s.underline = true;
        }
        "code" | "kbd" | "samp" | "tt" => s.mono = true,
        "small" => s.font_size *= 0.83,
        "big" => s.font_size *= 1.2,
        "body" => s.margin = [Len::Px(8.0); 4],
        "table" => s.display = Display::Table,
        "td" => s.padding = [2.0; 4],
        "center" => s.align = Align::Center,
        "hr" => s.margin = [Len::Px(8.0), Len::Px(0.0), Len::Px(8.0), Len::Px(0.0)],
        "button" | "input" | "select" | "textarea" | "img" | "video" | "audio" | "canvas" | "iframe" | "progress" | "meter" => s.display = Display::InlineBlock,
        "head" | "script" | "style" | "title" | "meta" | "link" | "template" | "noscript" | "base" | "source" | "track" | "param" => s.display = Display::None,
        _ => {}
    }
    s
}

fn apply_decl(s: &mut Style, prop: &str, value: &str, parent: &Style) {
    let v = value.trim();
    let font = s.font_size;
    match prop {
        "color" => {
            if let Some(c) = parse_color(v) {
                s.color = c
            }
        }
        "background-color" => s.bg = parse_color(v),
        "background" => {
            if let Some(c) = v.split_whitespace().find_map(parse_color) {
                s.bg = Some(c);
            } else if v.contains("gradient") {
                // use the first colour of a gradient
                let inner = v.split_once('(').map(|x| x.1).unwrap_or("");
                s.bg = inner.split(',').find_map(|p| p.split_whitespace().find_map(parse_color).or_else(|| parse_color(p)));
            } else if v == "none" || v == "transparent" {
                s.bg = None;
            }
        }
        "font-size" => {
            s.font_size = match v {
                "small" => 13.0,
                "medium" => 16.0,
                "large" => 18.0,
                "x-large" => 24.0,
                "xx-large" => 32.0,
                "smaller" => parent.font_size * 0.83,
                "larger" => parent.font_size * 1.2,
                _ => match parse_len(v, parent.font_size) {
                    Some(Len::Px(p)) => p,
                    Some(Len::Pct(p)) => parent.font_size * p / 100.0,
                    _ => s.font_size,
                },
            }
        }
        "font-weight" => s.bold = matches!(v, "bold" | "bolder" | "600" | "700" | "800" | "900"),
        "font-style" => s.italic = v == "italic" || v == "oblique",
        "font-family" => {
            let l = v.to_ascii_lowercase();
            s.mono = l.contains("mono") || l.contains("courier") || l.contains("consolas");
            s.serif = !s.mono && (l.starts_with("georgia") || l.contains("times") || l.starts_with("serif") || l.contains("garamond"));
        }
        "font" => {
            for part in v.split_whitespace() {
                if part == "bold" {
                    s.bold = true;
                }
                if part == "italic" {
                    s.italic = true;
                }
                if let Some(p) = px(part.split('/').next().unwrap_or(""), parent.font_size) {
                    if p > 4.0 {
                        s.font_size = p;
                    }
                }
            }
        }
        "text-align" => {
            s.align = match v {
                "center" => Align::Center,
                "right" | "end" => Align::RIGHT,
                _ => Align::LEFT,
            }
        }
        "text-decoration" | "text-decoration-line" => {
            s.underline = v.contains("underline");
            s.strike = v.contains("line-through");
        }
        "text-transform" => {
            s.upper = match v {
                "uppercase" => Some(true),
                "lowercase" => Some(false),
                _ => None,
            }
        }
        "white-space" => s.white_pre = v.starts_with("pre"),
        "display" => {
            s.display = match v {
                "none" => Display::None,
                "inline" => Display::Inline,
                "inline-block" | "inline-flex" => Display::InlineBlock,
                "flex" => Display::Flex,
                "grid" => Display::Grid,
                "list-item" => Display::ListItem,
                "table" => Display::Table,
                _ => Display::Block,
            }
        }
        "visibility" => s.hidden = v == "hidden",
        "padding" => {
            let vals: Vec<f32> = v.split_whitespace().filter_map(|x| px(x, font)).collect();
            if let Some(f) = four(&vals) {
                s.padding = f;
            }
        }
        "padding-top" => s.padding[0] = px(v, font).unwrap_or(s.padding[0]),
        "padding-right" => s.padding[1] = px(v, font).unwrap_or(s.padding[1]),
        "padding-bottom" => s.padding[2] = px(v, font).unwrap_or(s.padding[2]),
        "padding-left" => s.padding[3] = px(v, font).unwrap_or(s.padding[3]),
        "margin" => {
            let vals: Vec<Len> = v.split_whitespace().filter_map(|x| parse_len(x, font)).collect();
            if let Some(f) = four(&vals) {
                s.margin = f;
            }
        }
        "margin-top" => s.margin[0] = parse_len(v, font).unwrap_or(s.margin[0]),
        "margin-right" => s.margin[1] = parse_len(v, font).unwrap_or(s.margin[1]),
        "margin-bottom" => s.margin[2] = parse_len(v, font).unwrap_or(s.margin[2]),
        "margin-left" => s.margin[3] = parse_len(v, font).unwrap_or(s.margin[3]),
        "border" | "border-top" | "border-bottom" | "border-left" | "border-right" => {
            if v == "none" || v == "0" {
                s.border = None;
            } else {
                let w = v.split_whitespace().find_map(|x| px(x, font)).unwrap_or(1.0);
                let c = v.split_whitespace().find_map(parse_color).unwrap_or(Color32::BLACK);
                if w > 0.0 {
                    s.border = Some((w, c));
                }
            }
        }
        "border-color" => {
            if let Some(c) = parse_color(v) {
                let w = s.border.map(|b| b.0).unwrap_or(1.0);
                s.border = Some((w, c));
            }
        }
        "border-width" => {
            if let Some(w) = px(v.split_whitespace().next().unwrap_or(""), font) {
                let c = s.border.map(|b| b.1).unwrap_or(Color32::BLACK);
                s.border = Some((w, c));
            }
        }
        "border-radius" => s.radius = v.split_whitespace().next().and_then(|x| px(x, font)).unwrap_or(0.0),
        "width" => s.width = parse_len(v, font),
        "max-width" => s.max_width = parse_len(v, font),
        "height" | "min-height" => s.height = px(v, font),
        "flex-direction" => s.flex_column = v.starts_with("column"),
        "gap" | "column-gap" | "grid-gap" => s.gap = v.split_whitespace().next().and_then(|x| px(x, font)).unwrap_or(0.0),
        "grid-template-columns" => {
            let n = if let Some(r) = v.strip_prefix("repeat(") {
                r.split(',').next().and_then(|x| x.trim().parse::<usize>().ok()).unwrap_or(2)
            } else {
                v.split_whitespace().count()
            };
            s.grid_cols = n.max(1);
        }
        "box-shadow" => s.shadow = v != "none",
        "list-style-type" | "list-style" => {
            if v.contains("decimal") {
                s.list_ordered = true
            } else if v.contains("none") {
                s.list_ordered = false;
                s.padding[3] = s.padding[3].min(24.0);
            }
        }
        _ => {}
    }
}

/// A rule ready to apply: selector list, declarations, specificity rank and order.
struct FlatRule {
    selector: String,
    decls: Vec<css::Decl>,
    order: usize,
}

pub fn compute_styles(dom: &Dom, sheets: &[String], width: f32) -> Vec<Style> {
    let mut rules: Vec<FlatRule> = vec![];
    let mut order = 0;
    let mut add_sheet = |text: &str, rules: &mut Vec<FlatRule>| {
        let sh = Sheet::parse(text);
        for r in sh.rules {
            if let Some(m) = &r.media {
                if !css::media_applies(m, width) {
                    continue;
                }
            }
            rules.push(FlatRule { selector: r.selector, decls: r.decls, order });
            order += 1;
        }
    };
    for s in sheets {
        add_sheet(s, &mut rules);
    }
    for i in dom.all_tags("style") {
        let t = dom.nodes[i].text.clone();
        add_sheet(&t, &mut rules);
    }
    let mut styles = vec![Style::default(); dom.nodes.len()];
    // root
    styles[0] = Style { display: Display::Block, ..Default::default() };
    compute_rec(dom, 0, &rules, &mut styles);
    styles
}

fn compute_rec(dom: &Dom, idx: usize, rules: &[FlatRule], styles: &mut Vec<Style>) {
    let children = dom.nodes[idx].children.clone();
    for c in children {
        let n = &dom.nodes[c];
        let parent = styles[idx].clone();
        if !n.is_element() {
            let mut s = parent.clone();
            s.display = Display::Inline;
            s.bg = None;
            s.padding = [0.0; 4];
            s.margin = [Len::Px(0.0); 4];
            s.border = None;
            s.underline = parent.underline;
            styles[c] = s;
            continue;
        }
        let mut s = ua_style(&n.tag, &parent);
        if parent.underline && n.tag != "a" {
            s.underline = true;
        }
        // presentational attributes
        if let Some(a) = n.attr("align") {
            apply_decl(&mut s, "text-align", a, &parent);
        }
        if let Some(a) = n.attr("bgcolor") {
            apply_decl(&mut s, "background-color", a, &parent);
        }
        if let Some(w) = n.attr("width") {
            if n.tag != "img" {
                apply_decl(&mut s, "width", &if w.ends_with('%') { w.to_string() } else { format!("{w}px") }, &parent);
            }
        }
        if n.tag == "table" {
            if let Some(b) = n.attr("border") {
                if b != "0" {
                    s.border = Some((1.0, Color32::GRAY));
                }
            }
        }
        if n.attr("hidden").is_some() {
            s.display = Display::None;
        }
        // matching rules, sorted by specificity then order
        let mut matched: Vec<((u32, u32, u32), usize, &FlatRule)> = rules
            .iter()
            .filter_map(|r| css::selector_list_matches(dom, c, &r.selector).map(|sp| (sp, r.order, r)))
            .collect();
        matched.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
        let mut important = vec![];
        for (_, _, r) in &matched {
            for d in &r.decls {
                if d.important {
                    important.push(d.clone());
                } else {
                    apply_decl(&mut s, &d.prop, &d.value, &parent);
                }
            }
        }
        if let Some(st) = n.attr("style") {
            for d in css::parse_decls(st) {
                apply_decl(&mut s, &d.prop, &d.value, &parent);
            }
        }
        for d in important {
            apply_decl(&mut s, &d.prop, &d.value, &parent);
        }
        // Bootstrap-ish helpers so common class names look right without the framework file
        let classes = n.classes();
        if classes.contains(&"row") && s.display == Display::Block {
            s.display = Display::Flex;
            s.gap = s.gap.max(16.0);
        }
        if classes.iter().any(|c| c.starts_with("btn")) && matched.is_empty() {
            s.display = Display::InlineBlock;
            s.padding = [6.0, 12.0, 6.0, 12.0];
            s.radius = 6.0;
            s.bg = Some(if classes.contains(&"btn-primary") { Color32::from_rgb(13, 110, 253) } else { Color32::from_rgb(108, 117, 125) });
            s.color = Color32::WHITE;
            s.underline = false;
        }
        styles[c] = s;
        compute_rec(dom, c, rules, styles);
    }
}

/// Texture cache for images shown in the preview.
#[derive(Default)]
pub struct ImageCache {
    map: HashMap<PathBuf, Option<(egui::TextureHandle, Vec2)>>,
}

impl ImageCache {
    pub fn get(&mut self, ctx: &egui::Context, path: &Path) -> Option<(egui::TextureId, Vec2)> {
        if !self.map.contains_key(path) {
            let loaded = std::fs::read(path).ok().and_then(|bytes| image::load_from_memory(&bytes).ok()).map(|img| {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let ci = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                let tex = ctx.load_texture(path.to_string_lossy(), ci, egui::TextureOptions::LINEAR);
                (tex, Vec2::new(size[0] as f32, size[1] as f32))
            });
            self.map.insert(path.to_path_buf(), loaded);
        }
        self.map.get(path).and_then(|o| o.as_ref()).map(|(t, s)| (t.id(), *s))
    }
    pub fn clear(&mut self) {
        self.map.clear();
    }
}

pub struct Preview<'a> {
    pub dom: &'a Dom,
    pub styles: &'a [Style],
    pub base_dir: Option<PathBuf>,
    pub selected: Option<usize>,
    pub clicked: Option<usize>,
    pub hovered: Option<usize>,
    pub images: &'a mut ImageCache,
    pub zoom: f32,
    pub accent: Color32,
}

impl<'a> Preview<'a> {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let body = self.dom.find_tag("body");
        let html = self.dom.find_tag("html");
        // page background: body's, else html's, else white
        let bg = body
            .and_then(|b| self.styles[b].bg)
            .or_else(|| html.and_then(|h| self.styles[h].bg))
            .unwrap_or(Color32::WHITE);
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, bg);
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        match body {
            Some(b) => {
                let mut st = self.styles[b].clone();
                st.bg = None; // already painted
                self.block(ui, b, &st);
            }
            None => {
                // a fragment or a document without <body>
                let st = Style { display: Display::Block, ..Default::default() };
                self.children(ui, 0, &st);
            }
        }
        ui.add_space(24.0);
    }

    fn z(&self, v: f32) -> f32 {
        v * self.zoom
    }

    fn len_px(&self, l: Len, avail: f32) -> f32 {
        match l {
            Len::Px(p) => self.z(p),
            Len::Pct(p) => avail * p / 100.0,
            Len::Auto => 0.0,
        }
    }

    fn font(&self, s: &Style) -> FontId {
        let fam = if s.mono {
            FontFamily::Monospace
        } else if s.bold {
            fonts::bold()
        } else if s.italic {
            fonts::italic()
        } else if s.serif {
            fonts::serif()
        } else {
            FontFamily::Proportional
        };
        FontId::new(self.z(s.font_size).max(4.0), fam)
    }

    fn rich(&self, text: &str, s: &Style) -> RichText {
        let t = match s.upper {
            Some(true) => text.to_uppercase(),
            Some(false) => text.to_lowercase(),
            None => text.to_string(),
        };
        let mut r = RichText::new(t).font(self.font(s)).color(s.color);
        if s.underline {
            r = r.underline();
        }
        if s.strike {
            r = r.strikethrough();
        }
        if s.italic && s.bold {
            r = r.italics();
        }
        r
    }

    /// Interaction + outline for an element's rect.
    fn interact(&mut self, ui: &mut egui::Ui, idx: usize, rect: egui::Rect) {
        let id = ui.id().with(("pv", idx));
        let resp = ui.interact(rect, id, Sense::click());
        if resp.hovered() && self.hovered.is_none() {
            self.hovered = Some(idx);
        }
        if resp.clicked() && self.clicked.is_none() {
            self.clicked = Some(idx);
        }
    }

    fn outline(&self, ui: &egui::Ui, idx: usize, rect: egui::Rect) {
        let sel = self.selected == Some(idx);
        if !sel {
            return;
        }
        let p = ui.painter();
        p.rect_stroke(rect.expand(1.0), 0.0, Stroke::new(2.0, self.accent), egui::StrokeKind::Outside);
        p.rect_stroke(rect, 0.0, Stroke::new(1.0, Color32::from_white_alpha(200)), egui::StrokeKind::Inside);
        let label = self.dom.nodes[idx].label();
        let galley = p.layout_no_wrap(label, FontId::proportional(11.0), Color32::WHITE);
        let tag_rect = egui::Rect::from_min_size(rect.left_top() - Vec2::new(0.0, 16.0).min(Vec2::new(0.0, rect.top() - ui.clip_rect().top())), galley.size() + Vec2::new(8.0, 3.0));
        p.rect_filled(tag_rect, 2.0, self.accent);
        p.galley(tag_rect.min + Vec2::new(4.0, 1.0), galley, Color32::WHITE);
    }

    fn block(&mut self, ui: &mut egui::Ui, idx: usize, s: &Style) {
        if s.display == Display::None {
            return;
        }
        let avail = ui.available_width();
        let mt = self.len_px(s.margin[0], avail);
        let mb = self.len_px(s.margin[2], avail);
        let ml_auto = s.margin[3] == Len::Auto;
        let mr_auto = s.margin[1] == Len::Auto;
        let ml = self.len_px(s.margin[3], avail);
        let mr = self.len_px(s.margin[1], avail);
        if mt > 0.0 {
            ui.add_space(mt);
        }
        let mut w = avail - ml - mr;
        if let Some(width) = s.width {
            let ww = self.len_px(width, avail);
            if ww > 0.0 {
                w = w.min(ww);
            }
        }
        if let Some(mw) = s.max_width {
            let m = self.len_px(mw, avail);
            if m > 0.0 {
                w = w.min(m);
            }
        }
        w = w.max(10.0);
        let left = if ml_auto && mr_auto { ((avail - w) / 2.0).max(0.0) } else if ml_auto { (avail - w - mr).max(0.0) } else { ml };
        let pad = s.padding.map(|p| self.z(p));
        let border = s.border.map(|(bw, c)| (self.z(bw).max(1.0), c));
        let frame = Frame::NONE
            .fill(s.bg.unwrap_or(Color32::TRANSPARENT))
            .inner_margin(Margin {
                left: pad[3] as i8,
                right: pad[1] as i8,
                top: pad[0] as i8,
                bottom: pad[2] as i8,
            })
            .stroke(border.map(|(bw, c)| Stroke::new(bw, c)).unwrap_or(Stroke::NONE))
            .corner_radius(CornerRadius::same(self.z(s.radius).min(120.0) as u8))
            .shadow(if s.shadow { egui::epaint::Shadow { offset: [0, 3], blur: 10, spread: 0, color: Color32::from_black_alpha(40) } } else { egui::epaint::Shadow::NONE });
        let resp = ui.horizontal(|ui| {
            ui.add_space(left);
            ui.vertical(|ui| {
                let inner_w = (w - pad[1] - pad[3] - border.map(|b| b.0 * 2.0).unwrap_or(0.0)).max(4.0);
                ui.set_width(w);
                let r = frame.show(ui, |ui| {
                    ui.set_width(inner_w);
                    if let Some(h) = s.height {
                        ui.set_min_height(self.z(h));
                    }
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    match s.display {
                        Display::Flex if !s.flex_column => self.flex_row(ui, idx, s),
                        Display::Grid if s.grid_cols > 1 => self.flex_row(ui, idx, s),
                        Display::Table => self.table(ui, idx, s),
                        _ => self.children(ui, idx, s),
                    }
                });
                r.response.rect
            })
            .inner
        });
        let rect = resp.inner;
        self.interact(ui, idx, rect);
        self.outline(ui, idx, rect);
        if mb > 0.0 {
            ui.add_space(mb);
        }
    }

    fn element_children(&self, idx: usize) -> Vec<usize> {
        self.dom.nodes[idx]
            .children
            .iter()
            .copied()
            .filter(|&c| {
                let n = &self.dom.nodes[c];
                (n.is_element() && self.styles[c].display != Display::None) || (n.is_text() && !n.text.trim().is_empty())
            })
            .collect()
    }

    fn flex_row(&mut self, ui: &mut egui::Ui, idx: usize, s: &Style) {
        let kids = self.element_children(idx);
        if kids.is_empty() {
            return;
        }
        // all inline children: lay them out in a wrapping row
        if kids.iter().all(|&k| !self.dom.nodes[k].is_element() || matches!(self.styles[k].display, Display::Inline | Display::InlineBlock)) {
            self.children(ui, idx, s);
            return;
        }
        let cols = if s.grid_cols > 1 { s.grid_cols } else { kids.len() };
        let gap = self.z(s.gap);
        for chunk in kids.chunks(cols) {
            let total = ui.available_width();
            let n = cols as f32;
            let cw = ((total - gap * (n - 1.0)) / n).max(10.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                for (i, &k) in chunk.iter().enumerate() {
                    if i > 0 {
                        ui.add_space(gap);
                    }
                    ui.allocate_ui_with_layout(Vec2::new(cw, 0.0), egui::Layout::top_down(Align::LEFT), |ui| {
                        ui.set_width(cw);
                        if self.dom.nodes[k].is_element() {
                            let mut cs = self.styles[k].clone();
                            if matches!(cs.display, Display::Inline | Display::InlineBlock) {
                                cs.display = Display::Block;
                            }
                            self.block(ui, k, &cs);
                        } else {
                            let t = self.dom.nodes[k].text.trim().to_string();
                            ui.label(self.rich(&t, s));
                        }
                    });
                }
            });
            ui.add_space(gap);
        }
    }

    fn table(&mut self, ui: &mut egui::Ui, idx: usize, s: &Style) {
        // gather rows (through thead/tbody/tfoot)
        let mut rows = vec![];
        let mut caption = None;
        for &c in &self.dom.nodes[idx].children {
            let t = self.dom.nodes[c].tag.as_str();
            match t {
                "tr" => rows.push(c),
                "thead" | "tbody" | "tfoot" => {
                    for &r in &self.dom.nodes[c].children {
                        if self.dom.nodes[r].tag == "tr" {
                            rows.push(r);
                        }
                    }
                }
                "caption" => caption = Some(c),
                _ => {}
            }
        }
        if let Some(cap) = caption {
            let cs = self.styles[cap].clone();
            ui.vertical_centered(|ui| self.children(ui, cap, &cs));
        }
        let ncols = rows
            .iter()
            .map(|&r| self.dom.nodes[r].children.iter().filter(|&&c| matches!(self.dom.nodes[c].tag.as_str(), "td" | "th")).count())
            .max()
            .unwrap_or(1)
            .max(1);
        let bordered = s.border.is_some();
        let total = ui.available_width();
        let cw = (total / ncols as f32).max(20.0);
        for &r in &rows {
            let cells: Vec<usize> = self.dom.nodes[r].children.iter().copied().filter(|&c| matches!(self.dom.nodes[c].tag.as_str(), "td" | "th")).collect();
            let row_resp = ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                for &c in &cells {
                    let span: f32 = self.dom.nodes[c].attr("colspan").and_then(|v| v.parse().ok()).unwrap_or(1.0f32).max(1.0);
                    let w = cw * span;
                    let cs = self.styles[c].clone();
                    let resp = ui.allocate_ui_with_layout(Vec2::new(w, 0.0), egui::Layout::top_down(Align::LEFT), |ui| {
                        ui.set_width(w);
                        let fr = Frame::NONE
                            .fill(cs.bg.unwrap_or(Color32::TRANSPARENT))
                            .inner_margin(Margin::same(self.z(cs.padding[0].max(3.0)) as i8))
                            .stroke(if bordered { Stroke::new(1.0, Color32::from_gray(170)) } else { Stroke::NONE });
                        fr.show(ui, |ui| {
                            ui.set_width(w - 8.0);
                            ui.set_min_height(18.0);
                            let mut st = cs.clone();
                            if self.dom.nodes[c].tag == "th" {
                                st.bold = true;
                                st.align = Align::Center;
                            }
                            self.children(ui, c, &st);
                        })
                        .response
                        .rect
                    });
                    let rect = resp.inner;
                    self.interact(ui, c, rect);
                    self.outline(ui, c, rect);
                }
            });
            self.interact(ui, r, row_resp.response.rect);
        }
    }

    /// Lay out the children of `idx`: runs of inline content flow in a wrapping row; blocks stack.
    fn children(&mut self, ui: &mut egui::Ui, idx: usize, s: &Style) {
        let kids: Vec<usize> = self.dom.nodes[idx].children.clone();
        let mut run: Vec<usize> = vec![];
        let mut list_no = 0;
        for k in kids {
            let n = &self.dom.nodes[k];
            if n.tag == "#comment" {
                continue;
            }
            let ks = &self.styles[k];
            if n.is_element() && ks.display == Display::None {
                continue;
            }
            let is_blockish = n.is_element() && matches!(ks.display, Display::Block | Display::Flex | Display::Grid | Display::ListItem | Display::Table);
            if is_blockish {
                self.flush_run(ui, &run, s);
                run.clear();
                let ks = ks.clone();
                if ks.display == Display::ListItem {
                    list_no += 1;
                    self.list_item(ui, k, &ks, s.list_ordered, list_no);
                } else if n.tag == "hr" {
                    ui.add_space(self.z(8.0));
                    let r = ui.available_rect_before_wrap();
                    let y = r.top();
                    ui.painter().hline(r.left()..=r.right(), y, Stroke::new(1.0, Color32::from_gray(190)));
                    let rr = egui::Rect::from_min_max(egui::pos2(r.left(), y - 3.0), egui::pos2(r.right(), y + 3.0));
                    ui.allocate_rect(rr, Sense::hover());
                    self.interact(ui, k, rr);
                    self.outline(ui, k, rr);
                    ui.add_space(self.z(8.0));
                } else {
                    self.block(ui, k, &ks);
                }
            } else {
                run.push(k);
            }
        }
        self.flush_run(ui, &run, s);
    }

    fn list_item(&mut self, ui: &mut egui::Ui, k: usize, ks: &Style, ordered: bool, no: usize) {
        let bullet = if ordered { format!("{no}. ") } else { "•  ".to_string() };
        let resp = ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.label(self.rich(&bullet, ks));
            ui.vertical(|ui| {
                let mut b = ks.clone();
                b.display = Display::Block;
                b.margin = [Len::Px(0.0); 4];
                let w = ui.available_width();
                ui.set_width(w);
                self.children(ui, k, &b);
            });
        });
        let rect = resp.response.rect;
        self.interact(ui, k, rect);
        self.outline(ui, k, rect);
    }

    fn flush_run(&mut self, ui: &mut egui::Ui, run: &[usize], s: &Style) {
        if run.is_empty() {
            return;
        }
        // skip whitespace-only runs
        if run.iter().all(|&k| self.dom.nodes[k].is_text() && self.dom.nodes[k].text.trim().is_empty()) {
            return;
        }
        let layout = match s.align {
            Align::Center => egui::Layout::left_to_right(Align::Center).with_main_wrap(true).with_main_align(Align::Center).with_main_justify(false),
            Align::RIGHT => egui::Layout::right_to_left(Align::Center).with_main_wrap(true),
            _ => egui::Layout::left_to_right(Align::Center).with_main_wrap(true),
        };
        let line_h = self.z(s.font_size) * 1.35;
        let w = ui.available_width();
        ui.allocate_ui_with_layout(Vec2::new(w, 0.0), layout, |ui| {
            ui.set_width(w);
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.set_row_height(line_h);
            let items: Vec<usize> = if s.align == Align::RIGHT { run.iter().rev().copied().collect() } else { run.to_vec() };
            let n = items.len();
            for (i, k) in items.into_iter().enumerate() {
                self.inline(ui, k, i == 0, i + 1 == n);
            }
        });
    }

    fn inline(&mut self, ui: &mut egui::Ui, k: usize, first: bool, last: bool) {
        let n = &self.dom.nodes[k];
        let s = self.styles[k].clone();
        if n.is_text() {
            let text = if s.white_pre {
                n.text.clone()
            } else {
                let mut t = n.text.split_whitespace().collect::<Vec<_>>().join(" ");
                if n.text.starts_with(char::is_whitespace) && !first && !t.is_empty() {
                    t.insert(0, ' ');
                }
                if n.text.ends_with(char::is_whitespace) && !last && !t.is_empty() {
                    t.push(' ');
                }
                if t.is_empty() && !first && !last && !n.text.is_empty() {
                    t = " ".into();
                }
                t
            };
            if text.is_empty() {
                return;
            }
            // split into words so wrapping works inside a wrapping row
            let parent = n.parent.unwrap_or(0);
            let mut first_word = true;
            for word in split_keep_spaces(&text) {
                let r = ui.add(egui::Label::new(self.rich(word, &s)).sense(Sense::click()).selectable(false));
                if r.clicked() && self.clicked.is_none() {
                    self.clicked = Some(parent);
                }
                if first_word && r.hovered() && self.hovered.is_none() {
                    self.hovered = Some(parent);
                }
                first_word = false;
            }
            return;
        }
        if !n.is_element() || s.display == Display::None {
            return;
        }
        let tag = n.tag.clone();
        let start = ui.cursor().min;
        match tag.as_str() {
            "br" => {
                ui.end_row();
                ui.allocate_space(Vec2::new(0.0, self.z(s.font_size) * 1.3));
                ui.end_row();
                return;
            }
            "img" => self.image(ui, k),
            "input" | "button" | "select" | "textarea" | "progress" | "meter" => self.control(ui, k, &s),
            "video" | "audio" | "canvas" | "iframe" | "embed" | "object" | "svg" => {
                let wpx = n.attr("width").and_then(|v| v.parse::<f32>().ok()).unwrap_or(if tag == "audio" { 300.0 } else { 320.0 });
                let hpx = n.attr("height").and_then(|v| v.parse::<f32>().ok()).unwrap_or(if tag == "audio" { 40.0 } else { 180.0 });
                let size = Vec2::new(self.z(wpx).min(ui.available_width().max(40.0)), self.z(hpx));
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                ui.painter().rect_filled(rect, 4.0, Color32::from_gray(40));
                let icon = match tag.as_str() {
                    "video" => "▶  video",
                    "audio" => "🔊  audio",
                    "canvas" => "canvas",
                    "iframe" => "🗖  iframe",
                    _ => "plugin",
                };
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, icon, FontId::proportional(14.0), Color32::from_gray(200));
                self.interact(ui, k, rect);
                self.outline(ui, k, rect);
                return;
            }
            _ => {
                if s.display == Display::InlineBlock || s.bg.is_some() || s.padding.iter().any(|p| *p > 0.0) || s.border.is_some() {
                    let pad = s.padding.map(|p| self.z(p));
                    let frame = Frame::NONE
                        .fill(s.bg.unwrap_or(Color32::TRANSPARENT))
                        .inner_margin(Margin { left: pad[3] as i8, right: pad[1] as i8, top: pad[0] as i8, bottom: pad[2] as i8 })
                        .stroke(s.border.map(|(bw, c)| Stroke::new(bw, c)).unwrap_or(Stroke::NONE))
                        .corner_radius(CornerRadius::same(self.z(s.radius).min(100.0) as u8));
                    let ml = self.len_px(s.margin[3], 0.0);
                    let mr = self.len_px(s.margin[1], 0.0);
                    if ml > 0.0 {
                        ui.add_space(ml);
                    }
                    let r = frame.show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            let kids = self.dom.nodes[k].children.clone();
                            let nk = kids.len();
                            for (i, c) in kids.into_iter().enumerate() {
                                self.inline(ui, c, i == 0, i + 1 == nk);
                            }
                        });
                    });
                    if mr > 0.0 {
                        ui.add_space(mr);
                    }
                    let rect = r.response.rect;
                    self.interact(ui, k, rect);
                    self.outline(ui, k, rect);
                    return;
                }
                let kids = self.dom.nodes[k].children.clone();
                let nk = kids.len();
                let ml = self.len_px(s.margin[3], 0.0);
                if ml > 0.0 {
                    ui.add_space(ml);
                }
                for (i, c) in kids.into_iter().enumerate() {
                    self.inline(ui, c, first && i == 0, last && i + 1 == nk);
                }
                let mr = self.len_px(s.margin[1], 0.0);
                if mr > 0.0 {
                    ui.add_space(mr);
                }
                let end = ui.cursor().min;
                if end.y <= start.y + 2.0 && end.x > start.x {
                    let rect = egui::Rect::from_min_max(start, egui::pos2(end.x, start.y + self.z(s.font_size) * 1.3));
                    self.outline(ui, k, rect);
                }
                return;
            }
        }
    }

    fn image(&mut self, ui: &mut egui::Ui, k: usize) {
        let n = &self.dom.nodes[k];
        let src = n.attr("src").unwrap_or("").to_string();
        let alt = n.attr("alt").unwrap_or("").to_string();
        let aw = n.attr("width").and_then(|v| v.trim_end_matches("px").parse::<f32>().ok());
        let ah = n.attr("height").and_then(|v| v.trim_end_matches("px").parse::<f32>().ok());
        let mut tex = None;
        if !src.is_empty() && !src.starts_with("http") && !src.starts_with("data:") && !src.starts_with("//") {
            if let Some(base) = &self.base_dir {
                let p = base.join(src.split(['?', '#']).next().unwrap_or(""));
                tex = self.images.get(ui.ctx(), &p);
            }
        }
        let maxw = ui.available_width().max(40.0);
        let s = &self.styles[k];
        let css_w = s.width.map(|l| self.len_px(l, maxw));
        let (size, id) = match tex {
            Some((id, nat)) => {
                let mut w = css_w.or(aw.map(|a| self.z(a))).unwrap_or(self.z(nat.x));
                let mut h = ah.map(|a| self.z(a)).unwrap_or(w * nat.y / nat.x.max(1.0));
                if w > maxw {
                    h *= maxw / w;
                    w = maxw;
                }
                (Vec2::new(w, h), Some(id))
            }
            None => {
                let w = css_w.or(aw.map(|a| self.z(a))).unwrap_or(self.z(160.0)).min(maxw);
                let h = ah.map(|a| self.z(a)).unwrap_or(w * 0.6);
                (Vec2::new(w, h), None)
            }
        };
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        match id {
            Some(id) => {
                ui.painter().image(id, rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
            }
            None => {
                ui.painter().rect_filled(rect, 2.0, Color32::from_rgb(0xDD, 0xE3, 0xEA));
                ui.painter().rect_stroke(rect, 2.0, Stroke::new(1.0, Color32::from_rgb(0xB8, 0xC2, 0xCC)), egui::StrokeKind::Inside);
                let label = if alt.is_empty() { "🖼".to_string() } else { format!("🖼  {alt}") };
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label, FontId::proportional(13.0), Color32::from_rgb(0x55, 0x60, 0x6E));
            }
        }
        self.interact(ui, k, rect);
        self.outline(ui, k, rect);
    }

    fn control(&mut self, ui: &mut egui::Ui, k: usize, s: &Style) {
        let n = &self.dom.nodes[k];
        let ty = n.attr("type").unwrap_or("text").to_ascii_lowercase();
        let font = FontId::proportional(self.z(13.5));
        let (text, kind) = match n.tag.as_str() {
            "button" => (self.dom.text_of(k).trim().to_string(), "button"),
            "select" => {
                let first = self.dom.nodes[k].children.iter().find(|&&c| self.dom.nodes[c].tag == "option").map(|&c| self.dom.text_of(c)).unwrap_or_default();
                (format!("{}  ▼", first.trim()), "field")
            }
            "textarea" => (n.text.clone(), "area"),
            "progress" | "meter" => (String::new(), "bar"),
            _ => match ty.as_str() {
                "submit" | "button" | "reset" => (n.attr("value").unwrap_or(match ty.as_str() { "submit" => "Submit", "reset" => "Reset", _ => "" }).to_string(), "button"),
                "checkbox" => (if n.attr("checked").is_some() { "☑".into() } else { "☐".into() }, "check"),
                "radio" => (if n.attr("checked").is_some() { "●".into() } else { "○".into() }, "check"),
                "hidden" => return,
                "range" => (String::new(), "bar"),
                "color" => (String::new(), "color"),
                "image" => {
                    self.image(ui, k);
                    return;
                }
                _ => (n.attr("value").or(n.attr("placeholder")).unwrap_or("").to_string(), "field"),
            },
        };
        let placeholder = n.attr("value").is_none() && n.attr("placeholder").is_some();
        let rect = match kind {
            "check" => {
                let r = ui.add(egui::Label::new(RichText::new(text).font(FontId::proportional(self.z(16.0))).color(Color32::from_gray(60))).selectable(false));
                r.rect
            }
            "button" => {
                let bg = s.bg.unwrap_or(Color32::from_rgb(0xEF, 0xEF, 0xEF));
                let fg = if s.bg.is_some() { s.color } else { Color32::BLACK };
                let fr = Frame::NONE
                    .fill(bg)
                    .stroke(Stroke::new(1.0, Color32::from_gray(160)))
                    .corner_radius(CornerRadius::same(self.z(s.radius.max(3.0)) as u8))
                    .inner_margin(Margin::symmetric(self.z(10.0) as i8, self.z(4.0) as i8));
                fr.show(ui, |ui| {
                    ui.add(egui::Label::new(RichText::new(text).font(font.clone()).color(fg)).selectable(false));
                })
                .response
                .rect
            }
            "bar" => {
                let (r, _) = ui.allocate_exact_size(Vec2::new(self.z(140.0), self.z(10.0)), Sense::hover());
                ui.painter().rect_filled(r, 5.0, Color32::from_gray(210));
                let half = egui::Rect::from_min_max(r.min, egui::pos2(r.center().x, r.max.y));
                ui.painter().rect_filled(half, 5.0, Color32::from_rgb(0x2D, 0x7F, 0xF9));
                r
            }
            "color" => {
                let (r, _) = ui.allocate_exact_size(Vec2::new(self.z(44.0), self.z(22.0)), Sense::hover());
                ui.painter().rect_filled(r, 2.0, Color32::BLACK);
                r
            }
            _ => {
                let w = s.width.map(|l| self.len_px(l, ui.available_width())).unwrap_or(self.z(if kind == "area" { 220.0 } else { 170.0 }));
                let h = if kind == "area" { self.z(54.0) } else { self.z(24.0) };
                let (r, _) = ui.allocate_exact_size(Vec2::new(w.min(ui.available_width().max(40.0)), h), Sense::hover());
                ui.painter().rect_filled(r, 2.0, Color32::WHITE);
                ui.painter().rect_stroke(r, 2.0, Stroke::new(1.0, Color32::from_gray(150)), egui::StrokeKind::Inside);
                let col = if placeholder { Color32::from_gray(150) } else { Color32::from_gray(30) };
                ui.painter().text(r.left_top() + Vec2::new(5.0, 4.0), egui::Align2::LEFT_TOP, text, font, col);
                r
            }
        };
        ui.add_space(self.z(4.0));
        self.interact(ui, k, rect);
        self.outline(ui, k, rect);
    }
}

fn split_keep_spaces(t: &str) -> Vec<&str> {
    // split after each space so that words wrap individually
    let mut v = vec![];
    let mut start = 0;
    for (i, c) in t.char_indices() {
        if c == ' ' {
            v.push(&t[start..i + 1]);
            start = i + 1;
        }
    }
    if start < t.len() {
        v.push(&t[start..]);
    }
    v
}
