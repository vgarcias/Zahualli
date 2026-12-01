//! Application state, actions and keyboard shortcuts.

use crate::data;
use crate::doc::{byte_to_char, char_to_byte, Document};
use crate::highlight::{Lang, Palette};
use crate::html::{build_open_tag, is_void, Dom};
use crate::preview::{ImageCache, Style};
use crate::settings::{Settings, Site};
use crate::tools::{self, ResultRow};
use egui::{Color32, Key, KeyboardShortcut, Modifiers};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ViewMode {
    Code,
    Split,
    Live,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TopPanel {
    Files,
    Assets,
    Snippets,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BottomPanel {
    Insert,
    Css,
    Dom,
    History,
}

#[derive(Default)]
pub struct FindBar {
    pub open: bool,
    pub replace_open: bool,
    pub query: String,
    pub replace: String,
    pub match_case: bool,
    pub whole_word: bool,
    pub regex: bool,
    pub hits: Vec<(usize, usize)>,
    pub current: Option<usize>,
    pub hits_for: u64,
    pub focus: bool,
}

#[derive(Default)]
pub struct FindDialog {
    pub open: bool,
    pub find: String,
    pub replace: String,
    pub scope: usize, // 0 current doc, 1 open docs, 2 site, 3 folder
    pub folder: Option<PathBuf>,
    pub match_case: bool,
    pub whole_word: bool,
    pub regex: bool,
}

#[derive(Default)]
pub struct HintState {
    pub open: bool,
    pub items: Vec<String>,
    pub selected: usize,
    pub prefix_start: usize, // byte position where the word being completed starts
    pub kind: u8,            // 0 tag, 1 attribute, 2 css property, 3 css value, 4 close tag
    pub pos: egui::Pos2,
}

pub struct Dialogs {
    pub new_doc: bool,
    pub new_doc_type: usize,
    pub new_doc_starter: usize,
    pub new_doc_tab: usize, // 0 new, 1 starter, 2 site templates
    pub new_doc_template: Option<PathBuf>,
    pub goto: bool,
    pub goto_text: String,
    pub prefs: bool,
    pub prefs_tab: usize,
    pub site: bool,
    pub site_edit: Option<usize>,
    pub site_name: String,
    pub site_root: String,
    pub manage_sites: bool,
    pub about: bool,
    pub shortcuts: bool,
    pub table: bool,
    pub table_rows: usize,
    pub table_cols: usize,
    pub table_width: String,
    pub table_border: usize,
    pub table_header: usize, // 0 none, 1 top row, 2 left col
    pub table_caption: String,
    pub quick_tag: bool,
    pub quick_tag_text: String,
    pub page_props: bool,
    pub pp_title: String,
    pub pp_bg: [u8; 3],
    pub pp_text: [u8; 3],
    pub pp_link: [u8; 3],
    pub pp_font: String,
    pub pp_size: String,
    pub pp_margin: String,
    pub save_template: bool,
    pub template_name: String,
    pub new_snippet: bool,
    pub snip_edit: Option<usize>,
    pub snip_name: String,
    pub snip_desc: String,
    pub snip_folder: String,
    pub snip_before: String,
    pub snip_after: String,
    pub snip_wrap: bool,
    pub confirm_close: Option<u64>,
    pub confirm_quit: bool,
    pub rename: Option<PathBuf>,
    pub rename_text: String,
    pub new_item: Option<(PathBuf, bool)>, // (folder, is_folder)
    pub new_item_text: String,
    pub delete_path: Option<PathBuf>,
    pub new_selector: bool,
    pub new_selector_text: String,
    pub new_media: bool,
    pub new_media_text: String,
    pub new_css_file: bool,
    pub new_css_name: String,
    pub link: bool,
    pub link_text: String,
}

impl Default for Dialogs {
    fn default() -> Self {
        Dialogs {
            new_doc: false,
            new_doc_type: 0,
            new_doc_starter: 0,
            new_doc_tab: 0,
            new_doc_template: None,
            goto: false,
            goto_text: String::new(),
            prefs: false,
            prefs_tab: 0,
            site: false,
            site_edit: None,
            site_name: String::new(),
            site_root: String::new(),
            manage_sites: false,
            about: false,
            shortcuts: false,
            table: false,
            table_rows: 3,
            table_cols: 3,
            table_width: "100%".into(),
            table_border: 1,
            table_header: 1,
            table_caption: String::new(),
            quick_tag: false,
            quick_tag_text: String::new(),
            page_props: false,
            pp_title: String::new(),
            pp_bg: [255, 255, 255],
            pp_text: [51, 51, 51],
            pp_link: [45, 127, 249],
            pp_font: "Segoe UI, Helvetica, Arial, sans-serif".into(),
            pp_size: "16px".into(),
            pp_margin: "0".into(),
            save_template: false,
            template_name: String::new(),
            new_snippet: false,
            snip_edit: None,
            snip_name: String::new(),
            snip_desc: String::new(),
            snip_folder: "My Snippets".into(),
            snip_before: String::new(),
            snip_after: String::new(),
            snip_wrap: false,
            confirm_close: None,
            confirm_quit: false,
            rename: None,
            rename_text: String::new(),
            new_item: None,
            new_item_text: String::new(),
            delete_path: None,
            new_selector: false,
            new_selector_text: String::new(),
            new_media: false,
            new_media_text: String::new(),
            new_css_file: false,
            new_css_name: "styles.css".into(),
            link: false,
            link_text: String::new(),
        }
    }
}

pub struct CssDesigner {
    pub source: usize,
    pub media: Option<String>, // None = global
    pub selector: Option<usize>,
    pub show_set: bool,
    pub filter: String,
    pub add_prop: String,
    pub add_value: String,
}

pub struct App {
    pub settings: Settings,
    pub docs: Vec<Document>,
    pub active: Option<usize>,
    pub next_id: u64,
    pub untitled: usize,
    pub view: ViewMode,
    pub preview_width: Option<f32>,
    pub images: ImageCache,
    pub css_files: HashMap<PathBuf, (SystemTime, String)>,
    pub style_cache: Option<(u64, f32, std::rc::Rc<Vec<Style>>)>,
    pub top_panel: TopPanel,
    pub bottom_panel: BottomPanel,
    pub expanded: HashSet<PathBuf>,
    pub selected_file: Option<PathBuf>,
    pub insert_cat: usize,
    pub insert_filter: String,
    pub css: CssDesigner,
    pub snip_filter: String,
    pub snip_selected: Option<(bool, usize)>, // (user?, index)
    pub assets: Option<(PathBuf, tools::Assets)>,
    pub asset_tab: usize,
    pub find: FindBar,
    pub find_dialog: FindDialog,
    pub results: Vec<ResultRow>,
    pub results_title: String,
    pub results_open: bool,
    pub dialogs: Dialogs,
    pub hint: HintState,
    pub toasts: Vec<(String, Instant)>,
    pub screenshot: Option<PathBuf>,
    pub frame: u64,
    pub shot_requested: bool,
    pub hl_cache: std::cell::RefCell<HashMap<u64, (u64, egui::text::LayoutJob)>>,
    pub editor_has_focus: bool,
    pub focus_editor: bool,
    pub hovered_node: Option<usize>,
    pub quit_ok: bool,
    pub prop_attr_name: String,
    pub prop_attr_value: String,
    pub add_lang: bool,
    pub add_lang_name: String,
    pub add_lang_code: String,
}

pub fn app_icon() -> egui::IconData {
    app_icon_sized(64)
}

/// The app icon at any size: a rounded square with a "Z", drawn in code.
pub fn app_icon_sized(n: usize) -> egui::IconData {
    let k = n as f32 / 64.0;
    let mut rgba = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            // work in 64-unit coordinates so the drawing scales to any size
            let (fx, fy) = (x as f32 / k, y as f32 / k);
            let r = 12.0;
            let inside = {
                let cx = fx.clamp(r, 63.0 - r);
                let cy = fy.clamp(r, 63.0 - r);
                (fx - cx).powi(2) + (fy - cy).powi(2) <= r * r
            };
            let i = (y * n + x) * 4;
            if inside {
                let t = fy / 64.0;
                rgba[i] = (0x2D as f32 * (1.0 - t) + 0x6A as f32 * t) as u8;
                rgba[i + 1] = (0x7F as f32 * (1.0 - t) + 0x3C as f32 * t) as u8;
                rgba[i + 2] = (0xF9 as f32 * (1.0 - t) + 0xE8 as f32 * t) as u8;
                rgba[i + 3] = 255;
                let top = (16.0..=21.9).contains(&fy) && (16.0..=48.9).contains(&fx);
                let bottom = (43.0..=48.9).contains(&fy) && (16.0..=48.9).contains(&fx);
                let diag = (20.0..=44.9).contains(&fy) && (16.0..=48.9).contains(&fx) && {
                    let ex = 48.0 - (fy - 16.0);
                    (fx - ex).abs() < 4.0
                };
                if top || bottom || diag {
                    rgba[i] = 255;
                    rgba[i + 1] = 255;
                    rgba[i + 2] = 255;
                }
            }
        }
    }
    egui::IconData { rgba, width: n as u32, height: n as u32 }
}

pub fn civil_date() -> String {
    let secs = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let days = secs.div_euclid(86400);
    // Howard Hinnant's civil_from_days
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    format!("{} {}, {}", MONTHS[(m - 1) as usize], d, y)
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, screenshot: Option<PathBuf>, files: Vec<PathBuf>) -> Self {
        crate::fonts::install(&cc.egui_ctx);
        let mut settings = if screenshot.is_some() { Settings::default() } else { Settings::load() };
        if screenshot.is_some() {
            settings.dark = true;
        }
        crate::i18n::set_language(&settings.language);
        let mut app = App {
            settings,
            docs: vec![],
            active: None,
            next_id: 1,
            untitled: 0,
            view: ViewMode::Split,
            preview_width: None,
            images: ImageCache::default(),
            css_files: HashMap::new(),
            style_cache: None,
            top_panel: TopPanel::Files,
            bottom_panel: BottomPanel::Insert,
            expanded: HashSet::new(),
            selected_file: None,
            insert_cat: 0,
            insert_filter: String::new(),
            css: CssDesigner { source: 0, media: None, selector: None, show_set: true, filter: String::new(), add_prop: String::new(), add_value: String::new() },
            snip_filter: String::new(),
            snip_selected: None,
            assets: None,
            asset_tab: 0,
            find: FindBar::default(),
            find_dialog: FindDialog::default(),
            results: vec![],
            results_title: String::new(),
            results_open: false,
            dialogs: Dialogs::default(),
            hint: HintState::default(),
            toasts: vec![],
            screenshot,
            frame: 0,
            shot_requested: false,
            hl_cache: Default::default(),
            editor_has_focus: false,
            focus_editor: false,
            hovered_node: None,
            quit_ok: false,
            prop_attr_name: String::new(),
            prop_attr_value: String::new(),
            add_lang: false,
            add_lang_name: String::new(),
            add_lang_code: String::new(),
        };
        app.apply_theme(&cc.egui_ctx);
        for f in files {
            app.open_path(&f);
        }
        if app.screenshot.is_some() {
            // Show the editor working on a sample page: code, live view and panels.
            let text = data::sample_page("Studio Landing Page");
            app.untitled += 1;
            let mut d = Document::new(app.next_id, "index.html".into(), "html", text);
            app.next_id += 1;
            let h1 = d.dom.find_tag("h1");
            d.selected_node = h1;
            if let Some(h) = h1 {
                let n = &d.dom.nodes[h];
                let (a, b) = (n.start, n.open_end);
                d.pending_select = Some((a, b));
            }
            app.docs.push(d);
            app.active = Some(0);
            app.bottom_panel = BottomPanel::Css;
            app.view = ViewMode::Split;
        }
        app
    }

    pub fn accent(&self) -> Color32 {
        let a = self.settings.accent;
        Color32::from_rgb(a[0], a[1], a[2])
    }

    pub fn palette(&self) -> Palette {
        if self.settings.dark {
            Palette::dark()
        } else {
            Palette::light()
        }
    }

    pub fn apply_theme(&self, ctx: &egui::Context) {
        let accent = self.accent();
        let mut v = if self.settings.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        if self.settings.dark {
            v.panel_fill = Color32::from_rgb(0x23, 0x26, 0x2B);
            v.window_fill = Color32::from_rgb(0x26, 0x29, 0x2F);
            v.extreme_bg_color = Color32::from_rgb(0x1A, 0x1C, 0x20);
            v.faint_bg_color = Color32::from_rgb(0x2A, 0x2D, 0x33);
            v.widgets.noninteractive.bg_fill = Color32::from_rgb(0x23, 0x26, 0x2B);
            v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(0x34, 0x38, 0x40));
            v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(0xC9, 0xCD, 0xD4));
            v.widgets.inactive.bg_fill = Color32::from_rgb(0x30, 0x34, 0x3B);
            v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0x2C, 0x30, 0x36);
            v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(0xD7, 0xDA, 0xE0));
            v.widgets.hovered.bg_fill = Color32::from_rgb(0x3A, 0x3F, 0x48);
            v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x3A, 0x3F, 0x48);
            v.widgets.active.bg_fill = accent;
            v.widgets.active.weak_bg_fill = accent;
            v.window_stroke = egui::Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3E, 0x46));
        } else {
            v.panel_fill = Color32::from_rgb(0xF3, 0xF5, 0xF8);
            v.window_fill = Color32::WHITE;
            v.extreme_bg_color = Color32::WHITE;
            v.faint_bg_color = Color32::from_rgb(0xEC, 0xEF, 0xF3);
            v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0xE6, 0xE9, 0xEE);
            v.widgets.inactive.bg_fill = Color32::from_rgb(0xE6, 0xE9, 0xEE);
            v.widgets.active.bg_fill = accent;
        }
        v.selection.bg_fill = accent.gamma_multiply(0.55);
        v.selection.stroke = egui::Stroke::new(1.0, Color32::WHITE);
        v.hyperlink_color = accent;
        let r = egui::CornerRadius::same(5);
        v.widgets.noninteractive.corner_radius = r;
        v.widgets.inactive.corner_radius = r;
        v.widgets.hovered.corner_radius = r;
        v.widgets.active.corner_radius = r;
        v.widgets.open.corner_radius = r;
        v.window_corner_radius = egui::CornerRadius::same(10);
        v.menu_corner_radius = egui::CornerRadius::same(8);
        ctx.set_visuals(v);
        ctx.style_mut(|s| {
            s.spacing.item_spacing = egui::vec2(6.0, 5.0);
            s.spacing.button_padding = egui::vec2(8.0, 3.0);
            s.spacing.menu_margin = egui::Margin::same(6);
            s.spacing.interact_size.y = 22.0;
            s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(13.5));
            s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(13.5));
            s.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(11.0));
            s.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(19.0));
        });
        ctx.set_zoom_factor(self.settings.ui_scale);
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toasts.push((msg.into(), Instant::now()));
    }

    pub fn doc(&self) -> Option<&Document> {
        self.active.and_then(|i| self.docs.get(i))
    }

    pub fn doc_mut(&mut self) -> Option<&mut Document> {
        match self.active {
            Some(i) => self.docs.get_mut(i),
            None => None,
        }
    }

    pub fn site_root(&self) -> Option<PathBuf> {
        self.settings.site_root().or_else(|| self.doc().and_then(|d| d.dir()))
    }

    // ---------- documents ----------

    pub fn new_document(&mut self, ext: &str, text: Option<String>) {
        self.untitled += 1;
        let name = format!("Untitled-{}", self.untitled);
        let text = text.unwrap_or_else(|| data::blank_document(ext, crate::i18n::tr("Untitled Document")));
        let mut d = Document::new(self.next_id, name, ext, text.clone());
        d.saved_text = String::new();
        // put the cursor inside <body>
        if let Some(p) = text.find("<body>") {
            let c = byte_to_char(&text, p + 7);
            d.cursor = c;
            d.sel_start = c;
            d.pending_select = Some((p + 7, p + 7));
        }
        self.next_id += 1;
        self.docs.push(d);
        self.active = Some(self.docs.len() - 1);
        if ext != "html" && ext != "htm" && ext != "php" && ext != "dwt" {
            self.view = ViewMode::Code;
        } else if self.view == ViewMode::Code {
            self.view = ViewMode::Split;
        }
        self.focus_editor = true;
    }

    pub fn open_path(&mut self, p: &Path) {
        if let Some(i) = self.docs.iter().position(|d| d.path.as_deref() == Some(p)) {
            self.active = Some(i);
            return;
        }
        match Document::open(self.next_id, p) {
            Ok(d) => {
                self.next_id += 1;
                let markup = d.is_markup();
                self.docs.push(d);
                self.active = Some(self.docs.len() - 1);
                self.settings.add_recent(p.to_path_buf());
                self.settings.save();
                if !markup {
                    if self.view == ViewMode::Live {
                        self.view = ViewMode::Code;
                    }
                }
                self.focus_editor = true;
            }
            Err(e) => self.toast(crate::i18n::trf("Couldn't open {file}: {e}", &[("file", (p.display()).to_string()), ("e", (e).to_string())])),
        }
    }

    pub fn open_dialog(&mut self) {
        let mut dlg = rfd::FileDialog::new()
            .add_filter("Web files", &["html", "htm", "css", "js", "php", "json", "xml", "svg", "less", "scss", "sass", "dwt", "txt", "md"])
            .add_filter("All files", &["*"]);
        if let Some(r) = self.site_root() {
            dlg = dlg.set_directory(r);
        }
        if let Some(files) = dlg.pick_files() {
            for f in files {
                self.open_path(&f);
            }
        }
    }

    pub fn save_active(&mut self) -> bool {
        let Some(i) = self.active else { return false };
        self.save_doc(i, false)
    }

    pub fn save_doc(&mut self, i: usize, save_as: bool) -> bool {
        let needs_path = self.docs[i].path.is_none() || save_as;
        if needs_path {
            let d = &self.docs[i];
            let ext = d.ext();
            let mut dlg = rfd::FileDialog::new().set_file_name(if d.path.is_none() { format!("{}.{}", d.title().to_lowercase().replace(' ', "-"), ext) } else { d.title() });
            if let Some(r) = d.dir().or_else(|| self.site_root()) {
                dlg = dlg.set_directory(r);
            }
            match dlg.save_file() {
                Some(p) => {
                    let ext2 = p.extension().and_then(|e| e.to_str()).unwrap_or(&ext).to_string();
                    let d = &mut self.docs[i];
                    d.path = Some(p.clone());
                    d.lang = Lang::from_ext(&ext2);
                    self.settings.add_recent(p);
                }
                None => return false,
            }
        }
        let lint = self.settings.lint_on_save;
        let eol = self.settings.eol();
        let d = &mut self.docs[i];
        match d.save(eol) {
            Ok(()) => {
                let title = d.title();
                let is_markup = d.is_markup();
                let text = d.text.clone();
                let path = d.path.clone();
                self.css_files.clear();
                self.toast(crate::i18n::trf("Saved {title}", &[("title", (title).to_string())]));
                if lint && is_markup {
                    let rows = tools::validate(&text, path.as_deref());
                    let errors = rows.iter().filter(|r| r.kind == "error").count();
                    if errors > 0 {
                        self.results = rows;
                        self.results_title = format!("Linting: {errors} problem(s) in {title}");
                        self.results_open = true;
                    }
                }
                if self.docs[i].is_template {
                    if let (Some(root), Some(p)) = (self.site_root(), self.docs[i].path.clone()) {
                        let rows = tools::update_pages_from_template(&root, &p);
                        if rows.iter().any(|r| r.message.starts_with("Updated")) {
                            self.results = rows;
                            self.results_title = "Template: pages updated".into();
                            self.results_open = true;
                            self.reload_unmodified();
                        }
                    }
                }
                self.settings.save();
                true
            }
            Err(e) => {
                self.toast(crate::i18n::trf("Couldn't save: {e}", &[("e", (e).to_string())]));
                false
            }
        }
    }

    pub fn save_all(&mut self) {
        for i in 0..self.docs.len() {
            if self.docs[i].modified() || self.docs[i].path.is_none() {
                self.save_doc(i, false);
            }
        }
    }

    pub fn reload_unmodified(&mut self) {
        for d in &mut self.docs {
            if !d.modified() {
                if let Some(p) = &d.path {
                    if let Ok(t) = std::fs::read_to_string(p) {
                        let t = t.replace("\r\n", "\n");
                        if t != d.text {
                            d.text = t.clone();
                            d.saved_text = t;
                            d.refresh_dom();
                        }
                    }
                }
            }
        }
    }

    pub fn request_close(&mut self, i: usize) {
        if i >= self.docs.len() {
            return;
        }
        if self.docs[i].modified() && !self.docs[i].text.trim().is_empty() {
            self.dialogs.confirm_close = Some(self.docs[i].id);
        } else {
            self.close_doc(i);
        }
    }

    pub fn close_doc(&mut self, i: usize) {
        if i >= self.docs.len() {
            return;
        }
        let id = self.docs[i].id;
        self.docs.remove(i);
        self.hl_cache.borrow_mut().remove(&id);
        self.active = if self.docs.is_empty() { None } else { Some(i.min(self.docs.len() - 1)) };
    }

    pub fn revert(&mut self) {
        if let Some(d) = self.doc_mut() {
            if let Some(p) = d.path.clone() {
                if let Ok(t) = std::fs::read_to_string(&p) {
                    let t = t.replace("\r\n", "\n");
                    d.set_text("Revert", t.clone());
                    d.saved_text = t;
                }
            }
        }
    }

    // ---------- editing ----------

    /// Insert code at the cursor. `|` marks where the cursor ends; `{sel}` takes the selection.
    pub fn insert_code(&mut self, template: &str, label: &str) {
        if self.active.is_none() {
            self.new_document("html", None);
        }
        let live_only = self.view == ViewMode::Live;
        let tab = self.indent_unit();
        let Some(d) = self.doc_mut() else { return };
        let (mut a, mut b) = d.selection_bytes();
        // In live view, insert after the selected element.
        if live_only {
            if let Some(n) = d.selected_node.and_then(|n| d.dom.nodes.get(n)) {
                a = n.end;
                b = n.end;
            } else if let Some(body) = d.dom.find_tag("body") {
                a = d.dom.nodes[body].close_start;
                b = a;
            }
        }
        let sel = d.text[a..b].to_string();
        let mut code = template.replace("{sel}", &sel).replace("{date}", &civil_date());
        let _ = tab;
        // indentation of the current line for multi-line inserts
        let line_start = d.text[..a].rfind('\n').map(|p| p + 1).unwrap_or(0);
        let indent: String = d.text[line_start..a].chars().take_while(|c| *c == ' ' || *c == '\t').collect();
        if code.contains('\n') && !indent.is_empty() {
            code = code.replace('\n', &format!("\n{indent}"));
        }
        let cursor_off = code.find('|');
        let code = code.replacen('|', "", 1);
        let cur = cursor_off.map(|o| a + o).unwrap_or(a + code.len());
        d.replace_range(label, a, b, &code, Some(cur));
        d.scroll_to_cursor = true;
        self.focus_editor = !live_only;
    }

    pub fn wrap_selection(&mut self, open: &str, close: &str, label: &str) {
        let Some(d) = self.doc_mut() else { return };
        let (a, b) = d.selection_bytes();
        let sel = d.text[a..b].to_string();
        let new = format!("{open}{sel}{close}");
        let cur = if sel.is_empty() { a + open.len() } else { a + new.len() };
        d.replace_range(label, a, b, &new, Some(cur));
        if !sel.is_empty() {
            d.pending_select = Some((a, a + new.len()));
        }
        self.focus_editor = true;
    }

    pub fn indent_unit(&self) -> String {
        if self.settings.use_tabs {
            "\t".into()
        } else {
            " ".repeat(self.settings.tab_size.clamp(1, crate::settings::MAX_INDENT))
        }
    }

    /// Element the commands act on: the one selected in live view / DOM, or the one at the cursor.
    pub fn current_element(&self) -> Option<usize> {
        let d = self.doc()?;
        if let Some(s) = d.selected_node {
            if s < d.dom.nodes.len() && d.dom.nodes[s].is_element() {
                return Some(s);
            }
        }
        let b = char_to_byte(&d.text, d.cursor);
        d.dom.element_at(b)
    }

    pub fn select_node(&mut self, idx: usize) {
        if let Some(d) = self.doc_mut() {
            if idx < d.dom.nodes.len() {
                d.selected_node = Some(idx);
                let n = &d.dom.nodes[idx];
                d.pending_select = Some((n.start, n.end));
                d.scroll_to_cursor = true;
            }
        }
    }

    /// Change an element's tag (e.g. p → h1), keeping attributes and content.
    pub fn retag(&mut self, idx: usize, new_tag: &str) {
        let Some(d) = self.doc_mut() else { return };
        let n = d.dom.nodes[idx].clone();
        let mut t = d.text.clone();
        if n.close_start < n.end && t[n.close_start..n.end].starts_with("</") {
            t.replace_range(n.close_start..n.end, &format!("</{new_tag}>"));
        }
        t.replace_range(n.start..n.open_end, &build_open_tag(new_tag, &n.attrs, false));
        d.set_text("Format", t);
        d.selected_node = d.dom.element_at(n.start + 1);
    }

    /// Apply a block format (p, h1..h6, pre) to the element at the cursor or wrap the selection.
    pub fn apply_format(&mut self, tag: &str) {
        let Some(d) = self.doc() else { return };
        let (a, b) = d.selection_bytes();
        let target = self.current_element().and_then(|e| {
            let dom = &self.doc()?.dom;
            dom.path(e).into_iter().rev().find(|&x| matches!(dom.nodes[x].tag.as_str(), "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "pre" | "div" | "li"))
        });
        match target {
            Some(t) if a == b || self.doc().map(|d| d.dom.nodes[t].start <= a && b <= d.dom.nodes[t].end).unwrap_or(false) => {
                if self.doc().map(|d| matches!(d.dom.nodes[t].tag.as_str(), "div" | "li")).unwrap_or(false) {
                    self.wrap_selection(&format!("<{tag}>"), &format!("</{tag}>"), "Format");
                } else {
                    self.retag(t, tag);
                }
            }
            _ => self.wrap_selection(&format!("<{tag}>"), &format!("</{tag}>"), "Format"),
        }
    }

    pub fn set_attribute(&mut self, idx: usize, name: &str, value: Option<&str>) {
        let Some(d) = self.doc_mut() else { return };
        let Some(n) = d.dom.nodes.get(idx).cloned() else { return };
        if !n.is_element() {
            return;
        }
        let mut attrs = n.attrs.clone();
        match value {
            Some(v) => {
                if let Some(a) = attrs.iter_mut().find(|(k, _)| k == name) {
                    if a.1 == v {
                        return;
                    }
                    a.1 = v.to_string();
                } else {
                    attrs.push((name.to_string(), v.to_string()));
                }
            }
            None => {
                if !attrs.iter().any(|(k, _)| k == name) {
                    return;
                }
                attrs.retain(|(k, _)| k != name);
            }
        }
        let self_closing = d.text[n.start..n.open_end].trim_end().ends_with("/>");
        let tag = build_open_tag(&n.tag, &attrs, self_closing);
        let mut t = d.text.clone();
        t.replace_range(n.start..n.open_end, &tag);
        let before = std::mem::take(&mut d.text);
        d.checkpoint("Properties", &before, d.cursor);
        d.text = t;
        d.refresh_dom();
        d.selected_node = Some(idx.min(d.dom.nodes.len().saturating_sub(1)));
    }

    pub fn delete_element(&mut self, idx: usize) {
        let Some(d) = self.doc_mut() else { return };
        let n = d.dom.nodes[idx].clone();
        d.replace_range("Delete Tag", n.start, n.end, "", None);
        d.selected_node = None;
    }

    pub fn remove_tag_keep_content(&mut self, idx: usize) {
        let Some(d) = self.doc_mut() else { return };
        let n = d.dom.nodes[idx].clone();
        let inner = d.text[n.open_end..n.close_start.max(n.open_end)].to_string();
        d.replace_range("Remove Tag", n.start, n.end, &inner, None);
        d.selected_node = None;
    }

    pub fn duplicate_element(&mut self, idx: usize) {
        let Some(d) = self.doc_mut() else { return };
        let n = d.dom.nodes[idx].clone();
        let code = d.text[n.start..n.end].to_string();
        let line_start = d.text[..n.start].rfind('\n').map(|p| p + 1).unwrap_or(0);
        let indent: String = d.text[line_start..n.start].chars().take_while(|c| c.is_whitespace()).collect();
        d.replace_range("Duplicate Tag", n.end, n.end, &format!("\n{indent}{code}"), None);
    }

    pub fn select_parent_tag(&mut self) {
        let Some(cur) = self.current_element() else { return };
        let Some(d) = self.doc() else { return };
        let (a, b) = d.selection_bytes();
        let n = &d.dom.nodes[cur];
        // if the element is already fully selected, go to its parent
        let target = if a <= n.start && b >= n.end {
            d.dom.path(cur).into_iter().rev().nth(1)
        } else {
            Some(cur)
        };
        if let Some(t) = target {
            self.select_node(t);
            self.focus_editor = true;
        }
    }

    pub fn select_child_tag(&mut self) {
        let Some(cur) = self.current_element() else { return };
        let Some(d) = self.doc() else { return };
        let child = d.dom.nodes[cur].children.iter().copied().find(|&c| d.dom.nodes[c].is_element());
        if let Some(c) = child {
            self.select_node(c);
            self.focus_editor = true;
        }
    }

    pub fn balance_braces(&mut self) {
        let Some(d) = self.doc_mut() else { return };
        let (a, b) = d.selection_bytes();
        let bytes = d.text.as_bytes();
        let pairs = [(b'(', b')'), (b'{', b'}'), (b'[', b']')];
        let mut i = a;
        let mut depth: [i32; 3] = [0; 3];
        while i > 0 {
            i -= 1;
            for (k, (o, c)) in pairs.iter().enumerate() {
                if bytes[i] == *c {
                    depth[k] += 1;
                } else if bytes[i] == *o {
                    if depth[k] == 0 {
                        // find matching close after b
                        let mut j = b;
                        let mut dd = 0;
                        while j < bytes.len() {
                            if bytes[j] == *o {
                                dd += 1;
                            } else if bytes[j] == *c {
                                if dd == 0 {
                                    d.pending_select = Some((i, j + 1));
                                    return;
                                }
                                dd -= 1;
                            }
                            j += 1;
                        }
                        return;
                    }
                    depth[k] -= 1;
                }
            }
        }
    }

    pub fn toggle_comment(&mut self) {
        let Some(d) = self.doc() else { return };
        let (a, b) = d.selection_bytes();
        let lang = d.lang;
        let in_style = d.is_markup() && {
            let dom = &d.dom;
            dom.element_at(a).map(|e| matches!(dom.nodes[e].tag.as_str(), "style" | "script")).unwrap_or(false)
        };
        let (open, close) = match lang {
            Lang::Css => ("/* ", " */"),
            Lang::Js | Lang::Json => ("// ", ""),
            _ if in_style => ("/* ", " */"),
            _ => ("<!-- ", " -->"),
        };
        let sel = d.text[a..b].to_string();
        if sel.starts_with(open.trim()) && sel.trim_end().ends_with(close.trim()) && !close.is_empty() {
            let inner = sel.trim_start_matches(open).trim_start_matches(open.trim());
            let inner = inner.trim_end().trim_end_matches(close.trim()).trim_end_matches(close).to_string();
            let d = self.doc_mut().unwrap();
            d.replace_range("Comment", a, b, &inner, None);
            d.pending_select = Some((a, a + inner.len()));
            return;
        }
        if close.is_empty() {
            // line comments
            let ls = d.text[..a].rfind('\n').map(|p| p + 1).unwrap_or(0);
            let le = d.text[b..].find('\n').map(|p| b + p).unwrap_or(d.text.len());
            let block = d.text[ls..le].to_string();
            let all = block.lines().all(|l| l.trim_start().starts_with("//"));
            let new: Vec<String> = block
                .lines()
                .map(|l| if all { l.replacen("// ", "", 1).replacen("//", "", 1) } else { format!("// {l}") })
                .collect();
            let new = new.join("\n");
            let d = self.doc_mut().unwrap();
            d.replace_range("Comment", ls, le, &new, None);
            d.pending_select = Some((ls, ls + new.len()));
            return;
        }
        self.wrap_selection(open, close, "Comment");
    }

    pub fn indent_lines(&mut self, outdent: bool) {
        let unit = self.indent_unit();
        let Some(d) = self.doc_mut() else { return };
        let (a, b) = d.selection_bytes();
        let ls = d.text[..a].rfind('\n').map(|p| p + 1).unwrap_or(0);
        let le = if b > a && d.text[..b].ends_with('\n') { b - 1 } else { d.text[b..].find('\n').map(|p| b + p).unwrap_or(d.text.len()) };
        let block = d.text[ls..le].to_string();
        let new: Vec<String> = block
            .split('\n')
            .map(|l| {
                if outdent {
                    if let Some(s) = l.strip_prefix(&unit) {
                        s.to_string()
                    } else if let Some(s) = l.strip_prefix('\t') {
                        s.to_string()
                    } else {
                        l.trim_start_matches(' ').to_string()
                    }
                } else if l.is_empty() {
                    l.to_string()
                } else {
                    format!("{unit}{l}")
                }
            })
            .collect();
        let new = new.join("\n");
        d.replace_range(if outdent { "Outdent" } else { "Indent" }, ls, le, &new, None);
        d.pending_select = Some((ls, ls + new.len()));
    }

    pub fn change_case(&mut self, upper: bool) {
        let Some(d) = self.doc_mut() else { return };
        let (a, b) = d.selection_bytes();
        if a == b {
            return;
        }
        let s = d.text[a..b].to_string();
        let new = if upper { s.to_uppercase() } else { s.to_lowercase() };
        d.replace_range("Change Case", a, b, &new, None);
        d.pending_select = Some((a, a + new.len()));
    }

    pub fn duplicate_line(&mut self) {
        let Some(d) = self.doc_mut() else { return };
        let (a, b) = d.selection_bytes();
        if a != b {
            let s = d.text[a..b].to_string();
            d.replace_range("Duplicate", b, b, &s, None);
            return;
        }
        let ls = d.text[..a].rfind('\n').map(|p| p + 1).unwrap_or(0);
        let le = d.text[a..].find('\n').map(|p| a + p).unwrap_or(d.text.len());
        let line = d.text[ls..le].to_string();
        d.replace_range("Duplicate Line", le, le, &format!("\n{line}"), Some(a + line.len() + 1));
    }

    pub fn apply_source_formatting(&mut self, selection_only: bool) {
        let tab = self.settings.tab_size.clamp(1, crate::settings::MAX_INDENT);
        let css_unit = self.settings.css_unit();
        let css_empty = self.settings.css_empty_line;
        let Some(d) = self.doc_mut() else { return };
        match d.lang {
            Lang::Html | Lang::Php | Lang::Xml => {
                let (a, b) = d.selection_bytes();
                if selection_only && a != b {
                    let f = crate::html::format_source(&d.text[a..b], tab);
                    d.replace_range("Apply Source Formatting", a, b, f.trim_end(), None);
                } else {
                    let f = crate::html::format_source(&d.text, tab);
                    d.set_text("Apply Source Formatting", f);
                }
            }
            Lang::Css => {
                let f = format_css(&d.text, &css_unit, css_empty);
                d.set_text("Apply Source Formatting", f);
            }
            Lang::Json => {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&d.text) {
                    if let Ok(s) = serde_json::to_string_pretty(&v) {
                        d.set_text("Apply Source Formatting", s);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn preview_in_browser(&mut self, ctx: &egui::Context) {
        let Some(i) = self.active else { return };
        let path = if let Some(p) = self.docs[i].path.clone() {
            if self.docs[i].modified() {
                self.save_doc(i, false);
            }
            p
        } else {
            let tmp = std::env::temp_dir().join(format!("zahualli-preview-{}.html", self.docs[i].id));
            if std::fs::write(&tmp, &self.docs[i].text).is_err() {
                self.toast(crate::i18n::tr("Couldn't write the preview file"));
                return;
            }
            tmp
        };
        let s = path.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        let url = if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") };
        ctx.open_url(egui::OpenUrl::new_tab(url));
    }

    /// The text of a linked stylesheet: from an open tab if there is one, else from disk.
    pub fn stylesheet_text(&mut self, path: &Path) -> Option<String> {
        if let Some(d) = self.docs.iter().find(|d| d.path.as_deref() == Some(path)) {
            return Some(d.text.clone());
        }
        let mt = std::fs::metadata(path).and_then(|m| m.modified()).ok()?;
        if let Some((t, s)) = self.css_files.get(path) {
            if *t == mt {
                return Some(s.clone());
            }
        }
        let s = std::fs::read_to_string(path).ok()?;
        self.css_files.insert(path.to_path_buf(), (mt, s.clone()));
        Some(s)
    }

    /// Stylesheets and scripts the active page links to (local files only).
    pub fn related_files(&self) -> Vec<PathBuf> {
        let Some(d) = self.doc() else { return vec![] };
        if !d.is_markup() {
            return vec![];
        }
        let Some(dir) = d.dir() else { return vec![] };
        let mut v = vec![];
        for n in &d.dom.nodes {
            let link = (n.tag == "link" && n.attr("rel").map(|r| r.contains("stylesheet")).unwrap_or(false)).then(|| n.attr("href")).flatten();
            let script = (n.tag == "script").then(|| n.attr("src")).flatten();
            if let Some(h) = link.or(script) {
                if h.contains("://") || h.starts_with("//") || h.is_empty() {
                    continue;
                }
                let p = tools::normalize(&dir.join(h.split(['?', '#']).next().unwrap_or("")));
                if !v.contains(&p) {
                    v.push(p);
                }
            }
        }
        v
    }

    pub fn linked_css(&mut self) -> Vec<(PathBuf, String)> {
        let rel: Vec<PathBuf> = self.related_files().into_iter().filter(|p| {
            let e = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            e == "css"
        }).collect();
        rel.into_iter().filter_map(|p| self.stylesheet_text(&p).map(|t| (p, t))).collect()
    }

    /// Edit a linked stylesheet (opening it as a tab in the background if needed).
    pub fn edit_stylesheet(&mut self, path: &Path, f: impl FnOnce(&str) -> String) {
        let idx = match self.docs.iter().position(|d| d.path.as_deref() == Some(path)) {
            Some(i) => i,
            None => match Document::open(self.next_id, path) {
                Ok(d) => {
                    self.next_id += 1;
                    self.docs.push(d);
                    self.docs.len() - 1
                }
                Err(_) => return,
            },
        };
        let new = f(&self.docs[idx].text);
        self.docs[idx].set_text("CSS Designer", new);
    }

    pub fn insert_image_dialog(&mut self) {
        let mut dlg = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "gif", "svg", "webp", "bmp", "ico"]);
        if let Some(r) = self.doc().and_then(|d| d.dir()).or_else(|| self.site_root()) {
            dlg = dlg.set_directory(r);
        }
        if let Some(p) = dlg.pick_file() {
            let dir = self.doc().and_then(|d| d.dir());
            let rel = tools::relative_url(dir.as_deref(), &p);
            let alt = p.file_stem().map(|s| s.to_string_lossy().replace(['-', '_'], " ")).unwrap_or_default();
            self.insert_code(&format!("<img src=\"{rel}\" alt=\"{alt}\">|"), "Insert Image");
            self.images.clear();
        }
    }

    pub fn insert_table_from_dialog(&mut self) {
        let dl = &self.dialogs;
        let mut s = format!("<table width=\"{}\" border=\"{}\">\n", dl.table_width, dl.table_border);
        if !dl.table_caption.is_empty() {
            s.push_str(&format!("  <caption>{}</caption>\n", dl.table_caption));
        }
        let mut first = true;
        if dl.table_header == 1 {
            s.push_str("  <thead>\n    <tr>\n");
            for _ in 0..dl.table_cols {
                s.push_str(&format!("      <th scope=\"col\">{}</th>\n", if first { "|" } else { "&nbsp;" }));
                first = false;
            }
            s.push_str("    </tr>\n  </thead>\n");
        }
        s.push_str("  <tbody>\n");
        let body_rows = if dl.table_header == 1 { dl.table_rows.saturating_sub(1).max(1) } else { dl.table_rows };
        for _ in 0..body_rows {
            s.push_str("    <tr>\n");
            for c in 0..dl.table_cols {
                let tag = if dl.table_header == 2 && c == 0 { "th scope=\"row\"" } else { "td" };
                let close = if dl.table_header == 2 && c == 0 { "th" } else { "td" };
                s.push_str(&format!("      <{tag}>{}</{close}>\n", if first { "|" } else { "&nbsp;" }));
                first = false;
            }
            s.push_str("    </tr>\n");
        }
        s.push_str("  </tbody>\n</table>");
        self.insert_code(&s, "Insert Table");
    }

    pub fn open_page_properties(&mut self) {
        let Some(d) = self.doc() else { return };
        self.dialogs.pp_title = d.dom.title();
        self.dialogs.page_props = true;
    }

    pub fn apply_page_properties(&mut self) {
        let dl = &self.dialogs;
        let hex = |c: [u8; 3]| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
        let css = format!(
            "body {{\n    font-family: {};\n    font-size: {};\n    color: {};\n    background-color: {};\n    margin: {};\n}}\na {{\n    color: {};\n}}\n",
            dl.pp_font, dl.pp_size, hex(dl.pp_text), hex(dl.pp_bg), dl.pp_margin, hex(dl.pp_link)
        );
        let title = dl.pp_title.clone();
        let Some(d) = self.doc_mut() else { return };
        let mut t = d.text.clone();
        // title
        if let Some(ti) = d.dom.find_tag("title") {
            let n = &d.dom.nodes[ti];
            t.replace_range(n.open_end..n.close_start, &crate::html::escape_attr(&title).replace("&quot;", "\""));
        } else if let Some(h) = t.to_ascii_lowercase().find("</head>") {
            t.insert_str(h, &format!("<title>{title}</title>\n"));
        }
        // style block marked as page properties
        let marker_s = "/* Page Properties */";
        let dom = Dom::parse(&t);
        let existing = dom.all_tags("style").into_iter().find(|&s| dom.nodes[s].text.contains(marker_s));
        let block = format!("<style>\n{marker_s}\n{css}</style>");
        if let Some(s) = existing {
            let n = &dom.nodes[s];
            t.replace_range(n.start..n.end, &block);
        } else if let Some(h) = t.to_ascii_lowercase().find("</head>") {
            t.insert_str(h, &format!("{block}\n"));
        }
        d.set_text("Page Properties", t);
    }

    pub fn save_as_template(&mut self) {
        let Some(root) = self.site_root() else {
            self.toast(crate::i18n::tr("Set up a site first (Site > New Site) so templates have a home"));
            return;
        };
        let name = self.dialogs.template_name.trim().trim_end_matches(".dwt").to_string();
        if name.is_empty() {
            return;
        }
        let Some(d) = self.doc() else { return };
        let mut text = d.text.clone();
        if !text.contains("TemplateBeginEditable") {
            // make <body> content editable and the head's title/meta area editable
            let lower = text.to_ascii_lowercase();
            if let (Some(bs), Some(be)) = (lower.find("<body"), lower.rfind("</body>")) {
                if let Some(gt) = text[bs..].find('>') {
                    let start = bs + gt + 1;
                    text.insert_str(be, "<!-- TemplateEndEditable -->");
                    text.insert_str(start, "<!-- TemplateBeginEditable name=\"body\" -->");
                }
            }
            if let Some(h) = text.to_ascii_lowercase().find("</head>") {
                text.insert_str(h, "<!-- TemplateBeginEditable name=\"head\" --><!-- TemplateEndEditable -->\n");
            }
        }
        let dir = root.join("Templates");
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join(format!("{name}.dwt"));
        if std::fs::write(&p, &text).is_ok() {
            self.toast(crate::i18n::trf("Template saved: Templates/{name}.dwt", &[("name", (name).to_string())]));
            self.open_path(&p);
        }
    }

    // ---------- find ----------

    pub fn find_regex(&self) -> Option<regex::Regex> {
        tools::build_regex(&self.find.query, &tools::FindOptions { match_case: self.find.match_case, whole_word: self.find.whole_word, regex: self.find.regex })
    }

    pub fn update_find_hits(&mut self) {
        if !self.find.open || self.find.query.is_empty() {
            self.find.hits.clear();
            self.find.current = None;
            return;
        }
        let Some(d) = self.doc() else { return };
        let key = crate::doc::hash_str(&format!("{}{}{}{}{}", d.text.len(), crate::doc::hash_str(&d.text), self.find.query, self.find.match_case as u8 * 4 + self.find.whole_word as u8 * 2 + self.find.regex as u8, d.id));
        if key == self.find.hits_for {
            return;
        }
        let hits = self.find_regex().map(|re| tools::find_all(&d.text, &re)).unwrap_or_default();
        let cur = char_to_byte(&d.text, d.cursor);
        self.find.current = if hits.is_empty() { None } else { Some(hits.iter().position(|h| h.0 >= cur).unwrap_or(0)) };
        self.find.hits = hits;
        self.find.hits_for = key;
    }

    pub fn find_next(&mut self, backwards: bool) {
        self.update_find_hits();
        if self.find.hits.is_empty() {
            return;
        }
        let Some(d) = self.doc() else { return };
        let (a, b) = d.selection_bytes();
        let n = self.find.hits.len();
        let idx = if backwards {
            self.find.hits.iter().rposition(|h| h.0 < a).unwrap_or(n - 1)
        } else {
            self.find.hits.iter().position(|h| h.0 >= b.max(a + if a == b { 0 } else { 1 })).unwrap_or(0)
        };
        self.find.current = Some(idx);
        let (s, e) = self.find.hits[idx];
        if let Some(d) = self.doc_mut() {
            d.pending_select = Some((s, e));
            d.scroll_to_cursor = true;
        }
    }

    pub fn replace_current(&mut self) {
        let Some(re) = self.find_regex() else { return };
        let rep = self.find.replace.clone();
        let Some(d) = self.doc_mut() else { return };
        let (a, b) = d.selection_bytes();
        if a != b && re.find(&d.text[a..b]).map(|m| m.start() == 0 && m.end() == b - a).unwrap_or(false) {
            let new = re.replace(&d.text[a..b], rep.as_str()).to_string();
            d.replace_range("Replace", a, b, &new, None);
        }
        self.find.hits_for = 0;
        self.find_next(false);
    }

    pub fn replace_all_in_doc(&mut self) -> usize {
        let Some(re) = self.find_regex() else { return 0 };
        let rep = self.find.replace.clone();
        let Some(d) = self.doc_mut() else { return 0 };
        let n = re.find_iter(&d.text).count();
        if n > 0 {
            let new = re.replace_all(&d.text, rep.as_str()).to_string();
            d.set_text("Replace All", new);
        }
        self.find.hits_for = 0;
        n
    }

    pub fn run_find_dialog(&mut self, replace: bool) {
        let fd = &self.find_dialog;
        let Some(re) = tools::build_regex(&fd.find, &tools::FindOptions { match_case: fd.match_case, whole_word: fd.whole_word, regex: fd.regex }) else {
            self.toast(crate::i18n::tr("Type something to find (or fix the regular expression)"));
            return;
        };
        let rep = fd.replace.clone();
        let mut rows = vec![];
        let mut replaced = 0;
        match fd.scope {
            0 | 1 => {
                let range: Vec<usize> = if fd.scope == 0 { self.active.into_iter().collect() } else { (0..self.docs.len()).collect() };
                for i in range {
                    let d = &mut self.docs[i];
                    if replace {
                        let n = re.find_iter(&d.text).count();
                        if n > 0 {
                            let new = re.replace_all(&d.text, rep.as_str()).to_string();
                            d.set_text("Replace All", new);
                            replaced += n;
                            rows.push(ResultRow { file: d.path.clone(), line: 1, kind: "info".into(), message: format!("{n} replacement(s) in {}", d.title()), byte: None });
                        }
                    } else {
                        for (a, b) in tools::find_all(&d.text, &re) {
                            let ls = d.text[..a].rfind('\n').map(|x| x + 1).unwrap_or(0);
                            let le = d.text[a..].find('\n').map(|x| a + x).unwrap_or(d.text.len());
                            rows.push(ResultRow { file: d.path.clone().or_else(|| Some(PathBuf::from(d.title()))), line: tools::line_of(&d.text, a), kind: "match".into(), message: d.text[ls..le].trim().chars().take(160).collect(), byte: Some((a, b)) });
                        }
                    }
                }
            }
            _ => {
                let root = if fd.scope == 2 { self.site_root() } else { fd.folder.clone() };
                let Some(root) = root else {
                    self.toast(crate::i18n::tr("No site or folder chosen"));
                    return;
                };
                let files = tools::site_files(&root, &["html", "htm", "css", "js", "php", "json", "xml", "svg", "txt", "md", "less", "scss", "dwt"]);
                if replace {
                    for f in files {
                        if let Ok(t) = std::fs::read_to_string(&f) {
                            let n = re.find_iter(&t).count();
                            if n > 0 {
                                let new = re.replace_all(&t, rep.as_str()).to_string();
                                if std::fs::write(&f, new).is_ok() {
                                    replaced += n;
                                    rows.push(ResultRow { file: Some(f.clone()), line: 1, kind: "info".into(), message: crate::i18n::trf("{n} replacement(s)", &[("n", (n).to_string())]), byte: None });
                                }
                            }
                        }
                    }
                    self.reload_unmodified();
                } else {
                    rows = tools::find_in_files(&files, &re);
                }
            }
        }
        self.results_title = if replace { format!("Replace: {replaced} replacement(s)") } else { format!("Search: {} match(es) for \"{}\"", rows.len(), self.find_dialog.find) };
        self.results = rows;
        self.results_open = true;
    }

    pub fn open_result(&mut self, r: &ResultRow) {
        if let Some(f) = &r.file {
            if f.exists() {
                self.open_path(f);
            } else if let Some(i) = self.docs.iter().position(|d| d.title() == f.to_string_lossy()) {
                self.active = Some(i);
            }
        }
        let line = r.line;
        let byte = r.byte;
        if let Some(d) = self.doc_mut() {
            let (a, b) = byte.unwrap_or_else(|| {
                let s = crate::doc::line_start_byte(&d.text, line);
                (s, s)
            });
            let a = a.min(d.text.len());
            let b = b.min(d.text.len());
            d.pending_select = Some((a, b));
            d.scroll_to_cursor = true;
        }
        if self.view == ViewMode::Live {
            self.view = ViewMode::Split;
        }
        self.focus_editor = true;
    }

    // ---------- sites ----------

    pub fn add_or_update_site(&mut self) {
        let name = self.dialogs.site_name.trim().to_string();
        let root = PathBuf::from(self.dialogs.site_root.trim());
        if name.is_empty() || self.dialogs.site_root.trim().is_empty() {
            self.toast(crate::i18n::tr("Give the site a name and a local folder"));
            return;
        }
        let _ = std::fs::create_dir_all(&root);
        let site = Site { name, root: root.clone() };
        match self.dialogs.site_edit {
            Some(i) if i < self.settings.sites.len() => self.settings.sites[i] = site,
            _ => {
                self.settings.sites.push(site);
                self.settings.current_site = Some(self.settings.sites.len() - 1);
            }
        }
        self.expanded.insert(root);
        self.assets = None;
        self.settings.save();
        self.dialogs.site = false;
        self.top_panel = TopPanel::Files;
    }

    // ---------- shortcuts ----------

    pub fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        use Key::*;
        let cmd = Modifiers::COMMAND;
        let cs = Modifiers::COMMAND | Modifiers::SHIFT;
        let ca = Modifiers::COMMAND | Modifiers::ALT;
        let sh = Modifiers::SHIFT;
        let none = Modifiers::NONE;
        let hit = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(m, k)));

        // most specific first
        if hit(cs, S) { if let Some(i) = self.active { self.save_doc(i, true); } }
        if hit(cmd, S) { self.save_active(); }
        if hit(cs, W) { self.docs.retain(|d| d.modified()); self.active = if self.docs.is_empty() { None } else { Some(0) }; }
        if hit(cmd, W) { if let Some(i) = self.active { self.request_close(i); } }
        if hit(cmd, N) { self.dialogs.new_doc = true; }
        if hit(cmd, O) { self.open_dialog(); }
        if hit(cs, Z) || hit(cmd, Y) { if let Some(d) = self.doc_mut() { d.redo(); } }
        if hit(cmd, Z) { if let Some(d) = self.doc_mut() { d.undo(); } }
        if hit(cs, F) { self.find_dialog.open = true; if let Some(d) = self.doc() { let s = d.selected_text(); if !s.is_empty() && !s.contains('\n') { self.find_dialog.find = s; } } }
        if hit(cmd, F) { self.find.open = true; self.find.replace_open = false; self.find.focus = true; if let Some(d) = self.doc() { let s = d.selected_text(); if !s.is_empty() && !s.contains('\n') { self.find.query = s; } } }
        if hit(cmd, H) { self.find.open = true; self.find.replace_open = true; self.find.focus = true; }
        if hit(sh, F3) { self.find_next(true); }
        if hit(none, F3) { if !self.find.open { self.find.open = true; } self.find_next(false); }
        if hit(cmd, G) { self.dialogs.goto = true; self.dialogs.goto_text.clear(); }
        if hit(cmd, T) { if let Some(e) = self.current_element() { let d = self.doc().unwrap(); self.dialogs.quick_tag_text = d.text[d.dom.nodes[e].start..d.dom.nodes[e].open_end].to_string(); self.dialogs.quick_tag = true; } }
        if hit(cs, L) { self.dialogs.link = true; self.dialogs.link_text = "#".into(); }
        if hit(cs, P) { self.apply_format("p"); }
        for (k, t) in [(Num1, "h1"), (Num2, "h2"), (Num3, "h3"), (Num4, "h4"), (Num5, "h5"), (Num6, "h6")] {
            if hit(cmd, k) { self.apply_format(t); }
        }
        if hit(ca, I) { self.insert_image_dialog(); }
        if hit(ca, T) { self.dialogs.table = true; }
        if hit(ca, CloseBracket) { self.indent_lines(false); }
        if hit(ca, OpenBracket) { self.indent_lines(true); }
        if hit(cmd, B) { self.wrap_selection("<strong>", "</strong>", "Bold"); }
        if hit(cmd, I) { self.wrap_selection("<em>", "</em>", "Italic"); }
        if hit(cmd, U) { self.dialogs.prefs = true; }
        if hit(cmd, Backtick) { self.view = match self.view { ViewMode::Code => ViewMode::Live, _ => ViewMode::Code }; }
        if hit(cmd, OpenBracket) { self.select_parent_tag(); }
        if hit(cmd, CloseBracket) { self.select_child_tag(); }
        if hit(cmd, Quote) { self.balance_braces(); }
        if hit(cmd, Slash) { self.toggle_comment(); }
        if hit(cmd, D) { self.duplicate_line(); }
        if hit(cmd, F2) { self.settings.show_panels = true; self.settings.panel_insert = true; self.bottom_panel = BottomPanel::Insert; }
        if hit(cmd, F3) { self.settings.show_properties = !self.settings.show_properties; }
        if hit(cmd, F7) { self.settings.show_panels = true; self.settings.panel_dom = true; self.bottom_panel = BottomPanel::Dom; }
        if hit(sh, F11) { self.settings.show_panels = true; self.settings.panel_css = true; self.bottom_panel = BottomPanel::Css; }
        if hit(sh, F9) { self.settings.show_panels = true; self.settings.panel_snippets = true; self.top_panel = TopPanel::Snippets; }
        if hit(none, F8) { self.settings.show_panels = true; self.settings.panel_files = true; self.top_panel = TopPanel::Files; }
        if hit(none, F4) { self.settings.show_panels = !self.settings.show_panels; }
        if hit(none, F5) { self.images.clear(); self.css_files.clear(); self.style_cache = None; self.reload_unmodified(); }
        if hit(none, F12) { self.preview_in_browser(ctx); }
        if hit(none, F1) { self.dialogs.shortcuts = true; }
        if hit(cmd, Space) { self.hint.open = false; self.open_hints(true); }
        if ctx.input_mut(|i| i.consume_key(cs, Equals) || i.consume_key(cmd, Plus) || i.consume_key(cmd, Equals)) {
            self.settings.code_font_size = (self.settings.code_font_size + 1.0).min(32.0);
        }
        if hit(cmd, Minus) {
            self.settings.code_font_size = (self.settings.code_font_size - 1.0).max(8.0);
        }
        if self.find.open && !self.hint.open && hit(none, Escape) {
            self.find.open = false;
        }
    }

    // ---------- code hints ----------

    /// Work out what to suggest at the cursor. `forced` = asked for with Ctrl+Space.
    pub fn open_hints(&mut self, forced: bool) {
        let Some(d) = self.doc() else { return };
        let cur = char_to_byte(&d.text, d.cursor);
        let text = &d.text[..cur];
        let word_start = text.rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).map(|p| p + text[p..].chars().next().map(|c| c.len_utf8()).unwrap_or(1)).unwrap_or(0);
        let word = &text[word_start..];
        let before_word = &text[..word_start];
        let in_css_doc = d.lang == Lang::Css;
        let in_style = d.is_markup() && {
            let lower = before_word.to_ascii_lowercase();
            lower.rfind("<style").map(|s| lower[s..].find("</style").is_none()).unwrap_or(false)
        };
        let mut items: Vec<String> = vec![];
        let mut kind = 0u8;
        if in_css_doc || in_style {
            let last = before_word.trim_end().chars().last().unwrap_or(' ');
            if before_word.ends_with(':') || before_word.ends_with(": ") {
                kind = 3;
                items = data::CSS_VALUES.iter().map(|s| s.to_string()).collect();
            } else if last == '{' || last == ';' || (before_word.rfind('{') > before_word.rfind('}') && !before_word[before_word.rfind(';').max(before_word.rfind('{')).unwrap_or(0)..].contains(':')) {
                kind = 2;
                items = crate::css::all_properties().iter().map(|s| s.to_string()).collect();
            }
        } else if d.is_markup() {
            if before_word.ends_with("</") {
                kind = 4;
                // innermost open element at the cursor
                let dom = Dom::parse(&d.text[..word_start.saturating_sub(2)]);
                if let Some(open) = dom.nodes.iter().rev().find(|n| n.is_element() && n.end >= word_start.saturating_sub(2) && !is_void(&n.tag)) {
                    items.push(open.tag.clone());
                }
            } else if before_word.ends_with('<') {
                kind = 0;
                items = data::HTML_TAGS.iter().map(|s| s.to_string()).collect();
            } else {
                // inside a tag, after a space → attributes
                let lt = before_word.rfind('<');
                let gt = before_word.rfind('>');
                if lt > gt && before_word.ends_with(char::is_whitespace) {
                    let inside = &before_word[lt.unwrap()..];
                    let quotes = inside.matches('"').count();
                    if quotes % 2 == 0 {
                        kind = 1;
                        items = data::HTML_ATTRS.iter().map(|s| s.to_string()).collect();
                    }
                }
            }
        }
        if items.is_empty() {
            self.hint.open = false;
            return;
        }
        let w = word.to_ascii_lowercase();
        let mut filtered: Vec<String> = items.iter().filter(|s| s.starts_with(&w)).cloned().collect();
        if filtered.is_empty() && forced {
            filtered = items;
        }
        if filtered.is_empty() || (filtered.len() == 1 && filtered[0] == w && kind != 4) {
            self.hint.open = false;
            return;
        }
        self.hint.items = filtered.into_iter().take(60).collect();
        self.hint.selected = 0;
        self.hint.prefix_start = word_start;
        self.hint.kind = kind;
        self.hint.open = true;
    }

    pub fn accept_hint(&mut self, i: usize) {
        let Some(item) = self.hint.items.get(i).cloned() else { return };
        let kind = self.hint.kind;
        let start = self.hint.prefix_start;
        self.hint.open = false;
        let auto = self.settings.closing_tag_mode != 0;
        let Some(d) = self.doc_mut() else { return };
        let cur = char_to_byte(&d.text, d.cursor);
        let (ins, cursor_back) = match kind {
            0 => {
                if is_void(&item) {
                    (format!("{item}>"), 0)
                } else if auto {
                    let s = format!("{item}></{item}>");
                    let back = item.len() + 3;
                    (s, back)
                } else {
                    (format!("{item}>"), 0)
                }
            }
            1 => (format!("{item}=\"\""), 1),
            2 => (format!("{item}: ;"), 1),
            4 => (format!("{item}>"), 0),
            _ => (item.clone(), 0),
        };
        let pos = start + ins.len() - cursor_back;
        d.replace_range("Code Hint", start, cur, &ins, Some(pos));
        self.focus_editor = true;
    }
}

/// Re-indent CSS: one declaration per line.
/// Rules: properties on new lines,
/// open brace on the selector's line, CSS indent = `unit`, optional empty line between rules.
pub fn format_css(src: &str, unit: &str, empty_line: bool) -> String {
    let pad = unit.to_string();
    let mut out = String::new();
    let mut depth = 0usize;
    let mut buf = String::new();
    let mut in_comment = false;
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if in_comment {
            buf.push(c);
            if c == '/' && i > 0 && chars[i - 1] == '*' {
                in_comment = false;
                out.push_str(&pad.repeat(depth));
                out.push_str(buf.trim());
                out.push('\n');
                buf.clear();
            }
            i += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            if !buf.trim().is_empty() {
                out.push_str(&pad.repeat(depth));
                out.push_str(buf.trim());
                out.push('\n');
            }
            buf.clear();
            in_comment = true;
            buf.push(c);
            i += 1;
            continue;
        }
        match c {
            '{' => {
                out.push_str(&pad.repeat(depth));
                out.push_str(buf.trim());
                out.push_str(" {\n");
                buf.clear();
                depth += 1;
            }
            '}' => {
                if !buf.trim().is_empty() {
                    out.push_str(&pad.repeat(depth));
                    out.push_str(buf.trim());
                    out.push_str(";\n");
                }
                buf.clear();
                depth = depth.saturating_sub(1);
                out.push_str(&pad.repeat(depth));
                out.push_str("}\n");
                if depth == 0 && empty_line {
                    out.push('\n');
                }
            }
            ';' => {
                let t = buf.trim();
                if !t.is_empty() {
                    out.push_str(&pad.repeat(depth));
                    let t = if let Some((p, v)) = t.split_once(':') { format!("{}: {}", p.trim(), v.trim()) } else { t.to_string() };
                    out.push_str(&t);
                    out.push_str(";\n");
                }
                buf.clear();
            }
            _ => buf.push(c),
        }
        i += 1;
    }
    if !buf.trim().is_empty() {
        out.push_str(buf.trim());
        out.push('\n');
    }
    out.trim_end().to_string() + "\n"
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.frame += 1;
        crate::ui_main::update(self, ctx);
        if let Some(path) = self.screenshot.clone() {
            ctx.request_repaint();
            if self.frame >= 120 && !self.shot_requested {
                self.shot_requested = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            let shot = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(img) = shot {
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let [w, h] = img.size;
                let mut buf = Vec::with_capacity(w * h * 4);
                for p in &img.pixels {
                    buf.extend_from_slice(&[p.r(), p.g(), p.b(), 255]);
                }
                if let Some(ib) = image::RgbaImage::from_raw(w as u32, h as u32, buf) {
                    let _ = ib.save(&path);
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if self.frame > 600 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.screenshot.is_none() {
            self.settings.save();
        }
    }
}
