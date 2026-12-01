//! An open document: its text, file, language, undo history and cached parse.

use crate::highlight::Lang;
use crate::html::Dom;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Clone)]
pub struct HistoryStep {
    pub label: String,
    pub text: String,
    pub cursor: usize,
}

pub struct Document {
    pub id: u64,
    pub path: Option<PathBuf>,
    pub untitled_name: String,
    pub text: String,
    pub saved_text: String,
    pub lang: Lang,
    pub undo: Vec<HistoryStep>,
    pub redo: Vec<HistoryStep>,
    pub last_edit: Option<Instant>,
    /// Character index of the cursor and selection (from the code view).
    pub cursor: usize,
    pub sel_start: usize,
    pub dom: Dom,
    pub dom_for: u64,
    pub selected_node: Option<usize>,
    pub pending_select: Option<(usize, usize)>, // byte range to select in the code view
    pub scroll_to_cursor: bool,
    pub is_template: bool,
}

pub fn hash_str(s: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

impl Document {
    pub fn new(id: u64, untitled_name: String, ext: &str, text: String) -> Self {
        let mut d = Document {
            id,
            path: None,
            untitled_name,
            saved_text: String::new(),
            lang: Lang::from_ext(ext),
            text,
            undo: vec![],
            redo: vec![],
            last_edit: None,
            cursor: 0,
            sel_start: 0,
            dom: Dom::default(),
            dom_for: 0,
            selected_node: None,
            pending_select: None,
            scroll_to_cursor: false,
            is_template: ext == "dwt",
        };
        d.refresh_dom();
        d
    }

    pub fn open(id: u64, path: &Path) -> std::io::Result<Self> {
        let bytes = std::fs::read(path)?;
        let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_string();
        let mut d = Document::new(id, String::new(), &ext, text.clone());
        d.path = Some(path.to_path_buf());
        d.saved_text = text;
        d.is_template = ext.eq_ignore_ascii_case("dwt");
        Ok(d)
    }

    pub fn ext(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.extension())
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_else(|| match self.lang {
                Lang::Html => "html".into(),
                Lang::Css => "css".into(),
                Lang::Js => "js".into(),
                Lang::Php => "php".into(),
                Lang::Json => "json".into(),
                Lang::Xml => "xml".into(),
                Lang::Text => "txt".into(),
            })
    }

    pub fn title(&self) -> String {
        match &self.path {
            Some(p) => p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(),
            None => self.untitled_name.clone(),
        }
    }

    pub fn modified(&self) -> bool {
        self.text != self.saved_text
    }

    pub fn dir(&self) -> Option<PathBuf> {
        self.path.as_ref().and_then(|p| p.parent().map(|p| p.to_path_buf()))
    }

    pub fn is_markup(&self) -> bool {
        matches!(self.lang, Lang::Html | Lang::Php | Lang::Xml)
    }

    pub fn refresh_dom(&mut self) {
        let h = hash_str(&self.text);
        if h != self.dom_for {
            self.dom = Dom::parse(&self.text);
            self.dom_for = h;
            if let Some(s) = self.selected_node {
                if s >= self.dom.nodes.len() {
                    self.selected_node = None;
                }
            }
        }
    }

    /// Save with the chosen line ending ("Line Break Type", CRLF by default on Windows).
    pub fn save(&mut self, eol: &str) -> std::io::Result<()> {
        if let Some(p) = &self.path {
            let out = if eol == "\n" { self.text.clone() } else { self.text.replace('\n', eol) };
            std::fs::write(p, out.as_bytes())?;
            self.saved_text = self.text.clone();
        }
        Ok(())
    }

    /// Record the state *before* a change so it can be undone.
    pub fn checkpoint(&mut self, label: &str, before: &str, cursor: usize) {
        let coalesce = matches!(label, "Typing" | "Properties")
            && self.undo.last().map(|s| s.label == label).unwrap_or(false)
            && self.last_edit.map(|t| t.elapsed().as_millis() < 900).unwrap_or(false);
        if !coalesce {
            self.undo.push(HistoryStep { label: label.to_string(), text: before.to_string(), cursor });
            if self.undo.len() > 500 {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.last_edit = Some(Instant::now());
    }

    /// Replace the whole text as one undoable step.
    pub fn set_text(&mut self, label: &str, new_text: String) {
        if new_text == self.text {
            return;
        }
        let before = std::mem::take(&mut self.text);
        self.last_edit = None;
        self.checkpoint(label, &before, self.cursor);
        self.last_edit = None;
        self.text = new_text;
        self.refresh_dom();
    }

    /// Replace a byte range and put the cursor (byte position) somewhere.
    pub fn replace_range(&mut self, label: &str, start: usize, end: usize, with: &str, cursor_byte: Option<usize>) {
        let mut t = self.text.clone();
        let s = start.min(t.len());
        let e = end.min(t.len()).max(s);
        t.replace_range(s..e, with);
        self.set_text(label, t);
        let cb = cursor_byte.unwrap_or(s + with.len()).min(self.text.len());
        self.pending_select = Some((cb, cb));
    }

    pub fn undo(&mut self) {
        if let Some(step) = self.undo.pop() {
            self.redo.push(HistoryStep { label: step.label.clone(), text: self.text.clone(), cursor: self.cursor });
            self.text = step.text;
            let c = char_to_byte(&self.text, step.cursor);
            self.pending_select = Some((c, c));
            self.last_edit = None;
            self.refresh_dom();
        }
    }

    pub fn redo(&mut self) {
        if let Some(step) = self.redo.pop() {
            self.undo.push(HistoryStep { label: step.label.clone(), text: self.text.clone(), cursor: self.cursor });
            self.text = step.text;
            self.last_edit = None;
            self.refresh_dom();
        }
    }

    /// Byte range of the current selection (ordered).
    pub fn selection_bytes(&self) -> (usize, usize) {
        let a = char_to_byte(&self.text, self.sel_start.min(self.cursor));
        let b = char_to_byte(&self.text, self.sel_start.max(self.cursor));
        (a, b)
    }

    pub fn selected_text(&self) -> String {
        let (a, b) = self.selection_bytes();
        self.text[a..b].to_string()
    }

    pub fn cursor_line_col(&self) -> (usize, usize) {
        let b = char_to_byte(&self.text, self.cursor);
        let before = &self.text[..b];
        let line = before.matches('\n').count() + 1;
        let col = before.rsplit('\n').next().map(|l| l.chars().count()).unwrap_or(0) + 1;
        (line, col)
    }
}

pub fn char_to_byte(s: &str, ci: usize) -> usize {
    s.char_indices().nth(ci).map(|(b, _)| b).unwrap_or(s.len())
}

pub fn byte_to_char(s: &str, bi: usize) -> usize {
    let bi = bi.min(s.len());
    let mut b = bi;
    while b > 0 && !s.is_char_boundary(b) {
        b -= 1;
    }
    s[..b].chars().count()
}

pub fn line_start_byte(s: &str, line: usize) -> usize {
    if line <= 1 {
        return 0;
    }
    let mut n = 1;
    for (i, c) in s.char_indices() {
        if c == '\n' {
            n += 1;
            if n == line {
                return i + 1;
            }
        }
    }
    s.len()
}
