//! Preferences, sites, recent files and the person's own snippets, saved as JSON.
//! Portable mode: when a file named `portable.txt` sits next to the program (or the program's
//! name contains "portable"), everything is stored in a `data` folder beside it instead.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Site {
    pub name: String,
    pub root: PathBuf,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct UserSnippet {
    pub folder: String,
    pub name: String,
    pub description: String,
    pub before: String,
    pub after: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    /// Interface language: "auto", "en", "es" or the code of a language file.
    pub language: String,
    pub dark: bool,
    pub code_font_size: f32,
    pub ui_scale: f32,
    pub tab_size: usize,
    pub use_tabs: bool,
    pub word_wrap: bool,
    pub line_numbers: bool,
    /// Closing Tag Completion: 0 never, 1 after typing "</", 2 after the open tag's ">"
    /// (default 1).
    pub closing_tag_mode: u8,
    pub code_hints: bool,
    /// Auto Insert Quotes / Auto Insert Braces (on by default).
    pub auto_insert_quotes: bool,
    pub auto_insert_braces: bool,
    /// Expand abbreviations using the Tab key (on by default).
    pub expand_abbreviations: bool,
    /// Syntax Coloring view option (on by default).
    pub syntax_coloring: bool,
    /// Line Break Type: "crlf", "lf" or "cr" (default CRLF).
    pub line_break: String,
    /// CSS Use Tabs TRUE, CSS Indent Size 1, CSS Empty Line Between Styles FALSE.
    pub css_use_tabs: bool,
    pub css_indent_size: usize,
    pub css_empty_line: bool,
    pub highlight_matching_tags: bool,
    pub lint_on_save: bool,
    /// Split view: true = side by side (code | live), false = one above the other.
    pub split_vertical: bool,
    /// Split view: show the live view first (left / top) instead of the code.
    pub split_live_first: bool,
    /// "SplitViewSize": the live view's share of the split, "50%" or a size in "px".
    pub split_size: String,
    pub preview_zoom: f32,
    pub recent: Vec<PathBuf>,
    pub sites: Vec<Site>,
    pub current_site: Option<usize>,
    pub user_snippets: Vec<UserSnippet>,
    pub favorites: Vec<String>,
    pub show_panels: bool,
    pub show_properties: bool,
    pub panel_files: bool,
    pub panel_insert: bool,
    pub panel_css: bool,
    pub panel_dom: bool,
    pub panel_assets: bool,
    pub panel_snippets: bool,
    pub panel_history: bool,
    pub accent: [u8; 3],
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            language: "auto".into(),
            dark: true,
            code_font_size: 13.5,
            ui_scale: 1.0,
            tab_size: TAB_SIZE_DEFAULT,
            use_tabs: false,
            word_wrap: true,
            line_numbers: true,
            closing_tag_mode: CLOSING_TAG_MODE_DEFAULT,
            code_hints: true,
            auto_insert_quotes: true,
            auto_insert_braces: true,
            expand_abbreviations: true,
            syntax_coloring: true,
            line_break: if cfg!(windows) { "crlf".into() } else { "lf".into() },
            css_use_tabs: true,
            css_indent_size: CSS_INDENT_SIZE_DEFAULT,
            css_empty_line: false,
            highlight_matching_tags: true,
            lint_on_save: true,
            split_vertical: parse_orientation(SPLIT_ORIENTATION_DEFAULT).unwrap_or(false),
            split_live_first: !CODE_VIEW_PRIMARY_DEFAULT,
            split_size: SPLIT_VIEW_SIZE_DEFAULT.into(),
            preview_zoom: 0.9,
            recent: vec![],
            sites: vec![],
            current_site: None,
            user_snippets: vec![],
            favorites: vec![],
            show_panels: true,
            show_properties: true,
            panel_files: true,
            panel_insert: true,
            panel_css: true,
            panel_dom: true,
            panel_assets: true,
            panel_snippets: true,
            panel_history: true,
            accent: [0x2D, 0x7F, 0xF9],
        }
    }
}

/// "SplitViewOrientation" default when nothing is saved; only "vertical" or "horizontal".
pub const SPLIT_ORIENTATION_DEFAULT: &str = "horizontal";
/// "CodeViewPrimary" default FALSE / "WysiwygPrimary" TRUE: the visual view comes first.
pub const CODE_VIEW_PRIMARY_DEFAULT: bool = false;
/// "SplitViewSize" default, written back as "%f" followed by "%" or "px".
pub const SPLIT_VIEW_SIZE_DEFAULT: &str = "50%";

/// Only the two orientations are accepted.
pub fn parse_orientation(s: &str) -> Option<bool> {
    match s {
        "vertical" => Some(true),
        "horizontal" => Some(false),
        _ => None,
    }
}

/// The live view's size in points from a "SplitViewSize" value ("50%" or "420px").
pub fn split_size_px(value: &str, total: f32) -> f32 {
    let v = value.trim();
    let num = |s: &str| s.trim().parse::<f32>().ok();
    let px = if let Some(p) = v.strip_suffix('%') {
        num(p).map(|p| total * p / 100.0)
    } else if let Some(p) = v.strip_suffix("px") {
        num(p)
    } else {
        num(v)
    };
    px.unwrap_or(total * 0.5).clamp(0.0, total)
}

/// Format a share of the split as it is stored ("%f" then "%").
pub fn split_size_percent(px: f32, total: f32) -> String {
    format!("{:.6}%", if total > 0.0 { px / total * 100.0 } else { 50.0 })
}

/// "Tab Size" default (4).
pub const TAB_SIZE_DEFAULT: usize = 4;
/// Tab Size and Indent Size are clamped to at most 10.
pub const MAX_INDENT: usize = 10;
/// "CSS Indent Size" default (1).
pub const CSS_INDENT_SIZE_DEFAULT: usize = 1;
/// "Closing Tag Completion" default mode (1).
pub const CLOSING_TAG_MODE_DEFAULT: u8 = 1;
/// "Code Hints Delay" default in milliseconds
pub const CODE_HINTS_DELAY_MS: u64 = 0;
/// Recent File List entries are shown at most this many characters long
pub const RECENT_DISPLAY_LEN: usize = 30;

/// Shorten a path for the recent-files menu, keeping the file name.
pub fn abbreviate_path(p: &std::path::Path, max: usize) -> String {
    let full = p.to_string_lossy().to_string();
    if full.chars().count() <= max {
        return full;
    }
    let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    if name.chars().count() + 4 >= max {
        return name;
    }
    let keep = max - name.chars().count() - 4;
    let head: String = full.chars().take(keep).collect();
    format!("{head}...{}{name}", std::path::MAIN_SEPARATOR)
}

impl Settings {
    /// The line ending used when saving.
    pub fn eol(&self) -> &'static str {
        match self.line_break.as_str() {
            "crlf" => "\r\n",
            "cr" => "\r",
            _ => "\n",
        }
    }
    /// The indentation unit for CSS formatting.
    pub fn css_unit(&self) -> String {
        if self.css_use_tabs {
            "\t".repeat(self.css_indent_size.clamp(1, MAX_INDENT))
        } else {
            " ".repeat(self.css_indent_size.clamp(1, MAX_INDENT))
        }
    }
}

pub fn data_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let name = exe.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
            if dir.join("portable.txt").exists() || name.contains("portable") {
                return dir.join("data");
            }
        }
    }
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("ZahualliWebStudio")
}

pub fn is_portable() -> bool {
    data_dir().ends_with("data")
}

impl Settings {
    pub fn load() -> Settings {
        let p = data_dir().join("settings.json");
        std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }
    pub fn save(&self) {
        let dir = data_dir();
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(dir.join("settings.json"), s);
        }
    }
    pub fn add_recent(&mut self, p: PathBuf) {
        self.recent.retain(|r| r != &p);
        self.recent.insert(0, p);
        self.recent.truncate(12);
    }
    pub fn site_root(&self) -> Option<PathBuf> {
        self.current_site.and_then(|i| self.sites.get(i)).map(|s| s.root.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_size_rules() {
        assert_eq!(split_size_px("50%", 800.0), 400.0);
        assert_eq!(split_size_px("300px", 800.0), 300.0);
        assert_eq!(split_size_px("nonsense", 800.0), 400.0);
        assert_eq!(split_size_percent(200.0, 800.0), "25.000000%");
        assert_eq!(parse_orientation("vertical"), Some(true));
        assert_eq!(parse_orientation("diagonal"), None);
        assert!(!Settings::default().split_vertical);
        assert!(Settings::default().split_live_first);
    }
}
