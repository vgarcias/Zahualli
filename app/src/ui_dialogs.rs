//! Dialog windows: New Document, Go to Line, Find and Replace, Preferences, Site Setup,
//! Insert Table, Quick Tag Editor, Page Properties, snippets, files and confirmations.

use crate::i18n::tr;
use crate::app::{App, ViewMode};
use crate::data;
use crate::settings::UserSnippet;
use egui::{Align, Color32, Layout, RichText};

fn window<'a>(title: &'a str) -> egui::Window<'a> {
    egui::Window::new(title).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
}

fn buttons(ui: &mut egui::Ui, ok: &str) -> (bool, bool) {
    let mut res = (false, false);
    ui.add_space(8.0);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if ui.add(egui::Button::new(RichText::new(ok).color(Color32::WHITE)).fill(ui.visuals().widgets.active.bg_fill)).clicked() {
            res.0 = true;
        }
        if ui.button(tr("Cancel")).clicked() {
            res.1 = true;
        }
    });
    let enter = ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift);
    let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
    (res.0 || enter, res.1 || esc)
}

pub fn dialogs(app: &mut App, ctx: &egui::Context) {
    add_language(app, ctx);
    new_doc(app, ctx);
    goto(app, ctx);
    find_dialog(app, ctx);
    prefs(app, ctx);
    site(app, ctx);
    manage_sites(app, ctx);
    table(app, ctx);
    quick_tag(app, ctx);
    page_props(app, ctx);
    save_template(app, ctx);
    snippet(app, ctx);
    link(app, ctx);
    file_ops(app, ctx);
    css_dialogs(app, ctx);
    confirmations(app, ctx);
    about(app, ctx);
    shortcuts(app, ctx);
}

fn new_doc(app: &mut App, ctx: &egui::Context) {
    if !app.dialogs.new_doc {
        return;
    }
    let mut create = None;
    let mut close = false;
    window(tr("New Document")).fixed_size([560.0, 340.0]).show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut app.dialogs.new_doc_tab, 0, tr("New Document"));
            ui.selectable_value(&mut app.dialogs.new_doc_tab, 1, tr("Starter Templates"));
            ui.selectable_value(&mut app.dialogs.new_doc_tab, 2, tr("Site Templates"));
        });
        ui.separator();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(220.0);
                ui.set_min_height(240.0);
                egui::ScrollArea::vertical().id_salt("nd_list").max_height(240.0).show(ui, |ui| match app.dialogs.new_doc_tab {
                    0 => {
                        for (i, (name, _)) in data::DOC_TYPES.iter().enumerate() {
                            let r = ui.selectable_label(app.dialogs.new_doc_type == i, tr(name));
                            if r.clicked() {
                                app.dialogs.new_doc_type = i;
                            }
                            if r.double_clicked() {
                                create = Some(0);
                            }
                        }
                    }
                    1 => {
                        for (i, (name, _)) in data::STARTERS.iter().enumerate() {
                            let r = ui.selectable_label(app.dialogs.new_doc_starter == i, tr(name));
                            if r.clicked() {
                                app.dialogs.new_doc_starter = i;
                            }
                            if r.double_clicked() {
                                create = Some(1);
                            }
                        }
                    }
                    _ => match app.site_root() {
                        None => {
                            ui.label(RichText::new(tr("Set up a site to use its templates.")).weak());
                        }
                        Some(root) => {
                            let tpls = crate::tools::site_files(&root.join(tr("Templates")), &["dwt"]);
                            if tpls.is_empty() {
                                ui.label(RichText::new(tr("This site has no templates yet. Use File > Save as Template.")).weak());
                            }
                            for t in tpls {
                                let name = t.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
                                let r = ui.selectable_label(app.dialogs.new_doc_template.as_ref() == Some(&t), name);
                                if r.clicked() {
                                    app.dialogs.new_doc_template = Some(t.clone());
                                }
                                if r.double_clicked() {
                                    app.dialogs.new_doc_template = Some(t.clone());
                                    create = Some(2);
                                }
                            }
                        }
                    },
                });
            });
            ui.separator();
            ui.vertical(|ui| {
                let (title, desc) = match app.dialogs.new_doc_tab {
                    0 => {
                        let (n, ext) = data::DOC_TYPES[app.dialogs.new_doc_type];
                        (tr(n).to_string(), crate::i18n::trf("A blank .{ext} document.", &[("ext", (ext).to_string())]))
                    }
                    1 => (tr(data::STARTERS[app.dialogs.new_doc_starter].0).to_string(), tr("A ready-made HTML page to start from; change anything you like.").to_string()),
                    _ => (tr("Page from template").to_string(), tr("A new page whose editable regions you fill in. Saving the template later updates every page made from it.").to_string()),
                };
                ui.label(RichText::new(title).heading());
                ui.label(desc);
                ui.add_space(10.0);
                // mini preview
                let (r, _) = ui.allocate_exact_size(egui::vec2(250.0, 150.0), egui::Sense::hover());
                let p = ui.painter();
                p.rect_filled(r, 6.0, Color32::from_gray(245));
                let acc = app.accent();
                if app.dialogs.new_doc_tab == 1 && app.dialogs.new_doc_starter > 0 {
                    p.rect_filled(egui::Rect::from_min_size(r.min, egui::vec2(r.width(), 26.0)), egui::CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, Color32::from_rgb(0x1D, 0x2B, 0x3A));
                    if app.dialogs.new_doc_starter == 2 {
                        p.rect_filled(egui::Rect::from_min_size(r.min + egui::vec2(8.0, 34.0), egui::vec2(70.0, 106.0)), 3.0, Color32::from_gray(225));
                    } else {
                        p.rect_filled(egui::Rect::from_min_size(r.min + egui::vec2(0.0, 26.0), egui::vec2(r.width(), 44.0)), 0.0, acc);
                    }
                    for k in 0..3 {
                        p.rect_filled(egui::Rect::from_min_size(r.min + egui::vec2(90.0 + 0.0 * k as f32, 80.0 + 18.0 * k as f32), egui::vec2(140.0, 8.0)), 2.0, Color32::from_gray(200));
                    }
                } else {
                    let ext = data::DOC_TYPES[app.dialogs.new_doc_type].1;
                    p.text(r.center(), egui::Align2::CENTER_CENTER, format!(".{ext}"), egui::FontId::proportional(28.0), acc);
                }
            });
        });
        let (ok, cancel) = buttons(ui, tr("Create"));
        if ok && create.is_none() {
            create = Some(app.dialogs.new_doc_tab);
        }
        close = cancel;
    });
    if let Some(kind) = create {
        app.dialogs.new_doc = false;
        match kind {
            0 => {
                let ext = data::DOC_TYPES[app.dialogs.new_doc_type].1;
                app.new_document(ext, None);
            }
            1 => {
                let k = data::STARTERS[app.dialogs.new_doc_starter].1;
                app.new_document("html", Some(data::starter(k, tr("Untitled Document"))));
            }
            _ => {
                if let (Some(t), Some(root)) = (app.dialogs.new_doc_template.clone(), app.site_root()) {
                    if let Ok(tt) = std::fs::read_to_string(&t) {
                        let rel = format!("/{}", t.strip_prefix(&root).unwrap_or(&t).to_string_lossy().replace('\\', "/"));
                        let text = crate::tools::instance_from_template(&tt, &rel);
                        app.new_document("html", Some(text));
                    }
                }
            }
        }
    }
    if close {
        app.dialogs.new_doc = false;
    }
}

fn goto(app: &mut App, ctx: &egui::Context) {
    if !app.dialogs.goto {
        return;
    }
    let mut close = false;
    window(tr("Go to Line")).show(ctx, |ui| {
        let lines = app.doc().map(|d| d.text.matches('\n').count() + 1).unwrap_or(1);
        ui.label(crate::i18n::trf("Line number (1 – {lines}):", &[("lines", (lines).to_string())]));
        let r = ui.add(egui::TextEdit::singleline(&mut app.dialogs.goto_text).desired_width(200.0));
        r.request_focus();
        let (ok, cancel) = buttons(ui, tr("Go"));
        if ok {
            if let Ok(n) = app.dialogs.goto_text.trim().split(':').next().unwrap_or("").parse::<usize>() {
                if let Some(d) = app.doc_mut() {
                    let b = crate::doc::line_start_byte(&d.text, n);
                    d.pending_select = Some((b, b));
                    d.scroll_to_cursor = true;
                }
                if app.view == ViewMode::Live {
                    app.view = ViewMode::Split;
                }
                app.focus_editor = true;
            }
            close = true;
        }
        close |= cancel;
    });
    if close {
        app.dialogs.goto = false;
    }
}

fn find_dialog(app: &mut App, ctx: &egui::Context) {
    if !app.find_dialog.open {
        return;
    }
    let mut open = true;
    let mut run: Option<bool> = None;
    egui::Window::new(tr("Find and Replace")).open(&mut open).resizable(false).default_pos([300.0, 160.0]).show(ctx, |ui| {
        egui::Grid::new("fr_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label(tr("Find in:"));
            egui::ComboBox::from_id_salt("fr_scope")
                .selected_text([tr("Current Document"), tr("Open Documents"), tr("Entire Current Local Site"), tr("Folder...")][app.find_dialog.scope])
                .width(240.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.find_dialog.scope, 0, tr("Current Document"));
                    ui.selectable_value(&mut app.find_dialog.scope, 1, tr("Open Documents"));
                    ui.selectable_value(&mut app.find_dialog.scope, 2, tr("Entire Current Local Site"));
                    ui.selectable_value(&mut app.find_dialog.scope, 3, tr("Folder..."));
                });
            ui.end_row();
            if app.find_dialog.scope == 3 {
                ui.label(tr("Folder:"));
                ui.horizontal(|ui| {
                    let t = app.find_dialog.folder.as_ref().map(|f| f.to_string_lossy().to_string()).unwrap_or("(none)".into());
                    ui.label(RichText::new(t).small());
                    if ui.small_button(tr("Choose...")).clicked() {
                        app.find_dialog.folder = rfd::FileDialog::new().pick_folder();
                    }
                });
                ui.end_row();
            }
            ui.label(tr("Find:"));
            ui.add(egui::TextEdit::multiline(&mut app.find_dialog.find).desired_rows(2).desired_width(320.0).font(egui::TextStyle::Monospace));
            ui.end_row();
            ui.label(tr("Replace:"));
            ui.add(egui::TextEdit::multiline(&mut app.find_dialog.replace).desired_rows(2).desired_width(320.0).font(egui::TextStyle::Monospace));
            ui.end_row();
            ui.label("");
            ui.horizontal(|ui| {
                ui.checkbox(&mut app.find_dialog.match_case, tr("Match case"));
                ui.checkbox(&mut app.find_dialog.whole_word, tr("Whole word"));
                ui.checkbox(&mut app.find_dialog.regex, tr("Regular expression"));
            });
            ui.end_row();
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button(tr("Find All")).clicked() {
                run = Some(false);
            }
            if ui.button(tr("Replace All")).clicked() {
                run = Some(true);
            }
        });
    });
    if let Some(r) = run {
        app.run_find_dialog(r);
    }
    app.find_dialog.open = open;
}

fn prefs(app: &mut App, ctx: &egui::Context) {
    if !app.dialogs.prefs {
        return;
    }
    let mut open = true;
    let mut theme_changed = false;
    let mut lang_changed = false;
    let mut add_lang = false;
    egui::Window::new(tr("Preferences")).open(&mut open).resizable(false).collapsible(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(140.0);
                for (i, c) in [tr("General"), tr("Code Format"), tr("Code Hints"), tr("Interface"), tr("Files")].iter().enumerate() {
                    ui.selectable_value(&mut app.dialogs.prefs_tab, i, *c);
                }
            });
            ui.separator();
            ui.vertical(|ui| {
                ui.set_width(360.0);
                ui.set_min_height(220.0);
                let s = &mut app.settings;
                match app.dialogs.prefs_tab {
                    0 => {
                        ui.checkbox(&mut s.lint_on_save, tr("Check the page for problems when saving"));
                        ui.checkbox(&mut s.highlight_matching_tags, tr("Highlight matching tags"));
                        ui.checkbox(&mut s.word_wrap, tr("Word wrap"));
                        ui.checkbox(&mut s.line_numbers, tr("Line numbers"));
                        ui.checkbox(&mut s.syntax_coloring, tr("Syntax Coloring"));
                    }
                    1 => {
                        ui.horizontal(|ui| {
                            ui.label(tr("Indent size"));
                            ui.add(egui::DragValue::new(&mut s.tab_size).range(1..=crate::settings::MAX_INDENT));
                        });
                        ui.checkbox(&mut s.use_tabs, tr("Indent with tabs instead of spaces"));
                        ui.horizontal(|ui| {
                            ui.label(tr("Line break type"));
                            egui::ComboBox::from_id_salt("eol").selected_text(match s.line_break.as_str() { "crlf" => "CR LF (Windows)", "cr" => "CR (Mac classic)", _ => "LF (Unix / macOS)" }).show_ui(ui, |ui| {
                                ui.selectable_value(&mut s.line_break, "crlf".to_string(), "CR LF (Windows)");
                                ui.selectable_value(&mut s.line_break, "lf".to_string(), "LF (Unix / macOS)");
                                ui.selectable_value(&mut s.line_break, "cr".to_string(), "CR (Mac classic)");
                            });
                        });
                        ui.checkbox(&mut s.expand_abbreviations, tr("Expand abbreviations using the Tab key"));
                        ui.separator();
                        ui.label(RichText::new(tr("CSS")).strong());
                        ui.checkbox(&mut s.css_use_tabs, tr("Indent CSS with tabs"));
                        ui.horizontal(|ui| {
                            ui.label(tr("CSS indent size"));
                            ui.add(egui::DragValue::new(&mut s.css_indent_size).range(1..=crate::settings::MAX_INDENT));
                        });
                        ui.checkbox(&mut s.css_empty_line, tr("Empty line between CSS rules"));
                        ui.horizontal(|ui| {
                            ui.label(tr("Code font size"));
                            ui.add(egui::Slider::new(&mut s.code_font_size, 9.0..=28.0));
                        });
                    }
                    2 => {
                        ui.checkbox(&mut s.code_hints, tr("Show code hints while typing"));
                        ui.label(tr("Close tags:"));
                        ui.radio_value(&mut s.closing_tag_mode, 1, tr("After typing \"</\""));
                        ui.radio_value(&mut s.closing_tag_mode, 2, tr("After typing the open tag's \">\""));
                        ui.radio_value(&mut s.closing_tag_mode, 0, tr("Never"));
                        ui.checkbox(&mut s.auto_insert_quotes, tr("Insert quotes after typing ="));
                        ui.checkbox(&mut s.auto_insert_braces, tr("Insert closing braces automatically"));
                    }
                    3 => {
                        if ui.checkbox(&mut s.dark, tr("Dark theme")).changed() {
                            theme_changed = true;
                        }
                        ui.horizontal(|ui| {
                            ui.label(tr("Accent colour"));
                            let mut c = Color32::from_rgb(s.accent[0], s.accent[1], s.accent[2]);
                            if ui.color_edit_button_srgba(&mut c).changed() {
                                s.accent = [c.r(), c.g(), c.b()];
                                theme_changed = true;
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(tr("Interface size"));
                            if ui.add(egui::Slider::new(&mut s.ui_scale, 0.8..=1.6)).drag_stopped() {
                                theme_changed = true;
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(tr("Live view zoom"));
                            ui.add(egui::Slider::new(&mut s.preview_zoom, 0.5..=1.5));
                        });
                        ui.horizontal(|ui| {
                            ui.label(tr("Language"));
                            let langs = crate::i18n::available();
                            let current = if s.language == "auto" { tr("Automatic (system)").to_string() } else { langs.iter().find(|l| l.code == s.language).map(|l| l.name.clone()).unwrap_or(s.language.clone()) };
                            egui::ComboBox::from_id_salt("pref_lang").selected_text(current).width(180.0).show_ui(ui, |ui| {
                                if ui.selectable_label(s.language == "auto", tr("Automatic (system)")).clicked() {
                                    s.language = "auto".into();
                                    lang_changed = true;
                                }
                                for l in &langs {
                                    if ui.selectable_label(s.language == l.code, &l.name).clicked() {
                                        s.language = l.code.clone();
                                        lang_changed = true;
                                    }
                                }
                            });
                            if ui.button(tr("Add a language...")).clicked() {
                                add_lang = true;
                            }
                        });
                    }
                    _ => {
                        ui.label(format!("Settings are stored in:\n{dir}", dir = crate::settings::data_dir().display()));
                        ui.add_space(4.0);
                        ui.label(RichText::new(if crate::settings::is_portable() { tr("Portable mode is on (portable.txt found next to the program).") } else { tr("Tip: put an empty file called portable.txt next to the program to keep settings beside it (portable mode).") }).small().weak());
                        ui.add_space(8.0);
                        if ui.button(tr("Clear recent files list")).clicked() {
                            s.recent.clear();
                        }
                    }
                }
            });
        });
        ui.add_space(6.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button(tr("Restore defaults")).clicked() {
                let keep = (app.settings.recent.clone(), app.settings.sites.clone(), app.settings.current_site, app.settings.user_snippets.clone(), app.settings.favorites.clone());
                app.settings = Default::default();
                app.settings.recent = keep.0;
                app.settings.sites = keep.1;
                app.settings.current_site = keep.2;
                app.settings.user_snippets = keep.3;
                app.settings.favorites = keep.4;
                theme_changed = true;
            }
        });
    });
    if theme_changed {
        app.apply_theme(ctx);
    }
    if lang_changed {
        crate::i18n::set_language(&app.settings.language);
        app.settings.save();
    }
    if add_lang {
        app.add_lang = true;
    }
    if !open {
        app.dialogs.prefs = false;
        app.settings.save();
    }
}

fn site(app: &mut App, ctx: &egui::Context) {
    if !app.dialogs.site {
        return;
    }
    let mut close = false;
    window(tr("Site Setup")).show(ctx, |ui| {
        ui.label(RichText::new(tr("A site is the folder on your computer that holds a website's files.")).weak());
        ui.add_space(6.0);
        egui::Grid::new("site_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label(tr("Site Name:"));
            ui.add(egui::TextEdit::singleline(&mut app.dialogs.site_name).desired_width(300.0));
            ui.end_row();
            ui.label(tr("Local Site Folder:"));
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut app.dialogs.site_root).desired_width(260.0));
                if ui.button("📂").clicked() {
                    if let Some(f) = rfd::FileDialog::new().pick_folder() {
                        app.dialogs.site_root = f.to_string_lossy().to_string();
                        if app.dialogs.site_name.trim().is_empty() || app.dialogs.site_name == "My Site" {
                            app.dialogs.site_name = f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                        }
                    }
                }
            });
            ui.end_row();
        });
        ui.add_space(4.0);
        ui.label(RichText::new(tr("Servers (FTP/SFTP publishing) and version control are planned for a later version.")).small().weak());
        let (ok, cancel) = buttons(ui, tr("Save"));
        if ok {
            app.add_or_update_site();
        }
        close = cancel;
    });
    if close {
        app.dialogs.site = false;
    }
}

fn manage_sites(app: &mut App, ctx: &egui::Context) {
    if !app.dialogs.manage_sites {
        return;
    }
    let mut open = true;
    let mut remove = None;
    let mut edit = None;
    egui::Window::new(tr("Manage Sites")).open(&mut open).resizable(false).collapsible(false).show(ctx, |ui| {
        if app.settings.sites.is_empty() {
            ui.label(RichText::new(tr("No sites yet.")).weak());
        }
        for (i, s) in app.settings.sites.iter().enumerate() {
            ui.horizontal(|ui| {
                if ui.radio(app.settings.current_site == Some(i), RichText::new(&s.name).strong()).clicked() {
                    edit = Some((i, false));
                }
                ui.label(RichText::new(s.root.to_string_lossy()).small().weak());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.small_button("🗑").on_hover_text(tr("Remove from list (files stay)")).clicked() {
                        remove = Some(i);
                    }
                    if ui.small_button("✏").clicked() {
                        edit = Some((i, true));
                    }
                });
            });
        }
        ui.separator();
        if ui.button(tr("➕ New Site...")).clicked() {
            app.dialogs.site = true;
            app.dialogs.site_edit = None;
            app.dialogs.site_name = tr("My Site").into();
            app.dialogs.site_root.clear();
        }
    });
    if let Some((i, editing)) = edit {
        app.settings.current_site = Some(i);
        app.assets = None;
        if editing {
            app.dialogs.site = true;
            app.dialogs.site_edit = Some(i);
            app.dialogs.site_name = app.settings.sites[i].name.clone();
            app.dialogs.site_root = app.settings.sites[i].root.to_string_lossy().to_string();
        }
        app.settings.save();
    }
    if let Some(i) = remove {
        app.settings.sites.remove(i);
        app.settings.current_site = if app.settings.sites.is_empty() { None } else { Some(0) };
        app.settings.save();
    }
    app.dialogs.manage_sites = open;
}

fn table(app: &mut App, ctx: &egui::Context) {
    if !app.dialogs.table {
        return;
    }
    let mut close = false;
    window(tr("Table")).show(ctx, |ui| {
        egui::Grid::new("tbl").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label(tr("Rows:"));
            ui.add(egui::DragValue::new(&mut app.dialogs.table_rows).range(1..=200));
            ui.end_row();
            ui.label(tr("Columns:"));
            ui.add(egui::DragValue::new(&mut app.dialogs.table_cols).range(1..=50));
            ui.end_row();
            ui.label(tr("Table width:"));
            ui.add(egui::TextEdit::singleline(&mut app.dialogs.table_width).desired_width(80.0));
            ui.end_row();
            ui.label(tr("Border thickness:"));
            ui.add(egui::DragValue::new(&mut app.dialogs.table_border).range(0..=20));
            ui.end_row();
            ui.label(tr("Header:"));
            ui.horizontal(|ui| {
                ui.selectable_value(&mut app.dialogs.table_header, 0, tr("None"));
                ui.selectable_value(&mut app.dialogs.table_header, 1, tr("Top"));
                ui.selectable_value(&mut app.dialogs.table_header, 2, tr("Left"));
            });
            ui.end_row();
            ui.label(tr("Caption:"));
            ui.add(egui::TextEdit::singleline(&mut app.dialogs.table_caption).desired_width(200.0));
            ui.end_row();
        });
        let (ok, cancel) = buttons(ui, tr("Insert"));
        if ok {
            app.insert_table_from_dialog();
            close = true;
        }
        close |= cancel;
    });
    if close {
        app.dialogs.table = false;
    }
}

fn quick_tag(app: &mut App, ctx: &egui::Context) {
    if !app.dialogs.quick_tag {
        return;
    }
    let mut close = false;
    window(tr("Quick Tag Editor")).show(ctx, |ui| {
        ui.label(tr("Edit tag:"));
        let r = ui.add(egui::TextEdit::singleline(&mut app.dialogs.quick_tag_text).desired_width(420.0).font(egui::TextStyle::Monospace));
        r.request_focus();
        let (ok, cancel) = buttons(ui, tr("Apply"));
        if ok {
            if let Some(e) = app.current_element() {
                let txt = app.dialogs.quick_tag_text.trim().to_string();
                let name: String = txt.trim_start_matches('<').chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect::<String>().to_ascii_lowercase();
                let txt = if txt.ends_with('>') { txt } else { format!("{txt}>") };
                let txt = if txt.starts_with('<') { txt } else { format!("<{txt}") };
                if let Some(d) = app.doc_mut() {
                    let n = d.dom.nodes[e].clone();
                    let mut t = d.text.clone();
                    if !name.is_empty() && name != n.tag && n.close_start < n.end {
                        t.replace_range(n.close_start..n.end, &format!("</{name}>"));
                    }
                    t.replace_range(n.start..n.open_end, &txt);
                    d.set_text(tr("Quick Tag Editor"), t);
                    d.selected_node = d.dom.element_at(n.start + 1);
                }
            }
            close = true;
        }
        close |= cancel;
    });
    if close {
        app.dialogs.quick_tag = false;
    }
}

fn page_props(app: &mut App, ctx: &egui::Context) {
    if !app.dialogs.page_props {
        return;
    }
    let mut close = false;
    window(tr("Page Properties")).show(ctx, |ui| {
        egui::Grid::new("pp").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            let dl = &mut app.dialogs;
            ui.label(tr("Title:"));
            ui.add(egui::TextEdit::singleline(&mut dl.pp_title).desired_width(280.0));
            ui.end_row();
            ui.label(tr("Page font:"));
            ui.add(egui::TextEdit::singleline(&mut dl.pp_font).desired_width(280.0));
            ui.end_row();
            ui.label(tr("Size:"));
            ui.add(egui::TextEdit::singleline(&mut dl.pp_size).desired_width(80.0));
            ui.end_row();
            ui.label(tr("Text color:"));
            ui.color_edit_button_srgb(&mut dl.pp_text);
            ui.end_row();
            ui.label(tr("Background color:"));
            ui.color_edit_button_srgb(&mut dl.pp_bg);
            ui.end_row();
            ui.label(tr("Link color:"));
            ui.color_edit_button_srgb(&mut dl.pp_link);
            ui.end_row();
            ui.label(tr("Margins:"));
            ui.add(egui::TextEdit::singleline(&mut dl.pp_margin).desired_width(80.0));
            ui.end_row();
        });
        let (ok, cancel) = buttons(ui, tr("Apply"));
        if ok {
            app.apply_page_properties();
            close = true;
        }
        close |= cancel;
    });
    if close {
        app.dialogs.page_props = false;
    }
}

fn save_template(app: &mut App, ctx: &egui::Context) {
    if !app.dialogs.save_template {
        return;
    }
    let mut close = false;
    window(tr("Save as Template")).show(ctx, |ui| {
        let site = app.settings.current_site.and_then(|i| app.settings.sites.get(i)).map(|s| s.name.clone()).unwrap_or(tr("(no site)").into());
        ui.label(crate::i18n::trf("Site: {site}", &[("site", (site).to_string())]));
        ui.horizontal(|ui| {
            ui.label(tr("Save as:"));
            ui.add(egui::TextEdit::singleline(&mut app.dialogs.template_name).desired_width(220.0).hint_text("template name"));
        });
        ui.label(RichText::new(tr("Templates are kept in the site's Templates folder. Mark the parts pages may change with Insert > Templates > Editable Region.")).small().weak());
        let (ok, cancel) = buttons(ui, tr("Save"));
        if ok {
            app.save_as_template();
            close = true;
        }
        close |= cancel;
    });
    if close {
        app.dialogs.save_template = false;
    }
}

fn snippet(app: &mut App, ctx: &egui::Context) {
    if !app.dialogs.new_snippet {
        return;
    }
    let mut close = false;
    window(if app.dialogs.snip_edit.is_some() { tr("Edit Snippet") } else { tr("New Snippet") }).show(ctx, |ui| {
        let dl = &mut app.dialogs;
        egui::Grid::new("snip").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label(tr("Name:"));
            ui.add(egui::TextEdit::singleline(&mut dl.snip_name).desired_width(320.0));
            ui.end_row();
            ui.label(tr("Description:"));
            ui.add(egui::TextEdit::singleline(&mut dl.snip_desc).desired_width(320.0));
            ui.end_row();
            ui.label(tr("Folder:"));
            ui.add(egui::TextEdit::singleline(&mut dl.snip_folder).desired_width(200.0));
            ui.end_row();
            ui.label(tr("Type:"));
            ui.horizontal(|ui| {
                ui.radio_value(&mut dl.snip_wrap, false, tr("Insert block"));
                ui.radio_value(&mut dl.snip_wrap, true, tr("Wrap selection"));
            });
            ui.end_row();
            ui.label(if dl.snip_wrap { tr("Insert before:") } else { tr("Code:") });
            ui.add(egui::TextEdit::multiline(&mut dl.snip_before).desired_rows(5).desired_width(320.0).font(egui::TextStyle::Monospace));
            ui.end_row();
            if dl.snip_wrap {
                ui.label(tr("Insert after:"));
                ui.add(egui::TextEdit::multiline(&mut dl.snip_after).desired_rows(3).desired_width(320.0).font(egui::TextStyle::Monospace));
                ui.end_row();
            }
        });
        let mut res = (false, false);
        ui.add_space(8.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button(tr("Save")).clicked() {
                res.0 = true;
            }
            if ui.button(tr("Cancel")).clicked() {
                res.1 = true;
            }
        });
        if res.0 && !app.dialogs.snip_name.trim().is_empty() {
            let dl = &app.dialogs;
            let s = UserSnippet {
                folder: if dl.snip_folder.trim().is_empty() { tr("My Snippets").into() } else { dl.snip_folder.trim().to_string() },
                name: dl.snip_name.trim().to_string(),
                description: dl.snip_desc.clone(),
                before: dl.snip_before.clone(),
                after: if dl.snip_wrap { dl.snip_after.clone() } else { String::new() },
            };
            match dl.snip_edit {
                Some(i) if i < app.settings.user_snippets.len() => app.settings.user_snippets[i] = s,
                _ => app.settings.user_snippets.push(s),
            }
            app.settings.save();
            close = true;
        }
        close |= res.1;
    });
    if close {
        app.dialogs.new_snippet = false;
    }
}

fn link(app: &mut App, ctx: &egui::Context) {
    if !app.dialogs.link {
        return;
    }
    let mut close = false;
    window(tr("Make Link")).show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.label(tr("Link to:"));
            ui.add(egui::TextEdit::singleline(&mut app.dialogs.link_text).desired_width(300.0));
            if ui.button("📂").clicked() {
                if let Some(p) = rfd::FileDialog::new().pick_file() {
                    let dir = app.doc().and_then(|d| d.dir());
                    app.dialogs.link_text = crate::tools::relative_url(dir.as_deref(), &p);
                }
            }
        });
        let (ok, cancel) = buttons(ui, tr("OK"));
        if ok {
            let href = crate::html::escape_attr(&app.dialogs.link_text);
            app.wrap_selection(&format!("<a href=\"{href}\">"), "</a>", tr("Make Link"));
            close = true;
        }
        close |= cancel;
    });
    if close {
        app.dialogs.link = false;
    }
}

fn file_ops(app: &mut App, ctx: &egui::Context) {
    if let Some((folder, is_folder)) = app.dialogs.new_item.clone() {
        let mut close = false;
        window(if is_folder { tr("New Folder") } else { tr("New File") }).show(ctx, |ui| {
            ui.label(RichText::new(folder.to_string_lossy()).small().weak());
            let r = ui.add(egui::TextEdit::singleline(&mut app.dialogs.new_item_text).desired_width(280.0));
            r.request_focus();
            let (ok, cancel) = buttons(ui, tr("Create"));
            if ok {
                let p = folder.join(app.dialogs.new_item_text.trim());
                if p.exists() {
                    app.toast(tr("Something with that name already exists"));
                } else if is_folder {
                    if std::fs::create_dir_all(&p).is_ok() {
                        app.expanded.insert(folder.clone());
                    }
                } else {
                    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                    let title = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                    if std::fs::write(&p, data::blank_document(&ext, &title)).is_ok() {
                        app.expanded.insert(folder.clone());
                        app.open_path(&p);
                    }
                }
                close = true;
            }
            close |= cancel;
        });
        if close {
            app.dialogs.new_item = None;
        }
    }
    if let Some(p) = app.dialogs.rename.clone() {
        let mut close = false;
        window(tr("Rename")).show(ctx, |ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut app.dialogs.rename_text).desired_width(280.0));
            r.request_focus();
            let (ok, cancel) = buttons(ui, tr("Rename"));
            if ok {
                let np = p.with_file_name(app.dialogs.rename_text.trim());
                if np != p && !np.exists() && std::fs::rename(&p, &np).is_ok() {
                    for d in &mut app.docs {
                        if d.path.as_ref() == Some(&p) {
                            d.path = Some(np.clone());
                        }
                    }
                    app.selected_file = Some(np);
                }
                close = true;
            }
            close |= cancel;
        });
        if close {
            app.dialogs.rename = None;
        }
    }
    if let Some(p) = app.dialogs.delete_path.clone() {
        let mut close = false;
        window(tr("Delete")).show(ctx, |ui| {
            let name = p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
            ui.label(crate::i18n::trf("Delete \"{name}\"{extra}? This can't be undone.", &[("name", name.clone()), ("extra", (if p.is_dir() { tr(" and everything in it") } else { "" }).to_string())]));
            let (ok, cancel) = buttons(ui, tr("Delete"));
            if ok {
                let res = if p.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
                match res {
                    Ok(()) => {
                        if let Some(i) = app.docs.iter().position(|d| d.path.as_ref() == Some(&p)) {
                            app.close_doc(i);
                        }
                        app.toast(crate::i18n::trf("Deleted {name}", &[("name", (name).to_string())]));
                    }
                    Err(e) => app.toast(crate::i18n::trf("Couldn't delete: {e}", &[("e", (e).to_string())])),
                }
                close = true;
            }
            close |= cancel;
        });
        if close {
            app.dialogs.delete_path = None;
        }
    }
}

fn css_dialogs(app: &mut App, ctx: &egui::Context) {
    if app.dialogs.new_selector {
        let mut close = false;
        window(tr("Add Selector")).show(ctx, |ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut app.dialogs.new_selector_text).desired_width(260.0).font(egui::TextStyle::Monospace));
            r.request_focus();
            let (ok, cancel) = buttons(ui, tr("Add"));
            if ok {
                let sel = app.dialogs.new_selector_text.trim().to_string();
                add_rule(app, &sel);
                close = true;
            }
            close |= cancel;
        });
        if close {
            app.dialogs.new_selector = false;
        }
    }
    if app.dialogs.new_media {
        let mut close = false;
        window(tr("Add Media Query")).show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (l, q) in [(tr("Phone"), "(max-width: 575px)"), (tr("Tablet"), "(max-width: 991px)"), (tr("Desktop"), "(min-width: 992px)"), (tr("Print"), "print")] {
                    if ui.button(l).clicked() {
                        app.dialogs.new_media_text = q.into();
                    }
                }
            });
            ui.add(egui::TextEdit::singleline(&mut app.dialogs.new_media_text).desired_width(280.0).font(egui::TextStyle::Monospace));
            let (ok, cancel) = buttons(ui, tr("Add"));
            if ok {
                let q = app.dialogs.new_media_text.trim().to_string();
                append_css(app, &format!("\n@media {q} {{\n}}\n"));
                app.css.media = Some(q);
                close = true;
            }
            close |= cancel;
        });
        if close {
            app.dialogs.new_media = false;
        }
    }
    if app.dialogs.new_css_file {
        let mut close = false;
        window(tr("Create a New CSS File")).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(tr("File name:"));
                ui.add(egui::TextEdit::singleline(&mut app.dialogs.new_css_name).desired_width(200.0));
            });
            let (ok, cancel) = buttons(ui, tr("Create"));
            if ok {
                match app.doc().and_then(|d| d.dir()) {
                    Some(dir) => {
                        let name = app.dialogs.new_css_name.trim().to_string();
                        let p = dir.join(&name);
                        if !p.exists() {
                            let _ = std::fs::write(&p, data::blank_document("css", ""));
                        }
                        crate::ui_main::add_to_head(app, &format!("<link href=\"{}\" rel=\"stylesheet\" type=\"text/css\">", name.replace('\\', "/")));
                    }
                    None => app.toast(tr("Save the page first so the CSS file has a folder")),
                }
                close = true;
            }
            close |= cancel;
        });
        if close {
            app.dialogs.new_css_file = false;
        }
    }
}

/// Add a rule to the current CSS Designer source (inside the chosen @media).
fn add_rule(app: &mut App, sel: &str) {
    let media = app.css.media.clone();
    let rule = format!("{sel} {{\n}}\n");
    // find the source text and where to put it
    let Some(d) = app.doc() else { return };
    let is_css = d.lang == crate::highlight::Lang::Css;
    let styles: Vec<(usize, usize)> = d.dom.all_tags("style").into_iter().map(|s| (d.dom.nodes[s].open_end, d.dom.nodes[s].close_start)).collect();
    let linked: Vec<std::path::PathBuf> = app.related_files().into_iter().filter(|p| p.extension().map(|e| e == "css").unwrap_or(false)).collect();
    let src = app.css.source;
    let insert_into = |text: &str| -> String {
        let mut t = text.to_string();
        match &media {
            Some(m) => {
                let needle = format!("@media {m}");
                if let Some(p) = t.find(&needle) {
                    // find closing brace of this media block
                    let open = t[p..].find('{').map(|o| p + o).unwrap_or(t.len());
                    let mut depth = 0;
                    let mut end = t.len();
                    for (i, c) in t[open..].char_indices() {
                        if c == '{' {
                            depth += 1;
                        } else if c == '}' {
                            depth -= 1;
                            if depth == 0 {
                                end = open + i;
                                break;
                            }
                        }
                    }
                    t.insert_str(end, &format!("    {rule}"));
                } else {
                    t.push_str(&format!("\n@media {m} {{\n    {rule}}}\n"));
                }
            }
            None => {
                if !t.ends_with('\n') && !t.is_empty() {
                    t.push('\n');
                }
                t.push_str(&rule);
            }
        }
        t
    };
    if is_css {
        let new = insert_into(&d.text);
        app.doc_mut().unwrap().set_text(tr("Add Selector"), new);
    } else if src < styles.len() {
        let (a, b) = styles[src];
        let inner = d.text[a..b].to_string();
        let new = insert_into(&inner);
        app.doc_mut().unwrap().replace_range(tr("Add Selector"), a, b, &new, None);
    } else if let Some(p) = linked.get(src - styles.len()) {
        let p = p.clone();
        app.edit_stylesheet(&p, |t| insert_into(t));
    } else {
        crate::ui_main::add_to_head(app, &format!("<style>\n{rule}</style>"));
    }
    app.style_cache = None;
    // select the new rule
    app.css.selector = None;
}

fn append_css(app: &mut App, css: &str) {
    let Some(d) = app.doc() else { return };
    if d.lang == crate::highlight::Lang::Css {
        let t = format!("{}{}", d.text, css);
        app.doc_mut().unwrap().set_text(tr("Add Media Query"), t);
        return;
    }
    let styles: Vec<usize> = d.dom.all_tags("style").into_iter().map(|s| d.dom.nodes[s].close_start).collect();
    let linked: Vec<std::path::PathBuf> = app.related_files().into_iter().filter(|p| p.extension().map(|e| e == "css").unwrap_or(false)).collect();
    let src = app.css.source;
    if src < styles.len() {
        let at = styles[src];
        app.doc_mut().unwrap().replace_range(tr("Add Media Query"), at, at, css, None);
    } else if let Some(p) = linked.get(src - styles.len()) {
        let p = p.clone();
        app.edit_stylesheet(&p, |t| format!("{t}{css}"));
    } else {
        crate::ui_main::add_to_head(app, &format!("<style>{css}</style>"));
    }
}

fn confirmations(app: &mut App, ctx: &egui::Context) {
    if let Some(id) = app.dialogs.confirm_close {
        let Some(i) = app.docs.iter().position(|d| d.id == id) else {
            app.dialogs.confirm_close = None;
            return;
        };
        let title = app.docs[i].title();
        let mut choice = None;
        window(tr("Save changes?")).show(ctx, |ui| {
            ui.label(crate::i18n::trf("Do you want to save the changes you made to \"{title}\"?", &[("title", (title).to_string())]));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(tr("Save")).clicked() {
                    choice = Some(0);
                }
                if ui.button(tr("Don't Save")).clicked() {
                    choice = Some(1);
                }
                if ui.button(tr("Cancel")).clicked() {
                    choice = Some(2);
                }
            });
        });
        match choice {
            Some(0) => {
                if app.save_doc(i, false) {
                    app.close_doc(i);
                }
                app.dialogs.confirm_close = None;
            }
            Some(1) => {
                app.close_doc(i);
                app.dialogs.confirm_close = None;
            }
            Some(_) => app.dialogs.confirm_close = None,
            None => {}
        }
    }
    if app.dialogs.confirm_quit {
        let mut choice = None;
        window(tr("Unsaved changes")).show(ctx, |ui| {
            let names: Vec<String> = app.docs.iter().filter(|d| d.modified() && d.path.is_some()).map(|d| d.title()).collect();
            ui.label(crate::i18n::trf("These files have unsaved changes:\n{files}", &[("files", (names.join("\n")).to_string())]));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(tr("Save All and Quit")).clicked() {
                    choice = Some(0);
                }
                if ui.button(tr("Quit Without Saving")).clicked() {
                    choice = Some(1);
                }
                if ui.button(tr("Cancel")).clicked() {
                    choice = Some(2);
                }
            });
        });
        match choice {
            Some(0) => {
                app.save_all();
                app.quit_ok = true;
                app.dialogs.confirm_quit = false;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Some(1) => {
                app.quit_ok = true;
                app.dialogs.confirm_quit = false;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Some(_) => app.dialogs.confirm_quit = false,
            None => {}
        }
    }
}

fn about(app: &mut App, ctx: &egui::Context) {
    if !app.dialogs.about {
        return;
    }
    let mut open = true;
    egui::Window::new(tr("About")).open(&mut open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        ui.horizontal(|ui| {
            crate::ui_main::logo(app, ui, 40.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(tr("Zahualli Web Studio")).heading());
                ui.label(crate::i18n::trf("Version {version}", &[("version", (env!("CARGO_PKG_VERSION")).to_string())]));
            });
        });
        ui.add_space(6.0);
        ui.label(tr("A modern, cross-platform visual web editor written in Rust."));
        ui.label(RichText::new(crate::i18n::trf("Running on {os} ({arch})", &[("os", (std::env::consts::OS).to_string()), ("arch", (std::env::consts::ARCH).to_string())])).small().weak());
    });
    app.dialogs.about = open;
}

fn shortcuts(app: &mut App, ctx: &egui::Context) {
    if !app.dialogs.shortcuts {
        return;
    }
    let mut open = true;
    egui::Window::new(tr("Keyboard Shortcuts")).open(&mut open).collapsible(false).default_size([520.0, 480.0]).show(ctx, |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("sc").striped(true).num_columns(2).spacing([20.0, 4.0]).show(ui, |ui| {
                for (k, v) in [
                    ("Ctrl+N", tr("New document")),
                    ("Ctrl+O", tr("Open")),
                    ("Ctrl+S / Ctrl+Shift+S", tr("Save / Save as")),
                    ("Ctrl+W / Ctrl+Shift+W", tr("Close / Close all")),
                    ("Ctrl+Z / Ctrl+Y", tr("Undo / Redo")),
                    ("Ctrl+F / Ctrl+H", tr("Find / Replace in current file")),
                    ("Ctrl+Shift+F", tr("Find and replace in files")),
                    ("F3 / Shift+F3", tr("Find next / previous")),
                    ("Ctrl+G", tr("Go to line")),
                    ("Ctrl+Space", tr("Show code hints")),
                    ("Ctrl+T", tr("Quick tag editor")),
                    ("Ctrl+[ / Ctrl+]", tr("Select parent tag / child")),
                    ("Ctrl+'", tr("Balance braces")),
                    ("Ctrl+/", tr("Comment / uncomment")),
                    ("Ctrl+D", tr("Duplicate line")),
                    ("Ctrl+B / Ctrl+I", tr("Bold / Italic")),
                    ("Ctrl+Shift+P, Ctrl+1…6", tr("Paragraph, Heading 1…6")),
                    ("Ctrl+Shift+L", tr("Make link")),
                    ("Ctrl+Alt+I / Ctrl+Alt+T", tr("Insert image / table")),
                    ("Ctrl+Alt+] / Ctrl+Alt+[", tr("Indent / Outdent")),
                    (tr("Tab / Shift+Tab"), tr("Indent / Outdent selection")),
                    ("Ctrl+`", tr("Switch code and live view")),
                    ("F5", tr("Refresh live view")),
                    ("F12", tr("Preview in browser")),
                    ("F4", tr("Hide / show panels")),
                    ("F8", tr("Files panel")),
                    ("Ctrl+F2", tr("Insert panel")),
                    ("Shift+F11", tr("CSS Designer")),
                    ("Ctrl+F7", tr("DOM panel")),
                    ("Shift+F9", tr("Snippets panel")),
                    ("Ctrl+F3", "Properties"),
                    ("Ctrl+U", tr("Preferences")),
                    ("Ctrl++ / Ctrl+-", tr("Bigger / smaller code")),
                ] {
                    ui.label(RichText::new(k).monospace());
                    ui.label(v);
                    ui.end_row();
                }
            });
            if cfg!(target_os = "macos") {
                ui.label(RichText::new(tr("On macOS, Ctrl means ⌘ Command.")).small().weak());
            }
        });
    });
    app.dialogs.shortcuts = open;
}


/// The Language menu: automatic, every available language, and adding a new one.
pub fn language_menu(app: &mut App, ui: &mut egui::Ui) {
    let mut pick: Option<String> = None;
    if ui.radio(app.settings.language == "auto", tr("Automatic (system)")).clicked() {
        pick = Some("auto".into());
    }
    for l in crate::i18n::available() {
        if ui.radio(app.settings.language == l.code, &l.name).clicked() {
            pick = Some(l.code.clone());
        }
    }
    ui.separator();
    if ui.button(tr("Add a language...")).clicked() {
        app.add_lang = true;
        ui.close_menu();
    }
    if ui.button(tr("Reload languages")).clicked() {
        crate::i18n::set_language(&app.settings.language);
        ui.close_menu();
    }
    if ui.button(tr("Open languages folder")).clicked() {
        let dir = crate::i18n::languages_dir();
        let _ = std::fs::create_dir_all(&dir);
        ui.ctx().open_url(egui::OpenUrl::new_tab(format!("file:///{}", dir.to_string_lossy().replace('\\', "/"))));
        ui.close_menu();
    }
    if let Some(code) = pick {
        app.settings.language = code;
        crate::i18n::set_language(&app.settings.language);
        app.settings.save();
        ui.close_menu();
    }
}

fn add_language(app: &mut App, ctx: &egui::Context) {
    if !app.add_lang {
        return;
    }
    let mut close = false;
    window(tr("Add a Language")).show(ctx, |ui| {
        ui.set_max_width(420.0);
        egui::Grid::new("addlang").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label(tr("Language name:"));
            ui.add(egui::TextEdit::singleline(&mut app.add_lang_name).hint_text("Français").desired_width(200.0));
            ui.end_row();
            ui.label(tr("Language code:"));
            ui.add(egui::TextEdit::singleline(&mut app.add_lang_code).hint_text("fr").desired_width(80.0));
            ui.end_row();
        });
        ui.label(RichText::new(tr("A file with every text of the program is created and opened. Translate the values (right side of each line), save it, then choose the language.")).small().weak());
        let (ok, cancel) = buttons(ui, tr("Create"));
        if ok && !app.add_lang_code.trim().is_empty() {
            let name = if app.add_lang_name.trim().is_empty() { app.add_lang_code.clone() } else { app.add_lang_name.clone() };
            match crate::i18n::create_language_file(&app.add_lang_code, &name) {
                Ok(p) => {
                    app.open_path(&p);
                    app.toast(tr("Language file saved: choose it in Preferences > Interface or View > Language."));
                }
                Err(e) => app.toast(e.to_string()),
            }
            close = true;
        }
        close |= cancel;
    });
    if close {
        app.add_lang = false;
    }
}
